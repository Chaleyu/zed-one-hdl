mod document;
use document::{Document, Workspace};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};
use tree_sitter::{Node, Parser, Point, Tree};

#[derive(Clone)]
struct Backend {
    client: Client,
    workspace: Arc<Mutex<Workspace>>,
}

fn new_parser() -> Parser {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_bsv::LANGUAGE.into())
        .expect("BSV grammar must load");
    parser
}

fn decl_name(node: Node<'_>) -> Option<Node<'_>> {
    if let Some(name) = node.child_by_field_name("name") {
        return Some(name);
    }
    let mut cursor = node.walk();
    let found = node
        .named_children(&mut cursor)
        .find(|child| child.kind() == "identifier");
    found
}

fn symbol_kind(kind: &str) -> SymbolKind {
    match kind {
        "package_declaration" => SymbolKind::PACKAGE,
        "module_declaration" => SymbolKind::MODULE,
        "interface_declaration" => SymbolKind::INTERFACE,
        "typeclass_declaration" | "typeclass_instance_declaration" => SymbolKind::CLASS,
        "typedef_declaration" => SymbolKind::TYPE_PARAMETER,
        "function_declaration" | "method_declaration" => SymbolKind::FUNCTION,
        "rule_declaration" => SymbolKind::EVENT,
        "var_declaration" => SymbolKind::VARIABLE,
        _ => SymbolKind::NULL,
    }
}

fn keyword_docs(word: &str) -> Option<&'static str> {
    match word {
        "package" | "endpackage" => {
            Some("BSV package declaration. A package groups types, functions and modules.")
        }
        "module" | "endmodule" => {
            Some("BSV module: a hardware module with an interface and rules/methods.")
        }
        "interface" | "endinterface" => {
            Some("BSV interface: a collection of methods exposed by a module.")
        }
        "method" | "endmethod" => Some("BSV method definition or interface method declaration."),
        "rule" | "endrule" => Some("BSV rule: an atomic state transition guarded by a condition."),
        "typeclass" | "endtypeclass" => Some("BSV typeclass declaration."),
        "instance" | "endinstance" => Some("BSV typeclass instance."),
        "typedef" => Some("BSV type synonym declaration."),
        "function" | "endfunction" => Some("BSV function."),
        "if" | "else" => Some("BSV conditional statement."),
        "case" | "endcase" => Some("BSV case statement."),
        "for" | "while" => Some("BSV loop statement."),
        "begin" | "end" => Some("BSV begin/end block."),
        "return" => Some("Return from a BSV function or method."),
        "let" => Some("Local binding."),
        "parameter" => Some("Module parameter or type parameter."),
        "UInt" | "Int" | "Bit" | "Integer" => Some("BSV numeric type."),
        "Action" => Some("BSV Action type: a method with no return value."),
        "ActionValue" => {
            Some("BSV ActionValue#(t): a method returning a value and performing an action.")
        }
        "Reg" | "Wire" => Some("BSV state element type."),
        "Bool" => Some("BSV boolean type."),
        "String" => Some("BSV string type."),
        "void" => Some("No return value."),
        _ => None,
    }
}

const KEYWORDS: &[&str] = &[
    "package",
    "endpackage",
    "module",
    "endmodule",
    "interface",
    "endinterface",
    "typeclass",
    "endtypeclass",
    "instance",
    "endinstance",
    "import",
    "export",
    "typedef",
    "function",
    "endfunction",
    "method",
    "endmethod",
    "rule",
    "endrule",
    "if",
    "else",
    "case",
    "endcase",
    "default",
    "for",
    "while",
    "begin",
    "end",
    "return",
    "let",
    "parameter",
];

const TYPES: &[&str] = &[
    "bit",
    "int",
    "Integer",
    "Bool",
    "String",
    "void",
    "Action",
    "ActionValue",
    "UInt",
    "Int",
    "Bit",
    "Reg",
    "Wire",
    "Vector",
    "Maybe",
    "Tuple2",
];

impl Backend {
    fn snapshot(&self, uri: &Url) -> Option<Arc<Document>> {
        self.workspace.lock().unwrap().docs.get(uri).cloned()
    }

    async fn update(&self, uri: Url, result: Option<(Document, Vec<Diagnostic>)>, version: i32) {
        let Some((doc, diagnostics)) = result else {
            return;
        };
        {
            let mut workspace = self.workspace.lock().unwrap();
            if workspace
                .docs
                .get(&uri)
                .is_some_and(|d| d.version >= version)
            {
                return;
            }
            workspace.insert(uri.clone(), doc);
        }
        self.client
            .publish_diagnostics(uri, diagnostics, Some(version))
            .await;
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::INCREMENTAL,
                )),
                document_symbol_provider: Some(OneOf::Left(true)),
                completion_provider: Some(CompletionOptions {
                    resolve_provider: Some(false),
                    trigger_characters: Some(vec![".".to_string(), "#".to_string()]),
                    ..Default::default()
                }),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                definition_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "bsv-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "bsv-lsp ready")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let d = params.text_document;
        self.update(d.uri, Document::parse(d.text, d.version), d.version)
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let d = params.text_document;
        if let Some(old) = self.snapshot(&d.uri) {
            self.update(
                d.uri,
                old.change(params.content_changes, d.version),
                d.version,
            )
            .await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.workspace.lock().unwrap().remove(&uri);
        self.client.publish_diagnostics(uri, vec![], None).await;
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> Result<Option<DocumentSymbolResponse>> {
        Ok(self
            .snapshot(&params.text_document.uri)
            .map(|doc| DocumentSymbolResponse::Nested(doc.symbols.clone())))
    }

    async fn completion(&self, _params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let mut items = Vec::new();
        for keyword in KEYWORDS {
            items.push(CompletionItem {
                label: (*keyword).to_string(),
                kind: Some(CompletionItemKind::KEYWORD),
                detail: Some("BSV keyword".to_string()),
                ..Default::default()
            });
        }
        for ty in TYPES {
            items.push(CompletionItem {
                label: (*ty).to_string(),
                kind: Some(CompletionItemKind::TYPE_PARAMETER),
                detail: Some("BSV built-in type".to_string()),
                ..Default::default()
            });
        }
        let names: Vec<_> = self
            .workspace
            .lock()
            .unwrap()
            .names
            .keys()
            .cloned()
            .collect();
        for label in names {
            items.push(CompletionItem {
                label,
                kind: Some(CompletionItemKind::MODULE),
                detail: Some("BSV declaration".into()),
                ..Default::default()
            });
        }
        Ok(Some(CompletionResponse::Array(items)))
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let p = params.text_document_position_params;
        let Some(snapshot) = self.snapshot(&p.text_document.uri) else {
            return Ok(None);
        };
        let Some((node, word)) = snapshot.token(p.position) else {
            return Ok(None);
        };
        let doc = keyword_docs(word)
            .map(|s| s.to_string())
            .or_else(|| match node.kind() {
                "identifier" => Some(format!("BSV identifier: {}", word)),
                "type_identifier" | "type_name" => Some(format!("BSV type: {}", word)),
                _ => None,
            });
        let Some(doc) = doc else { return Ok(None) };
        Ok(Some(Hover {
            contents: HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: doc,
            }),
            range: Some(snapshot.range(node)),
        }))
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let p = params.text_document_position_params;
        let uri = p.text_document.uri;
        let Some(snapshot) = self.snapshot(&uri) else {
            return Ok(None);
        };
        let Some((_, word)) = snapshot.token(p.position) else {
            return Ok(None);
        };
        Ok(self
            .workspace
            .lock()
            .unwrap()
            .definition(&uri, word)
            .map(GotoDefinitionResponse::Scalar))
    }
}

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    let (service, socket) = LspService::new(|client| Backend {
        client,
        workspace: Default::default(),
    });
    Server::new(stdin, stdout, socket).serve(service).await;
}

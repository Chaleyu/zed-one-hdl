use super::*;
thread_local! {
    static PARSER: std::cell::RefCell<Parser> = std::cell::RefCell::new(new_parser());
}
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Workspace {
    pub docs: HashMap<Url, Arc<Document>>,
    pub names: BTreeMap<String, BTreeMap<Url, Range>>,
}

impl Workspace {
    pub fn remove(&mut self, uri: &Url) {
        if let Some(old) = self.docs.remove(uri) {
            for symbol in &old.symbols {
                if let Some(files) = self.names.get_mut(&symbol.name) {
                    files.remove(uri);
                    if files.is_empty() {
                        self.names.remove(&symbol.name);
                    }
                }
            }
        }
    }

    pub fn insert(&mut self, uri: Url, doc: Document) {
        self.remove(&uri);
        for s in &doc.symbols {
            self.names
                .entry(s.name.clone())
                .or_default()
                .entry(uri.clone())
                .or_insert(s.selection_range);
        }
        self.docs.insert(uri, Arc::new(doc));
    }

    pub fn definition(&self, uri: &Url, name: &str) -> Option<Location> {
        let files = self.names.get(name)?;
        let (url, range) = files
            .get_key_value(uri)
            .or_else(|| files.first_key_value())?;
        Some(Location::new(url.clone(), *range))
    }
}

pub struct Document {
    pub version: i32,
    text: String,
    lines: Vec<usize>,
    tree: Tree,
    pub symbols: Vec<DocumentSymbol>,
}

fn lines(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect()
}

fn offset(text: &str, starts: &[usize], p: Position) -> Option<usize> {
    let row = p.line as usize;
    let start = *starts.get(row)?;
    let line = &text[start..starts.get(row + 1).copied().unwrap_or(text.len())];
    let mut left = p.character as usize;
    let mut byte = start;
    for c in line.trim_end_matches(['\r', '\n']).chars() {
        if left == 0 {
            break;
        }
        left = left.checked_sub(c.len_utf16())?;
        byte += c.len_utf8();
    }
    (left == 0).then_some(byte)
}

impl Document {
    fn position(&self, p: Point) -> Position {
        let start = self.lines[p.row];
        Position::new(
            p.row as u32,
            self.text[start..start + p.column].encode_utf16().count() as u32,
        )
    }

    pub fn range(&self, n: Node<'_>) -> Range {
        Range::new(
            self.position(n.start_position()),
            self.position(n.end_position()),
        )
    }

    pub fn token(&self, p: Position) -> Option<(Node<'_>, &str)> {
        let byte = offset(&self.text, &self.lines, p)?;
        let n = self
            .tree
            .root_node()
            .descendant_for_byte_range(byte, byte)?;
        Some((n, self.text.get(n.byte_range())?))
    }

    pub fn parse(text: String, version: i32) -> Option<(Self, Vec<Diagnostic>)> {
        Self::analyze(text, version, None)
    }

    pub fn change(
        &self,
        changes: Vec<TextDocumentContentChangeEvent>,
        version: i32,
    ) -> Option<(Self, Vec<Diagnostic>)> {
        if version <= self.version || changes.is_empty() {
            return None;
        }
        let mut text = self.text.clone();
        let mut tree = Some(self.tree.clone());
        for change in changes {
            let Some(range) = change.range else {
                text = change.text;
                tree = None;
                continue;
            };
            let starts = lines(&text);
            let start = offset(&text, &starts, range.start)?;
            let end = offset(&text, &starts, range.end)?;
            if end < start {
                return None;
            }
            if let Some(tree) = tree.as_mut() {
                let row = range.start.line as usize;
                let last = range.end.line as usize;
                let point = Point::new(row, start - starts[row]);
                let inserted = change.text.as_bytes();
                let added = inserted.iter().filter(|&&b| b == b'\n').count();
                let column = inserted
                    .iter()
                    .rposition(|&b| b == b'\n')
                    .map_or(point.column + inserted.len(), |i| inserted.len() - i - 1);
                tree.edit(&tree_sitter::InputEdit {
                    start_byte: start,
                    old_end_byte: end,
                    new_end_byte: start + inserted.len(),
                    start_position: point,
                    old_end_position: Point::new(last, end - starts[last]),
                    new_end_position: Point::new(row + added, column),
                });
            }
            text.replace_range(start..end, &change.text);
        }
        Self::analyze(text, version, tree.as_ref())
    }

    #[allow(deprecated)]
    fn analyze(text: String, version: i32, old: Option<&Tree>) -> Option<(Self, Vec<Diagnostic>)> {
        let tree = PARSER.with(|parser| parser.borrow_mut().parse(&text, old))?;
        let mut doc = Self {
            version,
            lines: lines(&text),
            text,
            tree,
            symbols: vec![],
        };
        let mut diagnostics = vec![];
        let mut cursor = doc.tree.walk();
        loop {
            let n = cursor.node();
            if n.is_error() || n.is_missing() {
                diagnostics.push(Diagnostic {
                    range: doc.range(n),
                    severity: Some(DiagnosticSeverity::ERROR),
                    source: Some("bsv-lsp".into()),
                    message: if n.is_missing() {
                        format!("Missing {}", n.kind())
                    } else {
                        "Unexpected BSV syntax".into()
                    },
                    ..Default::default()
                });
            }
            let kind = symbol_kind(n.kind());
            if kind != SymbolKind::NULL {
                if let Some(name) = decl_name(n) {
                    doc.symbols.push(DocumentSymbol {
                        name: doc.text[name.byte_range()].into(),
                        kind,
                        range: doc.range(n),
                        selection_range: doc.range(name),
                        tags: None,
                        detail: None,
                        deprecated: None,
                        children: None,
                    });
                }
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    drop(cursor);
                    return Some((doc, diagnostics));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_positions() {
        let text = "/*中🚀*/ package Foo;\r\nendpackage";
        let (d, errors) = Document::parse(text.into(), 1).unwrap();
        assert!(errors.is_empty());
        let p = Position::new(0, 16);
        assert_eq!(d.token(p).unwrap().1, "Foo");
        assert_eq!(d.symbols[0].selection_range.start, p);
        assert!(d.token(Position::new(0, 4)).is_none());
        assert!(d.token(Position::new(2, 0)).is_none());
    }
    #[test]
    fn local_first_and_invalidation() {
        let mut w = Workspace::default();
        let a = Url::parse("file:///a.bsv").unwrap();
        let b = Url::parse("file:///b.bsv").unwrap();
        for uri in [&a, &b] {
            w.insert(
                uri.clone(),
                Document::parse("package A; endpackage".into(), 1)
                    .unwrap()
                    .0,
            );
        }
        assert_eq!(w.definition(&b, "A").unwrap().uri, b);
        w.insert(
            b.clone(),
            Document::parse("package B; endpackage".into(), 2)
                .unwrap()
                .0,
        );
        assert_eq!(w.definition(&b, "A").unwrap().uri, a);
        w.remove(&a);
        assert!(w.definition(&b, "A").is_none());
    }

    #[test]
    fn incremental_matches_full() {
        let (doc, _) = Document::parse("package A;\r\nendpackage".into(), 1).unwrap();
        let edit = |line, a, b, text: &str| TextDocumentContentChangeEvent {
            range: Some(Range::new(Position::new(line, a), Position::new(line, b))),
            range_length: None,
            text: text.into(),
        };
        let (updated, diags) = doc
            .change(vec![edit(0, 0, 0, "// 中🚀\n"), edit(1, 8, 9, "New")], 2)
            .unwrap();
        let (fresh, expected) =
            Document::parse("// 中🚀\npackage New;\r\nendpackage".into(), 2).unwrap();
        assert_eq!(updated.text, fresh.text);
        assert_eq!(updated.symbols, fresh.symbols);
        assert_eq!(diags, expected);
        assert!(updated.change(vec![edit(0, 0, 1, "")], 1).is_none());
        assert!(updated.change(vec![edit(0, 5, 5, "")], 3).is_none());
        let (bad, errors) = updated.change(vec![edit(2, 0, 10, "")], 3).unwrap();
        assert!(!errors.is_empty());
        assert_eq!(
            bad.change(vec![edit(2, 0, 0, "endpackage")], 4)
                .unwrap()
                .0
                .symbols,
            fresh.symbols
        );
    }
}

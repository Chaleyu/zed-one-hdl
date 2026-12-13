use language_server::{
    slang::Slang, svls::Svls, verible::Verible, veridian::Veridian, LanguageServer,
};

use zed::{LanguageServerId, Worktree};
use zed_extension_api::{self as zed};

pub mod language_server;

struct OneHDLExtension {
    verible: Verible,
    veridian: Veridian,
    slang: Slang,
    svls: Svls,
}

impl OneHDLExtension {
    /// Arguments shared by Verilog and SystemVerilog.
    ///
    /// Verible uses one language server for both languages. We keep the
    /// upstream behavior of taking the indentation width from the
    /// SystemVerilog language settings; a `.rules.verible_format` file can
    /// still override the style.
    fn verible_args(worktree: &Worktree) -> Vec<String> {
        let mut args = vec!["--lsp_enable_hover".to_string()];

        if let Ok(settings) =
            zed::settings::LanguageSettings::for_worktree(Some("SystemVerilog"), worktree)
        {
            args.push("--indentation_spaces".to_string());
            args.push(settings.tab_size.to_string());
        }

        if worktree.read_text_file(".rules.verible_lint").is_ok() {
            args.push("--rules_config".to_string());
            args.push(format!("{}/.rules.verible_lint", worktree.root_path()));
        }

        args
    }
}

impl zed::Extension for OneHDLExtension {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            verible: Default::default(),
            veridian: Default::default(),
            slang: Default::default(),
            svls: Default::default(),
        }
    }

    fn language_server_initialization_options(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<zed::serde_json::Value>> {
        if id.as_ref() != "one-hdl" {
            return Ok(None);
        }
        let settings = zed::settings::LspSettings::for_worktree("one-hdl", worktree)?;
        Ok(core_options(settings))
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<zed::Command> {
        match language_server_id.as_ref() {
            Slang::LANGUAGE_SERVER_ID => Ok(zed::Command {
                command: self.slang.get_binary(language_server_id, worktree)?,
                args: Vec::new(),
                env: Vec::new(),
            }),
            Veridian::LANGUAGE_SERVER_ID => Ok(zed::Command {
                command: self.veridian.get_binary(language_server_id, worktree)?,
                args: Vec::new(),
                env: Vec::new(),
            }),
            Verible::LANGUAGE_SERVER_ID => Ok(zed::Command {
                command: self.verible.get_binary(language_server_id, worktree)?,
                args: Self::verible_args(worktree),
                env: Vec::new(),
            }),
            Svls::LANGUAGE_SERVER_ID => Ok(zed::Command {
                command: self.svls.get_binary(language_server_id, worktree)?,
                args: Vec::new(),
                env: Vec::new(),
            }),
            "one-hdl" => Ok(zed::Command {
                command: worktree
                    .which("one-hdl-lsp")
                    .ok_or("one-hdl-lsp not found in PATH. Build the pinned One HDL core and add core/target/release to Zed’s PATH")?,
                args: Vec::new(),
                // Workspace settings can select only tools allowed by the host.
                env: worktree.shell_env().into_iter().filter(|(key, _)| {
                    matches!(key.as_str(), "ONE_HDL_LSP_TOOLS" | "ONE_HDL_SLANG" | "ONE_HDL_IVERILOG" | "ONE_HDL_VERILATOR" | "ONE_HDL_GHDL" | "ONE_HDL_BSC")
                }).collect(),
            }),
            "bsv" => Ok(zed::Command {
                command: worktree
                    .which("bsv-lsp")
                    .ok_or("bsv-lsp not found in PATH. Build the pinned One HDL core and add core/target/release to Zed’s PATH")?,
                args: Vec::new(),
                env: Vec::new(),
            }),
            id => Err(format!("unknown language server `{id}`")),
        }
    }
}

zed::register_extension!(OneHDLExtension);

fn core_options(settings: zed::settings::LspSettings) -> Option<zed::serde_json::Value> {
    let Some(tools) = settings
        .settings
        .as_ref()
        .and_then(|v| v.get("projectDiagnostics"))
        .and_then(|v| v.as_array())
    else {
        return settings.initialization_options;
    };
    let mut options = settings
        .initialization_options
        .unwrap_or_else(|| zed::serde_json::json!({}));
    let mut selected = Vec::new();
    for name in tools.iter().filter_map(|value| value.as_str()) {
        if matches!(name, "slang" | "iverilog" | "verilator" | "ghdl" | "bsc")
            && !selected.contains(&name)
        {
            selected.push(name);
        }
    }
    options.as_object_mut()?.insert(
        "projectDiagnostics".into(),
        zed::serde_json::json!(selected),
    );
    Some(options)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compiler_settings_are_data_only() {
        assert_eq!(core_options(Default::default()), None);
        let options = core_options(zed::settings::LspSettings {
            initialization_options: Some(zed::serde_json::json!({"fileLists":["sources.f"]})),
            settings: Some(
                zed::serde_json::json!({"projectDiagnostics":["slang","-f","slang","iverilog","ghdl","bsc","bsc",false],"args":["--version"]}),
            ),
            ..Default::default()
        });
        assert_eq!(
            options,
            Some(
                zed::serde_json::json!({"fileLists":["sources.f"],"projectDiagnostics":["slang","iverilog","ghdl","bsc"]})
            )
        );
    }
}

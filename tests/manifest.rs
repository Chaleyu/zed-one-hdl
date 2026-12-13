use std::fs;
use std::path::{Component, Path, PathBuf};

use zed_extension_api::serde_json::Value;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn extension_manifest_declares_verilog_and_systemverilog() {
    let manifest = fs::read_to_string(manifest_dir().join("extension.toml")).unwrap();

    assert!(manifest.contains("id = \"zen-verilog\""));
    assert!(manifest.contains("languages = [\"Verilog\", \"SystemVerilog\"]"));
    let snippets = manifest
        .lines()
        .find(|l| l.starts_with("snippets = "))
        .unwrap();
    for language in ["verilog", "systemverilog", "scala"] {
        assert!(snippets.contains(&format!("\"./snippets/{language}.json\"")));
    }
    assert!(!manifest.contains("[grammars.scala]"));
    assert!(!manifest_dir().join("languages/scala/config.toml").exists());
    assert!(manifest.contains("[grammars.systemverilog]"));
    assert!(manifest.contains("[[capabilities]]"));
}

#[test]
fn language_configs_cover_supported_languages() {
    for (language, name, suffixes, grammar) in [
        (
            "verilog",
            "Verilog",
            "[\"v\", \"vh\", \"vl\"]",
            "systemverilog",
        ),
        (
            "systemverilog",
            "SystemVerilog",
            "[\"sv\", \"svh\"]",
            "systemverilog",
        ),
        ("bsv", "Bluespec SystemVerilog", "[\"bsv\"]", "bsv"),
        ("vhdl", "VHDL", "[\"vhd\", \"vhdl\"]", "vhdl"),
        ("tcl", "Tcl", "[\"tcl\"]", "tcl"),
        ("xdc", "XDC", "[\"xdc\"]", "tcl"),
    ] {
        let path = manifest_dir()
            .join("languages")
            .join(language)
            .join("config.toml");
        let config = fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));

        assert!(config.contains(&format!("name = \"{name}\"")));
        assert!(config.contains(&format!("grammar = \"{grammar}\"")));
        assert!(config.contains(&format!("path_suffixes = {suffixes}")));
        assert!(
            path.with_file_name("highlights.scm").is_file(),
            "missing highlights for {language}"
        );

        if language == "verilog" || language == "systemverilog" {
            for query in ["brackets.scm", "indents.scm", "outline.scm"] {
                assert!(
                    path.with_file_name(query).is_file(),
                    "missing {} for {language}",
                    query
                );
            }
        }
    }
}

#[test]
fn extension_manifest_declares_all_grammars() {
    let manifest = fs::read_to_string(manifest_dir().join("extension.toml")).unwrap();
    for grammar in ["systemverilog", "bsv", "vhdl", "tcl"] {
        assert!(
            manifest.contains(&format!("[grammars.{grammar}]")),
            "missing grammar {grammar}"
        );
    }
}

#[test]
fn snippets_are_valid_zed_snippet_files() {
    for language in ["verilog", "systemverilog", "scala"] {
        let path = manifest_dir()
            .join("snippets")
            .join(format!("{language}.json"));
        let raw = fs::read_to_string(&path).unwrap();
        let snippets: Value = zed_extension_api::serde_json::from_str(&raw)
            .unwrap_or_else(|err| panic!("invalid snippets at {}: {err}", path.display()));
        let entries = snippets
            .as_object()
            .expect("snippet file must be an object");

        assert!(
            entries.len() >= 10,
            "{language} should have useful snippets"
        );
        for (name, snippet) in entries {
            assert!(!name.trim().is_empty());
            assert!(
                snippet.get("prefix").is_some() && snippet.get("body").is_some(),
                "snippet `{name}` in {language} is missing prefix or body"
            );
        }
    }
}

#[test]
fn language_server_binary_paths_stay_inside_the_extension_directory() {
    use zen_verilog::language_server::{
        slang::Slang, svls::Svls, verible::Verible, veridian::Veridian, LanguageServer,
    };

    fn check<S: LanguageServer>() {
        for (os, arch) in [
            (
                zed_extension_api::Os::Mac,
                zed_extension_api::Architecture::Aarch64,
            ),
            (
                zed_extension_api::Os::Linux,
                zed_extension_api::Architecture::X8664,
            ),
            (
                zed_extension_api::Os::Windows,
                zed_extension_api::Architecture::X8664,
            ),
        ] {
            let path = S::binary_path(S::DOWNLOAD_TAG, os, arch).unwrap();
            let path = Path::new(path.as_str());
            assert!(!path.is_absolute());
            assert!(!path.components().any(|c| matches!(c, Component::ParentDir)));
        }
    }

    check::<Verible>();
    check::<Slang>();
    check::<Svls>();
    check::<Veridian>();
}

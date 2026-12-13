use tree_sitter::{Language, Query};
use tree_sitter_language::LanguageFn;
extern "C" {
    fn tree_sitter_bsv() -> *const ();
    fn tree_sitter_systemverilog() -> *const ();
    fn tree_sitter_tcl() -> *const ();
    fn tree_sitter_vhdl() -> *const ();
}
fn main() {
    let languages = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("run with cargo run"),
    ).join("../../languages");
    for (name, parser) in [
        (
            "bsv",
            tree_sitter_bsv as unsafe extern "C" fn() -> *const (),
        ),
        ("systemverilog", tree_sitter_systemverilog),
        ("verilog", tree_sitter_systemverilog),
        ("tcl", tree_sitter_tcl),
        ("xdc", tree_sitter_tcl),
        ("vhdl", tree_sitter_vhdl),
    ] {
        let language: Language = unsafe { LanguageFn::from_raw(parser) }.into();
        for entry in std::fs::read_dir(languages.join(name)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "scm") {
                Query::new(&language, &std::fs::read_to_string(&path).unwrap())
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                println!("ok {name}/{}", path.file_name().unwrap().to_string_lossy());
            }
        }
    }
}

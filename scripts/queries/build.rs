fn main() {
    for grammar in ["bsv", "systemverilog", "tcl", "vhdl"] {
        let base = if grammar == "bsv" {
            "../../core/grammars/tree-sitter-bsv/src".to_owned()
        } else {
            format!("../../grammars/{grammar}/src")
        };
        let mut c = cc::Build::new();
        c.include(&base)
            .warnings(false)
            .file(format!("{base}/parser.c"));
        if grammar == "tcl" {
            c.file(format!("{base}/scanner.c"));
        }
        println!("cargo:rerun-if-changed={base}");
        c.compile(grammar);
    }
}

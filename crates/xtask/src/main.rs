use std::{env, error::Error, process::Command};

type Result = std::result::Result<(), Box<dyn Error>>;

fn run(program: &str, args: &[&str]) -> Result {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if !status.success() {
        return Err(format!("{program} {args:?} exited with {status}").into());
    }
    Ok(())
}

fn main() -> Result {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let args: Vec<_> = env::args().skip(1).collect();
    let root =
        std::path::PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("run via cargo xtask")?)
            .join("../..");
    env::set_current_dir(root)?;
    let tests = "core/crates/hdl-lsp/tests";
    match args.first().map(String::as_str) {
        Some("check") => {
            run("node", &["scripts/verify.mjs"])?;
            run("cargo", &["test", "--locked", "--workspace"])?;
            run(
                "cargo",
                &[
                    "test",
                    "--locked",
                    "--workspace",
                    "--manifest-path",
                    "core/Cargo.toml",
                ],
            )?;
            run(
                "cargo",
                &[
                    "build",
                    "--locked",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "--bins",
                ],
            )?;
            for test in [
                "smoke",
                "hdl_smoke",
                "project_smoke",
                "structure_smoke",
                "graph_smoke",
                "chisel_smoke",
                "spinalhdl_smoke",
                "editor_map_smoke",
                "diagnostics_smoke",
                "compilers_smoke",
                "design_smoke",
                "interfaces_smoke",
            ] {
                run(python, &[&format!("{tests}/{test}.py")])?;
            }
            run(
                "cargo",
                &[
                    "build",
                    "--locked",
                    "--release",
                    "--target",
                    "wasm32-wasip2",
                ],
            )
        }
        Some("queries") => run(python, &["scripts/check-queries.py"]),
        Some("bench") => {
            run(
                "cargo",
                &[
                    "build",
                    "--locked",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "--bins",
                ],
            )?;
            run(python, &[&format!("{tests}/benchmark.py")])
        }
        Some("lint") if args.len() > 2 => {
            let tool = &args[1];
            let mut flags = match tool.as_str() {
                "iverilog" => vec!["-g2012", "-tnull"],
                "verilator" => vec!["--lint-only"],
                _ => return Err("expected iverilog or verilator".into()),
            };
            for path in &args[2..] {
                if path.starts_with('-') || !std::path::Path::new(path).is_file() {
                    return Err(format!("expected source file: {path}").into());
                }
                flags.push(path);
            }
            run(tool, &flags)
        }
        _ => Err(
            "usage: cargo xtask check | queries | bench | lint <iverilog|verilator> <files...>"
                .into(),
        ),
    }
}

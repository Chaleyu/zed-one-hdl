"""Compile every Zed query against its pinned grammar. Requires Python 3.11+."""
from pathlib import Path
import subprocess
import tomllib

root = Path(__file__).resolve().parents[1]


def git(directory, *args):
    return subprocess.check_output(["git", *args], cwd=directory, text=True).strip()


manifest = tomllib.loads((root / "extension.toml").read_text())
for name, spec in manifest["grammars"].items():
    if name == "bsv":
        if spec["repository"] != "https://github.com/Chaleyu/one-hdl-core" or spec.get("path") != "grammars/tree-sitter-bsv":
            raise SystemExit("BSV grammar must use the workspace source")
        if git(root / "core", "rev-parse", "HEAD") != spec["commit"]:
            raise SystemExit("BSV parser differs from the Zed pin")
        continue
    directory = root / "grammars" / name
    if not directory.exists():
        directory.mkdir(parents=True)
        git(directory, "init", "-q")
        git(directory, "fetch", "--depth=1", spec["repository"], spec["commit"])
        git(directory, "checkout", "--detach", "FETCH_HEAD")
    if git(directory, "rev-parse", "HEAD") != spec["commit"] or git(directory, "status", "--porcelain", "--untracked-files=no"):
        raise SystemExit(f"{name}: expected clean checkout of {spec['commit']}")
subprocess.run(["cargo", "run", "--locked", "--manifest-path", "scripts/queries/Cargo.toml",
                "--target-dir", "target/queries"], cwd=root, check=True)

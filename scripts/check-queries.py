"""Compile every Zed query against its pinned grammar. Requires Python 3.11+."""
from pathlib import Path
import subprocess
import tomllib

root = Path(__file__).resolve().parents[1]


def git(directory, *args):
    return subprocess.check_output(["git", *args], cwd=directory, text=True).strip()


manifest = tomllib.loads((root / "extension.toml").read_text())
for name, spec in manifest["grammars"].items():
    directory = root / "bsv-grammar" if name == "bsv" else root / "grammars" / name
    if not directory.exists() and name != "bsv":
        directory.mkdir(parents=True)
        git(directory, "init", "-q")
        git(directory, "fetch", "--depth=1", spec["repository"], spec["commit"])
        git(directory, "checkout", "--detach", "FETCH_HEAD")
    if git(directory, "rev-parse", "HEAD") != spec["commit"] or git(directory, "status", "--porcelain", "--untracked-files=no"):
        raise SystemExit(f"{name}: expected clean checkout of {spec['commit']}")
subprocess.run(["cargo", "run", "--locked", "--manifest-path", "scripts/queries/Cargo.toml",
                "--target-dir", "target/queries"], cwd=root, check=True)

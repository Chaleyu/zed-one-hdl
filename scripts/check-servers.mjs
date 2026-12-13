// Verify the commands on the PATH inherited by the current shell or Zed task.
import { readFileSync, realpathSync, accessSync, constants } from "node:fs";
import { dirname, delimiter, isAbsolute, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const version = readFileSync(join(root, "extension.toml"), "utf8").match(/^version = "(.+)"$/m)[1];
function locate(name) {
  const file = process.platform === "win32" ? name + ".exe" : name;
  for (const directory of (process.env.PATH ?? "").split(delimiter)) {
    if (!isAbsolute(directory)) continue;
    try {
      const path = realpathSync(join(directory, file));
      accessSync(path, constants.X_OK);
      return path;
    } catch (error) {
      if (!["ENOENT", "EACCES", "ENOTDIR"].includes(error.code)) throw error;
    }
  }
  throw new Error("missing from PATH");
}
for (const name of ["one-hdl-lsp", "bsv-lsp"]) {
  try {
    const path = locate(name);
    const run = flag => execFileSync(path, [flag], {
      encoding: "utf8", timeout: 4000, maxBuffer: 4096, windowsHide: true,
      stdio: ["ignore", "pipe", "pipe"],
    }).trim();
    if (run("--version") !== name + " " + version) throw new Error("expected " + version);
    if (name === "one-hdl-lsp") {
      const {experimental, version: reported} = JSON.parse(run("--capabilities"));
      if (reported !== version || experimental?.OneHDLProject !== 1 || experimental?.OneHDLStructure !== 1 || experimental?.OneHDLDesign !== 1 || experimental?.OneHDLInterfaces !== 1)
        throw new Error("incompatible project, structure, hierarchy or interface protocol");
    }
    console.log("OK", name, version, path);
  } catch (e) {
    console.error(name + " failed verification (" + e.message.split("\n")[0] + "). Run scripts/build.sh and put core/target/release first on Zed's PATH.");
    process.exitCode = 1;
  }
}

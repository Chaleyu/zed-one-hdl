import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";

const dir = "target/platform/";
const manifest = JSON.parse(readFileSync(dir + "manifest.json", "utf8"));
const sha = (file) => createHash("sha256").update(readFileSync(file)).digest("hex");
assert.equal(sha(dir + manifest.file), manifest.sha256);
assert.equal(sha(dir + "LICENSES.txt"), manifest.licenseSha256);
const bsv = process.platform === "win32" ? "bsv-lsp.exe" : "bsv-lsp";
const file = "core/target/release/" + bsv;
const probe = execFileSync(file, ["--version"], { encoding: "utf8", timeout: 5000 }).trim();
assert.equal(probe, "bsv-lsp " + manifest.version);
copyFileSync(file, dir + bsv);
const report = {
  ...manifest,
  bsv: { file: bsv, probe, sha256: sha(file) },
  core: execFileSync("git", ["-C", "core", "rev-parse", "HEAD"], { encoding: "utf8" }).trim(),
};
writeFileSync(dir + "servers.json", JSON.stringify(report, null, 2) + "\n");

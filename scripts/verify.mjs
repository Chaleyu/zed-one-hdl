#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import { readFileSync, existsSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => { console.error(`FAIL: ${message}`); process.exitCode = 1; };
const ok = (message) => console.log(`ok  ${message}`);

const manifest = read("extension.toml").replaceAll("\r\n", "\n");
const cargo = read("Cargo.toml");
const lib = read("src/lib.rs");

if (!manifest.includes('id = "one-hdl"')) fail("extension.toml id must be one-hdl");
else ok("extension id");
if (!manifest.includes('name = "One HDL"')) fail("extension display name");
const version = manifest.match(/^version = "(.+)"$/m)?.[1];
if (!version || !cargo.includes('version = "' + version + '"')) fail("extension version mismatch");

const languageConfigs = [
  ["verilog", '["v", "vh", "vl"]', "systemverilog"],
  ["systemverilog", '["sv", "svh"]', "systemverilog"],
  ["bsv", '["bsv"]', "bsv"],
  ["vhdl", '["vhd", "vhdl"]', "vhdl"],
  ["tcl", '["tcl"]', "tcl"],
  ["xdc", '["xdc"]', "tcl"],
];
for (const [language, suffixes, grammar] of languageConfigs) {
  const config = read(`languages/${language}/config.toml`);
  if (!config.includes(`path_suffixes = ${suffixes}`)) fail(`${language} suffixes`);
  if (!config.includes(`grammar = "${grammar}"`)) fail(`${language} grammar`);
  if (!existsSync(join(root, "languages", language, "highlights.scm"))) fail(`missing ${language}/highlights.scm`);
}
for (const language of ["verilog", "systemverilog"]) {
  for (const query of ["brackets.scm", "indents.scm", "outline.scm"]) {
    if (!existsSync(join(root, "languages", language, query))) fail(`missing ${language}/${query}`);
  }
}
for (const grammar of ["systemverilog", "bsv", "vhdl", "tcl"]) {
  if (!manifest.includes(`[grammars.${grammar}]`)) fail(`missing grammar ${grammar}`);
}
ok("language configs and queries");

const snippetFiles = ["snippets/verilog.json", "snippets/systemverilog.json", "snippets/scala.json"];
const registration = manifest.split("\n").find(line => line.startsWith("snippets = ")) ?? "";
for (const path of snippetFiles) {
  if (!registration.includes(`"./${path}"`)) fail(`unregistered snippet file: ${path}`);
  const snippets = JSON.parse(read(path));
  const entries = Object.entries(snippets);
  if (entries.length < 10) fail(`${path}: expected at least 10 snippets`);
  const prefixes = new Set();
  for (const [name, snippet] of entries) {
    if (path === "snippets/scala.json") {
      if (!/^chisel[a-z]+$/.test(snippet.prefix) || prefixes.has(snippet.prefix))
        fail(`${path}: ${name} needs a unique chisel prefix`);
      prefixes.add(snippet.prefix);
      if (!Array.isArray(snippet.body) || snippet.body.join("\n").split("$0").length !== 2)
        fail(`${path}: ${name} needs one final tab stop`);
    }
    if (!snippet.prefix || !snippet.body) fail(`${path}: ${name} missing prefix/body`);
  }
  ok(`${path}: ${entries.length} snippets`);
}

for (const server of ["verible", "slang", "veridian", "svls"]) {
  if (!manifest.includes(`[language_servers.${server}]`)) fail(`missing language server ${server}`);
  if (!lib.includes(`${server[0].toUpperCase()}${server.slice(1)}::LANGUAGE_SERVER_ID`)) fail(`src/lib.rs does not dispatch ${server}`);
}
for (const server of ["veridian", "svls"]) {
  const block = manifest.split(`[language_servers.${server}]`)[1]?.split("\n\n")[0] ?? "";
  if (!block.includes("opt_in_languages")) fail(`${server} must be opt-in`);
}
if (!lib.includes("--lsp_enable_hover")) fail("Verible hover flag missing");
if (!lib.includes(".rules.verible_lint")) fail("Verible rules config guard missing");
ok("language server dispatch");

if (!cargo.includes('name = "one-hdl"')) fail("Cargo package name");
if (!cargo.includes('name = "one_hdl"')) fail("Cargo library name");
if (!manifest.includes("[[capabilities]]")) fail("download capability missing");
ok("cargo and manifest metadata");

const git = (...args) => execFileSync("git", args, {cwd: root, encoding: "utf8"}).trim();
if (!existsSync(join(root, "core/crates/hdl-lsp/src/main.rs"))) fail("initialize the core submodule");
const grammar = manifest.split("[grammars.bsv]")[1]?.split("\n\n")[0] ?? "";
if (!read("core/Cargo.toml").includes('version = "' + version + '"')) fail("Core version mismatch");
const pin = git("-C", "core", "rev-parse", "HEAD");
for (const path of ["grammars/tree-sitter-bsv/src/parser.c", "crates/hdl-bsv/Cargo.toml"]) {
  if (!existsSync(join(root, "core", path))) fail("missing shared BSV component: " + path);
}
if (!grammar.includes(`commit = "${pin}"`) || !grammar.includes('path = "grammars/tree-sitter-bsv"') ||
    !grammar.includes('repository = "https://github.com/Chaleyu/one-hdl-core"')) {
  fail("BSV grammar must use the shared core revision");
}
const structural = manifest.split("[language_servers.one-hdl]")[1]?.split("\n\n")[0];
if (!structural?.includes('opt_in_languages = ["Scala", "VHDL", "Bluespec SystemVerilog"]'))
  fail("Scala, VHDL and Bluespec should require explicit opt-in on the shared HDL server");
if (!structural?.includes('"Scala"') || !structural.includes('"Verilog"') || !structural.includes('"SystemVerilog"'))
  fail("Scala and generated RTL must share the One HDL server");
if (manifest.includes("[grammars.scala]")) fail("Keep the Scala grammar with the Scala extension");
if (!manifest.includes("[language_servers.bsv]") || !lib.includes('.which("bsv-lsp")')) fail("BSV server dispatch");

if (!lib.includes('.which("one-hdl-lsp")')) fail("One HDL server dispatch");

if (process.exitCode) {
  console.error("verification failed");
} else {
  console.log("all checks passed");
}

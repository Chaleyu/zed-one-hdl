// Compile the default expansions together so placeholder and Chisel API errors surface.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const cwd = fileURLToPath(new URL("../", import.meta.url));
const read = path => readFileSync(new URL("../" + path, import.meta.url), "utf8");
const snippets = Object.values(JSON.parse(read("snippets/scala.json")));
function expand(prefix) {
  const snippet = snippets.find(s => s.prefix === prefix);
  const values = new Map([["0", ""]]);
  return snippet.body.join("\n").replace(/\$\{(\d+):([^}]*)\}|\$(\d+)/g,
    (_, index, value, mirror) => {
      if (index) values.set(index, value);
      if (!values.has(index ?? mirror)) throw new Error(prefix + " has an unresolved tab stop");
      return values.get(index ?? mirror);
    });
}

const directives = read("demo/chisel/Counter.scala").split("\n").filter(line => line.startsWith("//>"));
const source = [
  ...directives, "import chisel3._", expand("chiselbundle"), expand("chiselmod"),
  "class SnippetCheck extends Module {", expand("chiselio"), "val enable = io.in.orR",
  ...["chiselreg", "chiselnext", "chiselwire", "chiselmux", "chiselwhen", "chiselinst", "chiselvec"].map(expand),
  "}"
].join("\n");
const target = new URL("../target/chisel/", import.meta.url);
mkdirSync(target, { recursive: true });
writeFileSync(new URL("SnippetCheck.scala", target), source);
execFileSync(process.env.SCALA_CLI || "scala-cli",
  ["compile", "target/chisel/SnippetCheck.scala", "--server=false"], { cwd, stdio: "inherit" });

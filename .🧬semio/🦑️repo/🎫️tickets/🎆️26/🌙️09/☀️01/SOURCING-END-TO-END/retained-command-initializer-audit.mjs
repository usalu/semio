import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";
import Parser from "web-tree-sitter";

const require = createRequire(import.meta.url);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const subtree = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const emission = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs";
const required = ["genesis_committed_incarnation", "archive_committed_incarnation"];
const reports = [];

for (const root of [process.cwd(), ...process.argv.slice(2)]) {
  const resolvedRoot = path.resolve(root);
  const candidates = spawnSync("rg", ["--no-ignore", "-l", "-g", "*.rs", "MountedTypedCommandFullOperation", path.join(resolvedRoot, subtree)], { encoding: "utf8" });
  if (candidates.status !== 0) throw new Error(candidates.stderr || "No retained command sites");
  const files = new Set([...candidates.stdout.trim().split("\n"), path.join(resolvedRoot, emission)]);
  const failures = [];
  let checked = 0;
  for (const file of files) {
    const name = path.relative(resolvedRoot, file);
    const tree = parser.parse(fs.readFileSync(file, "utf8"));
    for (const expression of tree.rootNode.descendantsOfType("struct_expression")) {
      const type = expression.childForFieldName("name")?.text ?? "";
      if (!type.includes("MountedTypedCommandFullOperation") && !(name === emission && type === "Self")) continue;
      const fields = expression.childForFieldName("body")?.namedChildren ?? [];
      if (fields.some(field => field.type === "base_field_initializer")) continue;
      const names = new Set(fields.map(field => field.childForFieldName("field")?.text ?? field.namedChildren[0]?.text ?? field.text));
      if (type === "Self" && !names.has("original_emission_caller")) continue;
      checked++;
      const missing = required.filter(field => !names.has(field));
      if (missing.length) failures.push({ path: name, line: expression.startPosition.row + 1, missing });
    }
    tree.delete();
  }
  reports.push({ root: resolvedRoot, checked, failures });
}
console.log(JSON.stringify(reports, null, 2));
if (reports[0].checked === 0 || reports[0].failures.length) process.exitCode = 1;

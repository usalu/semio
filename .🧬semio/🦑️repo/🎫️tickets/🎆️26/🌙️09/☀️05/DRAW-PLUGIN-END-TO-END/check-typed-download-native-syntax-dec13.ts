/** 🔍 Compares staged and coordinator Rust parse diagnostics with an independent grammar. */
import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
await Parser.init({ locateFile: () => join(dirname(fileURLToPath(import.meta.resolve("web-tree-sitter"))), "tree-sitter.wasm") });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", import.meta.dir)), "out", "tree-sitter-rust.wasm")));
function errors(source: string) {
  const tree = parser.parse(source), stack = [tree.rootNode], found: string[] = [];
  while (stack.length) {
    const node = stack.pop()!;
    if (node.type === "ERROR" || node.isMissing()) found.push(JSON.stringify([node.type, node.parent?.text ?? node.text]));
    if (node.hasError()) stack.push(...node.children);
  }
  tree.delete();
  return found.sort();
}
const base = Bun.argv[2];
for (const name of ["typed-decl", "typed-comp", "typed-ack"]) {
  const prior = errors(await Bun.file(join(base, name + "-prior.rs")).text());
  const actual = errors(await Bun.file(join(base, name + ".rs")).text());
  assert.deepEqual(actual, prior, name);
  console.log(name, "existing diagnostics:", prior.length);
}
parser.delete();

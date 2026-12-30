/** 🎫️ Independently checks Layout command and action scopes through the Rust grammar. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import Parser from "web-tree-sitter";

const [root, relativePath] = process.argv.slice(2);
const require = createRequire(import.meta.url);
await Parser.init({ locateFile: name => join(dirname(require.resolve("web-tree-sitter")), name) });
const rust = await Parser.Language.load(join(process.cwd(), "node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const parser = new Parser();
parser.setLanguage(rust);
const source = await readFile(join(root, relativePath), "utf8");
const { pageNavigation } = JSON.parse(await readFile(new URL("./layout-app-action-ownership.json", import.meta.url), "utf8"));
const { rootNode } = parser.parse(source);
assert.ok(!rootNode.hasError(), "Rust must parse");
const candidates = rust.query('(call_expression function: (field_expression field: (field_identifier) @method) arguments: (arguments) @args)').matches(rootNode);
const groups = name => candidates.filter(match => match.captures[0].node.text === name).map(match => match.captures[1].node);
const strings = node => node.type === "string_literal" ? [JSON.parse(node.text)] : node.namedChildren.flatMap(strings);
const refs = groups("window_kind_action_refs").map(strings);
const commands = groups("command").map(strings);
assert.equal(refs.length, 2);
assert.ok(refs.every(ref => ref.includes("setActivePage")));
for (const { id, key } of pageNavigation) {
  assert.ok(commands.some(command => command[0] === id && command.includes(key)), id + " has its declared command and shortcut");
  assert.ok(refs.every(ref => !ref.includes(id)), id + " belongs to command scope");
}
console.log("Tree-sitter independently verified both window rosters and their navigation shortcuts.");

import assert from "node:assert/strict";
import Parser from "web-tree-sitter";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(".cache/b/d/m/j/6fdf5f5fded7e2654d30/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const scan = Bun.spawn(["repo", "tools", "exec", "--light", "git", "--", "-c", "core.quotePath=false", "grep", "-l", "-E",
  "(FillStyle|VectorFillHead|CanvasFillJson)::Pattern", "--", "✏️s/🔌️plugins/🖍️draw/**/*.rs", "✏️s/🔌️plugins/📏️layout/**/*.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/**/*.rs"], { stdout: "pipe", stderr: "ignore" });
const paths = (await new Response(scan.stdout).text()).trim().split("\n");
assert.equal(await scan.exited, 0);
const missing = [];
let audited = 0;
for (const path of paths) {
  const tree = parser.parse(await Bun.file(path).text());
  for (const node of tree.rootNode.descendantsOfType(["struct_expression", "struct_pattern"])) {
    const name = node.childForFieldName(node.type === "struct_expression" ? "name" : "type")?.text;
    if (!name || !/\b(?:FillStyle|VectorFillHead|CanvasFillJson)::Pattern$/u.test(name)) continue;
    const fields = node.childForFieldName("body")?.namedChildren ?? node.namedChildren;
    const allowsRemaining = fields.some(field => ["base_field_initializer", "remaining_field_pattern"].includes(field.type));
    const hasOpacity = fields.some(field => (field.childForFieldName("name")?.text ?? field.text) === "opacity");
    audited++;
    if (!allowsRemaining && !hasOpacity) missing.push(`${path}:${node.startPosition.row + 1}`);
  }
}
console.log(`Audited ${audited} pattern expressions and matches across ${paths.length} Rust files.`);
assert.deepEqual(missing, []);

const Parser = require("web-tree-sitter");
const { readFileSync } = require("node:fs");
(async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  for (const file of [
    "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🦀️.rs",
    "🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/row-fields.rs",
    "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget/field-receiver.rs",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🧪️tests/🔬️unit/♻️evaluation-capacity.rs"
  ]) {
    const tree = parser.parse(readFileSync(file, "utf8"));
    if (tree.rootNode.hasError()) throw new Error(file + " contains Rust parse errors");
    tree.delete(); console.log("Parsed", file);
  }
  parser.delete();
})().catch(error => { console.error(error); process.exitCode = 1; });

const Parser = require("web-tree-sitter");
const fs = require("node:fs");
const path = require("node:path");
(async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
  const base = path.resolve(__dirname, "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/📥️selected-widget");
  const host = path.resolve(__dirname, "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/✏️host-authoring/🏗️construction-and-registry/🦀️.rs");
  if (parser.parse(fs.readFileSync(host, "utf8")).rootNode.hasError()) throw new Error("host construction syntax error");
  console.log("host construction parsed");
  const hostTests = path.resolve(__dirname, "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🦀️.rs");
  if (parser.parse(fs.readFileSync(hostTests, "utf8")).rootNode.hasError()) throw new Error("host tests syntax error");
  console.log("host tests parsed");
  { const source = fs.readFileSync(path.resolve(__dirname, "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🧪️tests/🔬️action-producer/🦀️.rs"), "utf8"); if (parser.parse(source).rootNode.hasError()) throw new Error("action-producer test syntax"); console.log("action-producer tests parsed"); }
  for (const relative of ["🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/🦀️.rs", "🧰️framework/🔨️modules/🛠️tool-machine/🕸️node-graph-edit/row-fields.rs"]) { const source = fs.readFileSync(path.resolve(__dirname, "../../../../../../../", relative), "utf8"); if (parser.parse(source).rootNode.hasError()) throw new Error(relative + " syntax error"); console.log(relative + " parsed"); }
  for (const name of ["candidate.rs", "sequence.rs", "mapping.rs", "induced-wires.rs", "identity.rs", "wire-output.rs", "packet.rs", "owned-wires.rs", "source-handoff.rs", "placement.rs", "mutation-plan.rs", "mutation-output.rs", "widget-leaves.rs", "emission-owner.rs", "selection-cursor.rs", "original-json.rs", "ordered-rows.rs", "field-receiver.rs", "selection-owner.rs", "capture-owner.rs", "phase-driver.rs", "typed-completion.rs", "wire-identity.rs", "🦀️.rs"]) {
    if (parser.parse(fs.readFileSync(path.join(base, name), "utf8")).rootNode.hasError()) throw new Error(name + " syntax error");
    console.log(name + " parsed");
  }
})().catch(error => { console.error(error); process.exitCode = 1; });

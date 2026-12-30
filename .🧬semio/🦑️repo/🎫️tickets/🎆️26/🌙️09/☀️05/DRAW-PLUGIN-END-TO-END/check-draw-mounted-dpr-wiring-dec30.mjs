/** 🔬️ Checks the mounted preparation declaration and both runtime forwards against current source. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));

function errors(source) {
  const tree = parser.parse(source);
  const found = [];
  const visit = node => {
    if (node.type === "ERROR" || node.isMissing()) found.push([node.startPosition.row, node.startPosition.column, node.type, node.text]);
    else if (node.hasError()) node.children.forEach(visit);
  };
  if (tree.rootNode.hasError()) visit(tree.rootNode);
  tree.delete();
  return found;
}

let definitions = 0, calls = 0;
for (const path of process.argv.slice(2)) {
  const source = await readFile(path, "utf8");
  const actual = errors(source);
  const comparison = source.replace(/, _?window_transients: &[\w:]*WindowTransientOwnerRegistry/g, "")
    .replace(/,\s*&self\.stores\.window_transient_store/g, "")
    .replace(/, window_transients, view, grant/g, ", view, grant");
  assert.deepEqual(actual, errors(comparison), "New parser error in " + path);
  for (const line of source.split("\n").filter(line => line.includes("mounted_job_prepare_snapshot_read("))) {
    if (line.includes("fn mounted_job_prepare_snapshot_read(")) {
      definitions++;
      assert.match(line, /WindowConfigOwnerRegistry, _?window_transients: &[\w:]*WindowTransientOwnerRegistry/);
    } else {
      calls++;
      assert.match(line, /,\s*(?:window_transients|&self\.stores\.window_transient_store),/);
    }
  }
  if (actual.length) console.log(path + ": pre-existing parser diagnostics are unchanged (" + actual.length + ")");
}
assert.equal(definitions, 14);
assert.equal(calls, 5);
const source = await readFile("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs", "utf8");
assert.match(source, /filter\(\|window\| window\.window_kind_id == DRAWING_PLAY_WINDOW_CANVAS\)/);
assert.match(source, /borrow_committed::<canvas_window::transient::DrawingCanvasWindowTransientOwner>\(&window\.id, window_transients\.document_generation\(\)\)/);
assert.match(source, /let measurement = state\.viewport_measurement\?;[\s\S]*?let center = config\.framed\.then_some\(\[config\.viewport\.x, config\.viewport\.y\]\);[\s\S]*?RasterPane::measured\(center, \[measurement\.css_width, measurement\.css_height\], config\.viewport\.zoom, measurement\.dpr\)/);
assert.match(source, /if fresh \{ scene\.map\(\|scene\| raster_quality::raster_details\(scene, panes\)\)/);
const demand = await readFile(process.argv.at(-1), "utf8");
assert.match(demand, /let bounds = \|\| if .*group\.effect\.is_some\(\)/);
assert.match(demand, /scene\.geometry\.get\(index\)\.and_then\(\|geometry\| geometry\.geometry_bounds\)/);
assert.match(demand, /let bounds = if index == 0 \{ bounds\(\) \} else \{ None \};/);
assert.match(demand, /for batch in pane_batches\(panes\)/);
assert.equal((demand.match(/selection\.insert\(ordinal\)/g) ?? []).length, 2);
assert.match(source, /mounted::prepare_asset_quality\(operation, snapshot, selection\)/);
assert.match(demand, /let density = \|bounds\| batch\.iter\(\)\.flatten\(\)/);
assert.doesNotMatch(demand, /panes\.clone\(\)/);
console.log("Fourteen mounted preparation declarations and five call sites pass the current-source checks.");
parser.delete();

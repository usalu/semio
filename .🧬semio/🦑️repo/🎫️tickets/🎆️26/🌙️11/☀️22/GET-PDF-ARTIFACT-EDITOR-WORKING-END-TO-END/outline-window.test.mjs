import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const cases = JSON.parse(readFileSync(new URL("./outline-window-vectors.json", import.meta.url)));
const panels = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️panels/🦀️.rs", import.meta.url), "utf8");

function windowPaths(nodes, cap, offset, count) {
  const stack = [{ nodes, slot: 0, parent: null }];
  const rows = [];
  while (stack.length && rows.length < cap) {
    const frame = stack.at(-1);
    if (frame.slot === frame.nodes.length) {
      stack.pop();
      continue;
    }
    const slot = frame.slot++;
    const index = rows.length;
    const node = frame.nodes[slot];
    rows.push({ slot, parent: frame.parent, node });
    if (node.children?.length) stack.push({ nodes: node.children, slot: 0, parent: index });
  }
  const visible = rows.slice(offset, offset + count).map(({ node, parent, slot }) => {
    const path = [slot];
    while (parent !== null) {
      path.push(rows[parent].slot);
      parent = rows[parent].parent;
    }
    return [path.reverse().join("."), node.title];
  });
  return { visible, truncated: stack.some(frame => frame.slot < frame.nodes.length) };
}
for (const { id, nodes, cap, offset, count, expected, truncated } of cases) {
  test(id, () => assert.deepEqual(windowPaths(nodes, cap, offset, count), { visible: expected, truncated }));
}
test("outline builds dotted action paths only inside the visible row callback", () => {
  const outline = panels.slice(panels.indexOf("struct OutlineRow"), panels.indexOf("pub fn render_layers"));
  assert.match(outline, /struct OutlineRow[^}]+parent: Option<usize>/s);
  const rows = outline.slice(outline.indexOf("fn outline_rows"), outline.indexOf("fn outline_path"));
  assert.match(rows, /if !entry.children.is_empty\(\)/);
  assert.doesNotMatch(rows, /format!|to_string\(\)/);
  assert.match(rows, /open\.iter\(\)\.any\(\|\(_, siblings\)\| siblings\.len\(\) != 0\)/);
  const view = outline.slice(outline.indexOf("pub fn render_outline"));
  assert.match(view, /if truncated[\s\S]+label\("first", "erste"\)/);
  assert.match(view, /tree_window_indexed_section\([\s\S]+\|index\| \{\n\s+let \(path, depth\) = outline_path\(&entries, index\)/);
});

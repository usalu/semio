import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const panels = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️panels/🦀️.rs", import.meta.url), "utf8");
test("a long attachment key does not prevent neighboring rows or Add file", () => {
  const panel = panels.slice(panels.indexOf("pub fn render_attachments("), panels.indexOf("pub fn render_compare("));
  const guard = panel.indexOf("if UiText::try_from_str(&file.id).is_none()");
  assert.ok(guard > panel.indexOf("pdf-attachments-add"));
  assert.ok(guard > panel.indexOf("tree_window_indexed_section(windows, \"pdf-attachments-entries\""));
  const body = panel.slice(guard, panel.indexOf("if editable", guard));
  assert.match(body, /\{id\}-actions-unavailable/);
  assert.match(body, /return row\.try_build\(\)/);
  assert.doesNotMatch(body, /arguments\(/);
  const controls = panel.slice(guard + body.length);
  for (const action of ["{id}-description", "{id}-download", "{id}-remove"]) assert.ok(controls.includes(action), action);
});

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const { cases } = JSON.parse(readFileSync(new URL("./panel-long-value-vectors.json", import.meta.url)));
const panels = readFileSync(process.env.PDF_PANEL_SOURCE ?? new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️panels/🦀️.rs", import.meta.url), "utf8");

for (const [field, unit, count, editable] of cases) {
  test(`${field}: ${count} × ${unit}`, () => {
    assert.equal(new TextEncoder().encode(unit.repeat(count) + "TAIL").length <= 512, editable);
  });
}
test("every panel input requires an exact initial UiText value", () => {
  const block = panels.slice(panels.indexOf("fn input_row("), panels.indexOf("\nfn plain("));
  assert.match(block, /let Some\(value\) = UiText::try_from_str\(value\) else/);
  assert.match(block, /ui::Label\(UiText::clipped\(over_budget\)\)/);
  assert.match(block, /\.value\(value\)\.commit/);
  assert.doesNotMatch(block, /\.value\(UiText::clipped/);
  assert.match(panels, /edit-outline[^\n]+Title is too long to edit here/);
  assert.match(panels, /set-alt-text[^\n]+Alternative text is too long to edit here/);
});
test("accessibility input bindings own their text field and over-budget notice", () => {
  for (const [action, message] of [
    ["set-info-field", "Title is too long to edit here"],
    ["set-language", "Language is too long to edit here"],
    ["set-alt-text", "Alternative text is too long to edit here"],
  ]) {
    const row = panels.split("\n").find(line => line.includes("input_row(") && line.includes('"' + action + '"'));
    assert.ok(row, action);
    assert.ok(row.includes('("field", "text")'), action);
    assert.ok(row.includes(message), action);
  }
});

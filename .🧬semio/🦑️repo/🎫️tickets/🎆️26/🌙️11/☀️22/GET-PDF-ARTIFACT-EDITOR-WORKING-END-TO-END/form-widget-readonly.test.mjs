import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");

test("exact read-only field displays a bounded value without a fill target", () => {
  const inspector = read("✏️editor/🖼️page/🔎️inspector/🦀️.rs");
  const section = inspector.split("fn fill_rows")[1]?.split("let row =")[0];
  assert.ok(section?.includes("form.field(name)"));
  assert.ok(section?.includes("field.widgets.contains(&widget)"));
  assert.ok(section?.includes("field.is_read_only()"));
  assert.ok(section?.includes("read_only_field_row("));
  assert.ok(inspector.includes('say("Hidden", "Verborgen")'));
  const renderer = read("✏️editor/🖼️page/🪟️windows/🦀️.rs");
  assert.match(renderer, /Some\(ObjectRow::Value \{ id, label, value \}\) => value_row\(id, label, value.as_str\(\)\)/);
});

test("fill command checks the same field identity before cloning the form", () => {
  const authoring = read("✏️editor/🖼️page/✍️authoring/🦀️.rs");
  const command = authoring.split("pub fn fill_form_field(")[1]?.split("let widgets =")[0];
  assert.ok(command?.includes("form.field(name)"));
  assert.ok(command?.includes("form.field_mut(name)"));
  assert.ok(command?.indexOf(".is_read_only()") < command.indexOf("form.clone()"));
  const model = read("🧬️schema/📸️snapshot/📐️model/📌️annotations-and-forms/🦀️.rs");
  assert.equal(model.match(/self\.field_address\(name\)/g)?.length, 2);
  assert.match(model, /if found.is_some\(\) \{\s+return None;/);
});

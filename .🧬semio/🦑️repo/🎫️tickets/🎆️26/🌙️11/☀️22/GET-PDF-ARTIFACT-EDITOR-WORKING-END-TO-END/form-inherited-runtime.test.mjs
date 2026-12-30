import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/", import.meta.url);
const read = file => readFileSync(new URL(file, root), "utf8");

test("all form ingress paths select the nearest declared flags, including explicit zero", () => {
  const ordinary = read("🔨️modules/⬇️lift/📚️catalog-and-page-mode/🦀️.rs");
  const projection = read("🧬️schema/🔎️graph-projection/📚️catalog-and-page-mode/🦀️.rs");
  const controlled = read("🔨️modules/⬇️lift/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🦀️.rs");
  for (const text of [ordinary, projection]) {
    assert.match(text, /dict_get\(&dict, "Ff"\)[\s\S]{0,180}u32::try_from\(value\)\.ok\(\)[\s\S]{0,100}unwrap_or\(inherited_flags\)/);
    assert.match(text, /self\.lift_form_field\(item, None, 0, 0\)/);
  }
  assert.match(ordinary, /self\.lift_form_field\(kid, field_type\.as_deref\(\), field\.flags, depth \+ 1\)/);
  assert.match(projection, /self\.lift_form_field\(kid, field_type\.as_deref\(\), flags, depth \+ 1\)/);
  assert.match(controlled, /form_level\(fields, parent\)\.last\(\)\.expect\("PDF form parent"\)\.flags/);
  assert.match(controlled, /lift_form_field_head\(&PdfObject::Ref\(target\), inherited, inherited_flags\)/);
});

test("export emits zero whenever it overrides an inherited nonzero flag", () => {
  const lower = read("🔨️modules/⬆️lower/📚️catalog-and-info/🦀️.rs");
  assert.match(lower, /if field\.flags != inherited_flags \{\s+dict\.push\(entry\("Ff", PdfObject::Int\(field\.flags as i64\)\)\)/);
  assert.match(lower, /lower_form_field\(child, Some\(reference\), field\.flags, cursor\)/);
});

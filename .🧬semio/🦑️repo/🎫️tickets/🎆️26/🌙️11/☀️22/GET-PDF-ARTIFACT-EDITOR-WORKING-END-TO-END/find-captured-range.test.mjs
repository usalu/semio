import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const file = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🔍️search/🦀️.rs", import.meta.url);

test("the compiled Find pattern resolves a selected folded offset to the original UTF-8 range", () => {
  const source = readFileSync(file, "utf8");
  const block = source.split("pub fn range_at(")[1]?.split("pub fn extend_page_hits(")[0];
  assert.ok(block?.includes("self.visit(text"));
  assert.match(block, /if offset == folded_offset \{ selected = Some\(range\); \}/);
  assert.match(block, /offset < folded_offset/);
  assert.match(source, /self\.range_at\(text, offset\)\?/);
});

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const file = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs", import.meta.url);
const source = readFileSync(file, "utf8");

test("image extraction drains one placed-image page before building the next queue", () => {
  const section = source.split("pub fn step(&mut self, snapshot: &PdfSnapshot) -> bool {")[1].split("pub fn message")[0];
  const draining = section.indexOf("self.found.pop_front()");
  const scanning = section.indexOf("self.pages.pop_front()");
  assert.ok(draining >= 0 && draining < scanning);
  assert.match(section, /if let Some\(object\) = self.found.pop_front\(\)/);
  assert.match(section, /return false;\s+}\s+let Some\(index\) = self.pages.pop_front\(\) else \{ return true \};/);
  assert.match(source, /if self\.seen\.insert\(object\.text\.clone\(\)\)/);
});

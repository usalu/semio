import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const fixtures = JSON.parse(readFileSync(new URL("./find-font-slice-vectors.json", import.meta.url), "utf8"));
for (const vector of fixtures) {
  test(vector.name, () => {
    let first = 0;
    let perSlice = 0;
    for (const size of vector.slices) {
      perSlice += new Set(vector.pages.slice(first, first + size).flat()).size;
      first += size;
    }
    assert.equal(first, vector.pages.length);
    assert.equal(perSlice, vector.perSlice);
    assert.equal(vector.pages.reduce((sum, fonts) => sum + new Set(fonts).size, 0), vector.perPage);
  });
}

test("all pages decoded within a Find slice share the originating snapshot's font measurements", () => {
  const source = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs", "utf8");
  assert.match(source, /fn page\(&mut self, index: usize, metrics: &mut FontMeasurements/);
  assert.match(source, /let snapshot = metrics.snapshot\(\)/);
  assert.match(source, /page_objects\(snapshot, index, page, metrics\)/);
  assert.match(source, /self.page\(at, metrics\)/);
  const forced = source.slice(source.indexOf("pub fn results_through"), source.indexOf("pub fn ", source.indexOf("pub fn results_through") + 10));
  assert.equal((forced.match(/FontMeasurements::new\(snapshot\)/g) ?? []).length, 1);
  assert.match(forced, /while [^\n]+\n\s*known = self.advance_measured\(&mut metrics,/);
});

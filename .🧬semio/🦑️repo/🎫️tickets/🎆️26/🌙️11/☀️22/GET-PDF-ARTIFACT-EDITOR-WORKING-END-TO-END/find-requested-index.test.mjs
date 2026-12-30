import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const index = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs", import.meta.url), "utf8");

test("a requested Find ordinal stops scanning when the exact hit first becomes available", () => {
  const block = index.slice(index.indexOf("pub fn results_through("), index.indexOf("pub fn results_in_pages("));
  assert.match(block, /let budget = if required.is_some\(\) \{ 1 \} else \{ usize::MAX \}/);
  assert.match(block, /while !known.complete\(\) && required.is_none_or\(\|hit\| hit >= known.hits\)/);
  assert.match(block, /known = self.advance_measured\(&mut metrics, query, match_case, budget\)/);
});

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/", import.meta.url);

test("a retained document scan compiles once and appends into the same result buffer", async () => {
  const index = await readFile(new URL("🗂️index/🦀️.rs", root), "utf8");
  const search = await readFile(new URL("🔭️view/🔍️search/🦀️.rs", root), "utf8");
  assert.match(index, /pattern: Option<FindPattern>/u);
  const advance = index.slice(index.indexOf("pub fn advance("), index.indexOf("pub fn results("));
  assert.match(advance, /FindPattern::new\(query, match_case\)/u);
  assert.match(advance, /pattern\.extend_page_hits\(/u);
  assert.doesNotMatch(advance, /hits\.extend\(page_hits\(/u);
  assert.match(search, /starts: Vec<Option<usize>>/u);
  assert.match(search, /pub fn extend_page_hits<'a>\(/u);
});

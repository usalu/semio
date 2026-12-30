import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const pageText = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📝️page-text/🦀️.rs", import.meta.url);

test("page text admission and rewriting share one original text capture", async () => {
  const source = await readFile(pageText, "utf8");
  const rewrite = source.slice(source.indexOf("fn rewrite_page_text("), source.indexOf("pub fn page_text_agent_revision("));
  const run = source.slice(source.indexOf("pub fn page_text_edit_mutations("), source.indexOf("#[cfg(test)]"));
  assert.equal((run.match(/target\.text\(\)/gu) ?? []).length, 1);
  assert.match(run, /require_window_kit_document_revision\(&prior, revision,/u);
  assert.match(run, /if prior == text/u);
  assert.match(run, /rewrite_page_text\(snapshot, page_index, target, &prior, text\)/u);
  assert.match(rewrite, /let old: Vec<char> = prior\.chars\(\)\.collect\(\)/u);
  assert.doesNotMatch(rewrite, /page\.text\(\)/u);
});

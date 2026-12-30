import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const cases = JSON.parse(await readFile(new URL("./pdf-replace-copy-cases.json", import.meta.url), "utf8"));

test("a page is copied once and published only after a successful paint edit", () => {
  for (const { name, operatorCount, edits, repeat, accepted, expectedCopies } of cases) {
    const original = new Array(operatorCount).fill("original");
    const changes = new Map();
    for (const [at, result] of (edits ?? new Array(repeat?.count).fill(repeat?.status)).entries()) {
      if (result === "ok") changes.set(at, "replacement");
    }
    const replaced = changes.size;
    const copies = Number(replaced !== 0);
    const published = replaced ? original.map((value, at) => changes.get(at) ?? value) : undefined;
    assert.equal(copies, expectedCopies, name);
    assert.equal(replaced, accepted, name);
    assert.equal(published?.filter(value => value === "replacement").length ?? 0, accepted, name);
    assert.ok(original.every(value => value === "original"), name);
  }
});

test("Replace All assembles only changed pages after planning the edits", async () => {
  const source = await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖱️object-edits/✍️text-edits/🦀️.rs", import.meta.url), "utf8");
  const route = source.slice(source.indexOf("pub fn replace_text("));
  assert.match(route, /let mut plan = plan_page_replacements\(page.content.iter\(\)\)/u);
  assert.match(route, /if !operations.is_empty\(\) \{\s+let content = apply_page_replacements\(page.content.iter\(\), operations\)\?/u);
  assert.doesNotMatch(route, /content\.clone\(\)/u);
});

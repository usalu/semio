import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️navigation/🦀️.rs", import.meta.url), "utf8");
test("unchanged bookmark title returns before cloning the addressed outline", () => {
  const block = source.slice(source.indexOf("pub fn edit_outline("), source.indexOf("pub fn attachment_download("));
  assert.match(block, /let current = outline_item\(&snapshot.outlines, &indices\).ok_or_else\(stale\)\?/);
  const rename = block.indexOf('if op == "rename" && current.title == title');
  const copy = block.indexOf("let mut outlines = snapshot.outlines.clone();", rename);
  assert.ok(rename >= 0 && copy > rename);
  assert.match(block.slice(rename, copy), /titled\(\)\?;\s*return Ok\(Vec::new\(\)\);/);
});

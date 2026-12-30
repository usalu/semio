import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️navigation/🦀️.rs", import.meta.url), "utf8");
test("unchanged attachment descriptions return before cloning the attachment", () => {
  const block = source.slice(source.indexOf("pub fn describe_attachment("), source.indexOf("pub fn navigation_edit("));
  assert.match(block, /file\.description\.as_deref\(\) == description \{ return Ok\(Vec::new\(\)\); \}/);
  const lookup = block.indexOf("require_embedded_file(snapshot, id)?");
  const noOp = block.indexOf("return Ok(Vec::new())");
  const copy = block.indexOf("file.clone()");
  assert.ok(lookup >= 0 && lookup < noOp && noOp < copy);
  assert.match(block, /description\.map\(str::to_owned\)/);
});

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️navigation/🦀️.rs", import.meta.url), "utf8");

test("attachment suffixes use one ordered set instead of repeated full file scans", () => {
  const block = source.split("fn attachment_id(")[1]?.split("pub fn add_attachment(")[0];
  assert.ok(block?.includes("BTreeSet"));
  assert.match(block, /strip_prefix\(name\)/);
  assert.match(block, /!suffix.starts_with\('0'\)/);
  assert.match(source, /let id = attachment_id\(snapshot, name\)/);
  assert.doesNotMatch(source, /while snapshot\.embedded_files\.iter\(\).any\(\|file\| file.id == id\)/);
});

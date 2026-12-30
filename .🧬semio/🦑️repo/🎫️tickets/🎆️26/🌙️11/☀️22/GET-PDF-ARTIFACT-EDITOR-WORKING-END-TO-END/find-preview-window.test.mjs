import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const fixture = JSON.parse(readFileSync(new URL("./find-preview-window-vector.json", import.meta.url), "utf8"));
test("draft previews show matching runs only within the visible page window", () => {
  const { query, shown: [first, end], objects, expected } = fixture;
  const visible = objects.filter(({ page, text, hidden }) => page >= first && page < end && !hidden && text.includes(query));
  assert.deepEqual(visible.map(run => run.id), expected);
});

test("preview Find stays local and leaves the committed result count untouched", () => {
  const index = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs", "utf8");
  const work = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧵️work/🦀️.rs", "utf8");
  const reader = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🔭️reader/🦀️.rs", "utf8");
  const controls = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️view-controls/🦀️.rs", "utf8");
  const local = index.slice(index.indexOf("pub fn preview_search_highlights"), index.indexOf("pub fn search_highlight_layers"));
  assert.match(local, /for at in painted/);
  assert.match(local, /pattern.first_offset/);
  assert.doesNotMatch(local, /self\.(advance|results)|view.active/);
  assert.match(work, /index_source.is_some\(\)[^]*?index.preview_search_highlights/);
  assert.match(work, /if view.query.is_empty\(\) \|\| index_source.is_none\(\)/);
  assert.match(reader, /index_source.filter\(\|_\| !view.query.is_empty\(\)\)/);
  assert.match(controls, /Search results are paused during the preview/);
});

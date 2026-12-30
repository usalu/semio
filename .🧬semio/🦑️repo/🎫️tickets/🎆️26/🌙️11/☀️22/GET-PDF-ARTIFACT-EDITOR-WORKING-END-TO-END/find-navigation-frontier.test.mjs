import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const sources = files => files.map(file => readFileSync(file, "utf8"));
const paths = ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧵️work/🦀️.rs","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🔭️reader/🦀️.rs"];

const fixtures = JSON.parse(readFileSync(new URL("./find-navigation-frontier-vectors.json", import.meta.url), "utf8"));
for (const vector of fixtures) {
  test(vector.title, () => {
    const { count, complete, expected, moves } = vector;
    let active = vector.active;
    let offset = 0;
    for (const move of moves) {
      const known = move === 1 ? active === null ? count > 0 : active + 1 < count : active > 0 && active < count;
      if (!complete && !known) break;
      active = count === 0 ? null : active === null ? move === 1 ? 0 : count - 1 : (active + move + count) % count;
      offset++;
    }
    assert.equal(active, expected);
    assert.deepEqual(moves.slice(offset), vector.pending);
  });
}

test("Find navigation queues at the frontier and shares one atomic selection update between hosts", () => {
  const [index, work, reader] = sources(paths);
  assert.match(index, /scan.pending_navigation.push_back\(forward\)/);
  assert.match(index, /scan.pending_navigation.front\(\)/);
  assert.match(index, /scan.pending_navigation.pop_front\(\)/);
  assert.match(index, /if !complete && !known_neighbor/);
  assert.match(work, /index.defer_find_navigation\(current, forward\)/);
  assert.match(work, /page::PageLayout::of\(previous\) != page::PageLayout::of\(next\)/);
  assert.match(work, /next_sheet\.as_ref\(\).unwrap_or\(&sheet\)/);
  assert.match(work, /if let Some\(page::FindDestination \{ active, page, anchor \}\) = update.navigation/);
  assert.match(reader, /view_navigation_step/);
});

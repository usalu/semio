import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const cases = JSON.parse(await readFile(new URL("./pdf-batch-range-ownership-cases.json", import.meta.url), "utf8"));
const pageSource = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/", import.meta.url);

function selection(text, count) {
  const ranges = [];
  for (const part of text.split(",").map(value => value.trim()).filter(Boolean)) {
    const parsed = /^(\d+)(?:\s*-\s*(\d+))?$/u.exec(part);
    if (!parsed) return null;
    const first = Number(parsed[1]), last = Number(parsed[2] ?? parsed[1]);
    if (first < 1 || last < first || last > count) return null;
    ranges.push([first - 1, last - 1]);
  }
  return ranges.length ? ranges : null;
}

function unique(ranges) {
  const pages = [];
  let next = 0;
  for (const [first, last] of [...ranges].sort(([first], [second]) => first - second)) {
    for (let at = Math.max(first, next); at <= last; at++) pages.push(at);
    next = Math.max(next, last + 1);
  }
  return pages;
}

test("batch selection removes overlapping ranges while ordered input retains every occurrence", () => {
  for (const { range, total, ordered, batch } of cases) {
    const ranges = selection(range, total);
    assert.deepEqual(ranges && ranges.flatMap(([first, last]) => Array.from({ length: last - first + 1 }, (_, index) => first + index)), ordered, range);
    assert.deepEqual(ranges && unique(ranges), batch, range);
  }
  const picked = unique(Array.from({ length: 1_000 }, () => [0, 9_999]));
  assert.equal(picked.length, 10_000);
  assert.equal(picked.at(-1), 9_999);
});

test("only positional batch edits use the unique range parser", async () => {
  const [planner, route] = await Promise.all(["✍️authoring/🦀️.rs", "🧭️navigation/🦀️.rs"].map(asset => readFile(new URL(asset, pageSource), "utf8")));
  assert.match(route, /batch_pages\(snapshot, op, &parse_batch_page_selection\(/u);
  assert.match(planner, /parse_page_selection\(group, snapshot.pages.len\(\)\)/u);
  const batch = planner.slice(planner.indexOf("pub fn parse_batch_page_selection("), planner.indexOf("fn never_cancelled("));
  assert.match(batch, /picks\.extend\(first\.max\(next\)\.\.=last\)/u);
});

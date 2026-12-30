import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const cases = JSON.parse(await readFile(new URL("./thumbnail-range-budget-cases.json", import.meta.url), "utf8"));

function formatSelection(pages) {
  const ranges = [];
  let start, previous;
  const flush = () => {
    if (start !== undefined) ranges.push(start === previous ? String(start) : start + "-" + previous);
  };
  for (const index of pages) {
    const page = index + 1;
    if (previous !== page - 1) {
      flush();
      start = page;
    }
    previous = page;
  }
  flush();
  return ranges.join(",");
}

test("contiguous pages fit and oversized sparse selections remain fully selected", () => {
  for (const { name, segments, length, expected } of cases) {
    const pages = segments.flatMap(([first, count, step]) => Array.from({ length: count }, (_, index) => first + step * index));
    const ranges = formatSelection(pages);
    if (length !== undefined) assert.equal(ranges.length, length, name);
    const admitted = ranges.length > 0 && ranges.length <= 512;
    assert.equal(admitted, expected !== null, name);
    if (expected !== null && expected !== "fits") assert.equal(ranges, expected, name);
    if (admitted) {
      const decoded = ranges.split(",").flatMap(part => {
        const [start, end = start] = part.split("-").map(Number);
        return Array.from({ length: end - start + 1 }, (_, index) => start + index - 1);
      });
      assert.deepEqual(decoded, pages, name);
    }
  }
});

test("thumbnail actions preserve the range protocol and render an oversized selection", async () => {
  const source = await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🖼️thumbnails/🦀️.rs", import.meta.url), "utf8");
  assert.match(source, /fn thumbnail_page_ranges\(/u);
  const route = source.slice(source.indexOf("fn selection_actions("));
  assert.match(route, /let Some\(pages\) = thumbnail_page_ranges\(chosen\) else/u);
  assert.match(route, /pdf-thumbnails-selection-limit/u);
  assert.match(route, /\("extract-pages", vec!\[\("extra", pages\.as_str\(\)\)\]\)/u);
  assert.match(route, /\("edit-pages", vec!\[\("extra", op\), \("text", pages\.as_str\(\)\)\]\)/u);
});

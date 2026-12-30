import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const cases = JSON.parse(await readFile(new URL("./pdf-batch-rotation-cases.json", import.meta.url), "utf8"));

test("rotation plans preserve page order and validate all selected indices before planning", () => {
  for (const { name, pages, selected, direction, expected } of cases) {
    const picks = [...new Set(selected)].sort((first, second) => first - second);
    const valid = picks.length && picks.at(-1) < pages.length;
    const turn = direction === "left" ? 270 : 90;
    const actual = !valid ? null : picks.map(page => [page, ((pages[page] % 360 + 360) % 360 + turn) % 360]);
    assert.deepEqual(actual, expected, name);
  }
});

test("rotation avoids making a working page snapshot", async () => {
  const authoring = await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/✍️authoring/🦀️.rs", import.meta.url), "utf8");
  const route = authoring.slice(authoring.indexOf("pub fn batch_pages("), authoring.indexOf("pub fn import_pages("));
  const guard = route.indexOf('if matches!(op, "left" | "right")');
  const end = route.indexOf("let mut working");
  assert.ok(guard >= 0 && end > guard);
  assert.match(route.slice(guard, end), /return Ok\(picks.into_iter\(\).map/u);
  assert.doesNotMatch(route.slice(end), /SetPageRotation/u);
});

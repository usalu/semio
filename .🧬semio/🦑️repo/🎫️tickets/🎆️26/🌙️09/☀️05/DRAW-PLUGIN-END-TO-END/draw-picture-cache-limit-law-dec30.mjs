import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import test from "node:test";
const fixture = JSON.parse(await readFile(new URL('../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️cache-limit.json', import.meta.url)));
const legacy = process.argv.includes("--legacy");
test("bounded cache preserves useful entries and rejects oversized cache admission", () => {
  const entries = [];
  for (const [index, step] of fixture.steps.entries()) {
    if (step.put) {
      const row = step.put;
      if (legacy || row.bytes <= fixture.limit) {
        const found = entries.findIndex(entry => entry[0] === row.key && entry[1] === row.side);
        if (found >= 0) entries.splice(found, 1);
        entries.push([row.key, row.side, row.kind, row.bytes]);
        while ((legacy ? entries.length > 1 : entries.length > 0) && entries.reduce((sum, entry) => sum + entry[3], 0) > fixture.limit) entries.shift();
      }
    } else {
      const found = entries.findIndex(entry => entry[0] === step.touch.key && entry[1] === step.touch.side);
      assert.notEqual(found, -1);
      entries.push(entries.splice(found, 1)[0]);
    }
    assert.deepEqual(entries, step.expected, `step ${index + 1}`);
    assert.ok(entries.reduce((sum, entry) => sum + entry[3], 0) <= fixture.limit);
  }
});

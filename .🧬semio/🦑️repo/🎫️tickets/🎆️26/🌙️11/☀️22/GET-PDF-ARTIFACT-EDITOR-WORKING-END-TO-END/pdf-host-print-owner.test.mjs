import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";

const cases = JSON.parse(await readFile(new URL("./pdf-host-print-owner-cases.json", import.meta.url), "utf8"));
const source = await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🎯️replay-shell-command-effect/🟦️.ts", "utf8");
const opening = '  } else if (actionId === PRINT_DOCUMENT_COMMAND_ID_V1) {\n';
const start = source.indexOf(opening) + opening.length;
const end = source.indexOf('  } else if (actionId.startsWith("os.directory."))', start);
assert.ok(start >= opening.length && end > start);
const run = new Function("isCurrentEffectOwner", "effectOwner", "argsRecord", "printPagesV1", "browserHostPrinterV1", "document", "refuseReplay", "return (async () => {\n" + source.slice(start, end) + "\n})();");

for (const row of cases) test(row.name, async () => {
  const oracle = new DatabaseSync(":memory:");
  try {
    const expected = oracle.prepare("SELECT ? AND ? AS calls, CASE WHEN ? AND NOT ? THEN 'invalid-request' WHEN ? AND ? AND ? AND NOT ? THEN 'print-unavailable' END AS message")
      .get(...[row.initial, row.valid, row.initial, row.valid, row.initial, row.valid, row.onReturn, row.opened].map(Number));
    assert.deepEqual({ ...expected }, { calls: row.calls, message: row.message });
  } finally { oracle.close(); }
  const owner = Symbol("document");
  let current = row.initial, calls = 0, message = null;
  const result = await run(value => {
    assert.equal(value, owner);
    return current;
  }, owner, {}, () => row.valid ? ["<svg/>"] : null,
  () => ({ print: async (pages, stillCurrent) => {
    calls++;
    assert.deepEqual(pages, ["<svg/>"]);
    assert.equal(stillCurrent(), true);
    current = row.onReturn;
    await Promise.resolve();
    assert.equal(stillCurrent(), row.onReturn);
    return row.opened;
  } }), {}, value => { message = value; });
  assert.equal(calls, row.calls);
  assert.equal(message, row.message);
  assert.equal(result, row.result);
});

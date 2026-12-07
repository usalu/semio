/** 🧪 Verifies publication startup and fallback boundaries. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runPublishedBrowserOrRepair } from "./layout-browser-launch-path.mjs";

const rows = JSON.parse(readFileSync(new URL("./layout-browser-launch-path.json", import.meta.url), "utf8"));
for (const row of rows) {
  const calls = [];
  const result = await runPublishedBrowserOrRepair(
    async () => { calls.push("serve"); return row.server; },
    async () => { calls.push("repair"); return { outcome: row.repair ?? { phase: "journeys", code: 0 }, started: true }; },
  );
  assert.deepEqual(result, row.expected, row.name);
  assert.deepEqual(calls, row.calls, row.name);
}
console.log(rows.length + " publication startup fixtures passed");

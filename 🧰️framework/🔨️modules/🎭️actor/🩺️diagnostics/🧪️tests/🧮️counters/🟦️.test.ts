/** 🧮️ The host runtime counters count only into a harness-installed object. */
import { strict as assert } from "node:assert";
import { test } from "../../../../⚙️runtime/🧪️test/🟦️.ts";
import { countRuntime, type RuntimeCounterName } from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

for (const row of fixture.cases)
  test(row.name, () => {
    const host = globalThis as { __semioCounters?: Record<string, number> };
    if (row.armed) host.__semioCounters = {};
    try {
      for (const name of row.counts) countRuntime(name as RuntimeCounterName);
      assert.deepEqual(host.__semioCounters ?? null, row.expected);
    } finally {
      delete host.__semioCounters;
    }
  });

import { test } from "node:test";
import assert from "node:assert/strict";
import { freshness } from "../📜️script.ts";
import cases from "./📋️.json" with { type: "json" };
for (const row of cases)
  test("telemetry " + row.expected + " age " + row.age, () => {
    assert.equal(freshness({ at: 100000 - row.age, watts: row.watts }, 100000), row.expected);
  });

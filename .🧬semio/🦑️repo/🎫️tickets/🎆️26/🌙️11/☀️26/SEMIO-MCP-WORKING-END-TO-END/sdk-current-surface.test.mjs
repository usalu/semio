import assert from "node:assert/strict";
import { test } from "node:test";
import { Database } from "bun:sqlite";
import expected from "./sdk-current-surface.json" with { type: "json" };
import { verifySdkSurface } from "./sdk-current-surface.mjs";

test("the public surface must have the exact unique identifiers", () => {
  const cases = [
    { ...expected },
    { ...expected, tools: ["unexpected_tool", ...expected.tools.slice(1)] },
    { ...expected, resources: [...expected.resources, expected.resources[0]] },
    { ...expected, resourceTemplates: expected.resourceTemplates.map(uri => uri.replace("{jobHandle}", "{jobId}")) },
    { ...expected, prompts: expected.prompts.slice(1) },
  ];
  const db = new Database(":memory:");
  try {
    const sameSet = db.query(`
      SELECT COUNT(*) = COUNT(DISTINCT value) AND
        NOT EXISTS (SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2)) AND
        NOT EXISTS (SELECT value FROM json_each(?2) EXCEPT SELECT value FROM json_each(?1)) AS matches
      FROM json_each(?1)
    `);
    const decisions = cases.map(candidate => {
      const agrees = Object.keys(expected).every(key => sameSet.get(
        JSON.stringify(candidate[key]), JSON.stringify(expected[key]),
      ).matches === 1);
      if (agrees) assert.doesNotThrow(() => verifySdkSurface(candidate));
      else assert.throws(() => verifySdkSurface(candidate));
      return agrees;
    });
    assert.deepEqual(decisions, [true, false, false, false, false]);
  } finally {
    db.close();
  }
});

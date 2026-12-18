import assert from "node:assert/strict";
import { test } from "node:test";
import { Database } from "bun:sqlite";
import expected from "./sdk-current-surface.json" with { type: "json" };
import probes from "./sdk-static-probes.json" with { type: "json" };
import { probeSdkReadSurface, verifySdkSurface } from "./sdk-current-surface.mjs";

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

test("the serving SDK probes every static resource and every localized prompt", async () => {
  const unavailable = new Map(probes.resources.filter(row => row.unavailable).map(row => [row.uri, row.unavailable]));
  const client = {
    async readResource({uri}) {
      if (unavailable.has(uri)) throw Object.assign(new Error(uri), {data: {gatewayCode: unavailable.get(uri)}});
      return {contents: [{uri, text: "{}"}]};
    },
    async getPrompt({name, arguments: {locale}}) {
      return {messages: [{role: "user", content: {type: "text", text: `${name} ${locale}`}}]};
    },
  };
  const observed = await probeSdkReadSurface(client);
  const db = new Database(":memory:");
  try {
    const resources = db.query(`
      SELECT listed.value AS uri, COALESCE(json_extract(rule.value, '$.unavailable'), 'read') AS outcome
      FROM json_each(?1) AS listed JOIN json_each(?2) AS rule
      ON listed.value = json_extract(rule.value, '$.uri') ORDER BY listed.key
    `).all(JSON.stringify(expected.resources), JSON.stringify(probes.resources));
    assert.equal(resources.length, expected.resources.length);
    assert.deepEqual(observed.resources, resources);
    assert.deepEqual(observed.prompts, expected.prompts.map(name => ({name, locales: ["en", "de"]})));
  } finally {
    db.close();
  }
  await assert.rejects(probeSdkReadSurface({...client, readResource: async () => ({contents: []})}));
  await assert.rejects(probeSdkReadSurface({...client, getPrompt: async () => ({messages: ["same copy"]})}));
  await assert.rejects(probeSdkReadSurface({...client, readResource: async () => {
    throw Object.assign(new Error("workspace gone"), {data: {gatewayCode: "NOT_FOUND"}});
  }}), /workspace gone/);
});

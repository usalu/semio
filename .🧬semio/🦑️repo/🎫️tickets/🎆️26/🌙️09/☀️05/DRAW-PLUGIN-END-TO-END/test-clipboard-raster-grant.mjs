import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {createClipboardRasterGrant} from "./clipboard-raster-grant.DRAFT.mjs";
const require = createRequire(import.meta.url);
const Ajv = require("ajv/dist/2020").default;
const cases = JSON.parse(await readFile(new URL("./clipboard-raster-grant.cases.json", import.meta.url)));
const schema = JSON.parse(await readFile(new URL("./clipboard-raster-grant.schema.json", import.meta.url)));
assert.equal(new Ajv().validate(schema, cases), true);
for (const row of cases) {
  const source = {}, entry = {}, destination = {}, operation = {};
  const scope = {source, entry, destination, operation};
  const root = {version:1,root:"ab".repeat(32),size:4,pages:1};
  const known = JSON.stringify(root);
  let currentEntry = entry, calls = 0;
  const controller = new AbortController();
  const grant = createClipboardRasterGrant({source, entry, destination, operation, roots:[root],
    isCurrent: () => currentEntry === entry,
    isKnown: (actor, value) => actor === source && JSON.stringify(value) === known && row.mutation !== "root",
    verifyChains: async (_, signal, current) => {
      if (row.mutation === "replace-during-read") currentEntry = {};
      if (row.mutation === "cancel-during-read") controller.abort();
      if (row.mutation === "chain-failure") throw Error("incomplete chain");
      await Promise.resolve();
      current();
      signal.throwIfAborted();
    }});
  if (["entry","source","destination","operation"].includes(row.mutation)) scope[row.mutation] = {};
  if (row.mutation === "cancel") controller.abort();
  const result = await grant.publish(scope, controller.signal, () => { calls++; }).then(() => true, () => false);
  assert.equal(result, row.accepted, row.name);
  assert.equal(calls, Number(row.accepted), row.name);
  if (result) await assert.rejects(() => grant.publish(scope, controller.signal, () => { calls++; }));
}
console.log(`Passed ${cases.length} grant cases and schema validation`);

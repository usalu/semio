import assert from "node:assert/strict";
import { test } from "node:test";
import { readMapPositions, waitForMapPositions } from "./map-inspection.mjs";

test("reads and waits for numeric position descriptions in the Map inspector", async () => {
  const calls = [];
  const description = { filter: ({ hasText }) => ({ waitFor: async options => calls.push([hasText, options]) }), innerText: async () => " 17 " };
  const page = { locator: selector => { calls.push(selector); return description; } };
  assert.equal(await readMapPositions(page, 123), 17);
  await waitForMapPositions(page, 18, 123);
  assert.equal(calls[0], '[id="panel:framework.panel.inspection/gis2d-play-inspector.positions-count"] [data-slot="tree-description"]');
  assert(calls[1][0].test(" 17 "));
  assert(!calls[1][0].test("Positions 17"));
  assert(calls[3][0].test("18"));
  assert(!calls[3][0].test("180"));
});

test("rejects counts outside safe integer range", async () => {
  const page = { locator: () => ({ filter: () => ({ waitFor: async () => {} }), innerText: async () => "9007199254740992" }) };
  await assert.rejects(readMapPositions(page, 1), /safe integer/);
});

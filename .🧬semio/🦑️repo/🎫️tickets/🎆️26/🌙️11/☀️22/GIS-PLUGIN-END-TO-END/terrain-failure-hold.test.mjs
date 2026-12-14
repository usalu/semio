import assert from "node:assert/strict";
import { test } from "node:test";
import { holdFailedTerrainStage } from "./terrain-failure-hold.mjs";

test("holds only a failed Terrain stage for its exact origin until marker removal", async () => {
  let now = 1000, reads = 0, sleeps = 0;
  const read = async () => ++reads <= 2 ? JSON.stringify({ origin: "http://127.0.0.1:1234", expiresAtMs: 4000 }) : null;
  const sleep = async ms => { sleeps++; now += ms; };
  await holdFailedTerrainStage({ stage: "gis3d", failures: 1, origin: "http://127.0.0.1:1234", read, now: () => now, sleep });
  assert.equal(sleeps, 1);
  assert.equal(reads, 3);
});

test("expires on its original deadline even if the marker is extended", async () => {
  let now = 1000, reads = 0;
  const read = async () => JSON.stringify({ origin: "http://127.0.0.1:1234", expiresAtMs: ++reads === 1 ? 2500 : 999999 });
  await holdFailedTerrainStage({ stage: "gis3d-deep", failures: 1, origin: "http://127.0.0.1:1234", read, now: () => now, sleep: async ms => { now += ms; } });
  assert(now <= 2500);
});

test("does not hold successful, unrelated, invalid, foreign, or oversized-expiry requests", async () => {
  for (const [stage, failures, marker] of [["gis3d", 0, { origin: "http://127.0.0.1:1234", expiresAtMs: 2000 }], ["gis2d", 1, { origin: "http://127.0.0.1:1234", expiresAtMs: 2000 }], ["shell", 1, { origin: "http://127.0.0.1:1234", expiresAtMs: 2000 }], ["gis3d", 1, { origin: "http://127.0.0.1:1235", expiresAtMs: 2000 }], ["gis3d", 1, { origin: "http://127.0.0.1:1234", expiresAtMs: 601001 }], ["gis3d", 1, null]]) {
    let slept = false;
    await holdFailedTerrainStage({ stage, failures, origin: "http://127.0.0.1:1234", read: async () => marker === null ? "not json" : JSON.stringify(marker), now: () => 1000, sleep: async () => { slept = true; } });
    assert.equal(slept, false);
  }
});

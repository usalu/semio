import { test } from "node:test";
import { strict as assert } from "node:assert";
import { cleanMix, activeMix } from "./mix.mjs";

test("mix preferences are bounded and apply mute before solo", () => {
  const ids = ["one", "two", "three"];
  assert.deepEqual(cleanMix({ muted: ["one", "one", "other"], solo: ["two", "three"] }, ids), { muted: ["one"], solo: ["two", "three"] });
  assert.deepEqual(activeMix(ids, { muted: ["two"], solo: ["two", "three"] }), ["three"]);
  assert.deepEqual(activeMix(ids, { muted: ids, solo: [] }), []);
  assert.deepEqual(cleanMix({ muted: Array.from({length: 100}, (_, i) => String(i)) }, Array.from({length: 100}, (_, i) => String(i))).muted.length, 8);
});

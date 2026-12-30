import test from "node:test";
import assert from "node:assert/strict";
import { createDefaultScene } from "./engine.mjs";
import { compareReference } from "./comparison.mjs";

test("reference compares simulated selected pair and uses explicit fallback", () => {
  const original = createDefaultScene(),
    current = structuredClone(original),
    source = current.sources[0].id,
    receiver = current.receivers[0].id;
  current.room.width = 12;
  current.receivers[0].heading=65;
  original.receivers[0].heading=-30;
  const data = compareReference(current, original, source, receiver);
  assert.equal(data.matched, true);
  assert.equal(data.pair.receiverHeading,-30);
  assert.notEqual(data.baseline.rt60, data.current.rt60);
  assert.equal(original.room.width, 10);
  const missing = structuredClone(original);
  missing.sources[0].id = "other";
  missing.receivers[0].id = "other-listener";
  const fallback = compareReference(current, missing, source, receiver);
  assert.equal(fallback.matched, false);
  assert.equal(fallback.pair.sourceId, "other");
  assert.equal(fallback.pair.receiverId, "other-listener");
  assert.equal(fallback.pair.receiverHeading,-30);
});

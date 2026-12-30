import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import JSON5 from "json5";

const max = 96;
const min = max - 3;
const uri = (byte, count) => "data:image/png;base64," + byte.repeat(count);
const later = ["second ☕ \"title\" \\ ]", uri("L", 119)];
const encode = rows => {
  const serialized = rows.map(row => JSON.stringify(row));
  let end = 1;
  const cuts = serialized.slice(0, -1).map(row => {
    end += Buffer.byteLength(row) + 1;
    return end - 1;
  });
  return { bytes: Buffer.from("[" + serialized.join(",") + "]"), cuts };
};
function segment({bytes, cuts}, align) {
  const segments = [];
  const countLimit = Math.ceil(bytes.length / max);
  for (let begin = 0; begin < bytes.length;) {
    let stop = Math.min(begin + min, bytes.length);
    while (stop < bytes.length && (bytes[stop] & 0xc0) === 0x80) stop++;
    if (align) {
      stop = cuts.find(position => position > begin && position < stop &&
        segments.length + 1 + Math.ceil((bytes.length - position) / min) <= countLimit) ?? stop;
    }
    const raw = bytes.subarray(begin, stop);
    assert.ok(raw.length > 0 && raw.length <= max);
    assert.ok(Buffer.from(raw.toString()).equals(raw));
    segments.push(raw);
    begin = stop;
  }
  assert.ok(Buffer.concat(segments).equals(bytes));
  assert.deepEqual(JSON5.parse(Buffer.concat(segments).toString()), JSON.parse(bytes.toString()));
  return segments;
}
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const reusedBytes = (before, after) => {
  const saved = new Set(before.map(digest));
  return after.filter(bytes => saved.has(digest(bytes))).reduce((sum, bytes) => sum + bytes.length, 0);
};

test("a bounded row split keeps later bytes reusable without adding page segments", () => {
  const previous = encode([["first", uri("A", 52)], later]);
  const next = encode([["first", uri("B", 57)], later]);
  const oldFixed = segment(previous, false);
  const newFixed = segment(next, false);
  const oldAligned = segment(previous, true);
  const newAligned = segment(next, true);
  assert.ok(oldAligned.length <= oldFixed.length && newAligned.length <= newFixed.length);
  assert.equal(reusedBytes(oldFixed, newFixed), 0);
  assert.equal(reusedBytes(oldAligned, newAligned), next.bytes.length - next.cuts[0]);
});

test("a short lane remains fixed when an early cut would increase page segments", () => {
  const tiny = encode([["a", "small"], ["界", "base"]]);
  assert.deepEqual(segment(tiny, true), segment(tiny, false));
});

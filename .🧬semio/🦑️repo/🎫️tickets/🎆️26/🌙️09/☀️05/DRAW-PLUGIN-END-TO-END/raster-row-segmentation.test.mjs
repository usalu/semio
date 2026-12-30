import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import test from "node:test";
import JSON5 from "json5";

const fixture = JSON.parse(await readFile(new URL("./raster-row-segmentation.json", import.meta.url), "utf8"));
const digest = value => createHash("sha256").update(value).digest("hex");
function uri(seed, size) {
  let out = "";
  for (let i = 0; out.length < size; i++) out += digest(`${seed}:${i}`);
  return "data:image/png;base64," + out.slice(0, size);
}
function makeRows(which) { return fixture.assets.map(asset => [asset.id, uri(asset.seed, asset[which])]); }
function encodedRows(rows) {
  return rows.length ? rows.map((row, i) => Buffer.from((i ? "," : "[") + JSON.stringify(row) + (i === rows.length - 1 ? "]" : ""))) : [Buffer.from("[]")];
}
function chunks(buffer, limit, offset = 0) {
  const parts = [];
  for (let start = 0; start < buffer.length;) {
    let end = Math.min(start + limit, buffer.length);
    while (end < buffer.length && (buffer[end] & 0xc0) === 0x80) end--;
    assert.ok(end > start, "a whole UTF-8 code point must fit");
    parts.push({ start: offset + start, end: offset + end, bytes: buffer.subarray(start, end) });
    start = end;
  }
  return parts;
}
function fixed(rows, limit) { return chunks(Buffer.concat(encodedRows(rows)), limit); }
function aligned(rows, limit) {
  let offset = 0;
  return encodedRows(rows).flatMap(row => { const result = chunks(row, limit, offset); offset += row.length; return result; });
}
function checked(rows, limit, maximum) {
  const rowChunks = aligned(rows, limit);
  if (rowChunks.length <= maximum) return { kind: "aligned", parts: rowChunks };
  const fallback = fixed(rows, limit);
  if (fallback.length > maximum) throw new RangeError("segment metadata capacity");
  return { kind: "fixed", parts: fallback };
}
function validate(rows, parts, limit) {
  const bytes = Buffer.concat(parts.map(part => part.bytes));
  assert.deepEqual(parts.map((part, i) => part.start === (i ? parts[i - 1].end : 0)), parts.map(() => true));
  assert.ok(parts.every(part => part.bytes.length > 0 && part.bytes.length <= limit));
  for (const part of parts) new TextDecoder("utf-8", { fatal: true }).decode(part.bytes);
  assert.equal(bytes.toString("utf8"), JSON.stringify(rows));
  assert.deepEqual(JSON.parse(bytes.toString("utf8")), rows);
  assert.deepEqual(JSON5.parse(bytes.toString("utf8")), rows);
  assert.equal(digest(bytes), digest(Buffer.from(JSON.stringify(rows))));
}
function reuse(previous, next, laterStart) {
  const available = new Set(previous.map(part => `${part.bytes.length}:${digest(part.bytes)}`));
  return next.reduce((sum, part) => sum + (available.has(`${part.bytes.length}:${digest(part.bytes)}`) ? Math.max(0, part.end - Math.max(part.start, laterStart)) : 0), 0);
}

test("row boundaries preserve unchanged URI chunks across earlier length changes", () => {
  const before = makeRows("before"), after = makeRows("after"), limit = fixture.segmentBytes;
  const oldFixed = fixed(before, limit), newFixed = fixed(after, limit);
  const oldAligned = aligned(before, limit), newAligned = aligned(after, limit);
  for (const [rows, parts] of [[before, oldFixed], [after, newFixed], [before, oldAligned], [after, newAligned]]) validate(rows, parts, limit);
  const laterStart = encodedRows(after)[0].length;
  const laterBytes = Buffer.concat(encodedRows(after).slice(1)).length;
  const fixedReuse = reuse(oldFixed, newFixed, laterStart), alignedReuse = reuse(oldAligned, newAligned, laterStart);
  assert.equal(alignedReuse, laterBytes);
  assert.ok(alignedReuse > fixedReuse);
  assert.ok(newAligned.length <= fixture.segmentLimit);
  const upperBound = encodedRows(after).reduce((sum, row) => sum + Math.ceil(row.length / (limit - 3)), 0);
  assert.ok(newAligned.length <= upperBound);
  console.log(JSON.stringify({ laterBytes, fixedReuse, alignedReuse, fixedSegments: newFixed.length, alignedSegments: newAligned.length, upperBound }));
});

test("metadata cap falls back without truncation and changed bytes fail digest", () => {
  const rows = makeRows("after"), limit = fixture.segmentBytes;
  const fallback = checked(rows, limit, fixed(rows, limit).length);
  assert.equal(fallback.kind, "fixed");
  validate(rows, fallback.parts, limit);
  assert.throws(() => checked(rows, limit, fallback.parts.length - 1), /segment metadata capacity/u);
  const altered = Buffer.concat(fallback.parts.map(part => part.bytes));
  const original = digest(altered);
  altered[Math.floor(altered.length / 2)] ^= 1;
  assert.notEqual(digest(altered), original);
  assert.deepEqual(JSON5.parse(Buffer.concat(aligned([], limit).map(part => part.bytes)).toString()), []);
});

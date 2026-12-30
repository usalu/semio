/** 🧳 Verifies the pinned large backup through the current AP1 browser intake. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createDocumentArchiveEncoderV1, decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { openPortableArchiveBlobV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";

const fixture = process.argv[2];
assert(fixture);
const input = Bun.file(fixture);
const reference = await readFile(fixture);
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
assert.equal(digest(reference), "25cfb19e4745ac9a9d0008f59a33407a70f3576558cc816f17ba004c0f6ea3b0");
assert.equal(reference.subarray(0, 8).toString("ascii"), "SEMIOAP1");
const declared = Number(reference.readBigUInt64BE(8));
assert.equal(declared, reference.length - 16);
const control = new AbortController();
const points: number[] = [];
const start = performance.now();
const opened = await openPortableArchiveBlobV1(input, { signal: control.signal, progress(bytes, total) {
  assert.equal(total, declared);
  points.push(bytes);
} });
const elapsedMs = performance.now() - start;
assert.deepEqual(Buffer.from(opened.archive), reference.subarray(16));
assert.equal(digest(opened.archive), "486ebda7858bb7a674265a231315b55636097b8fdcb7934bda9710fcca2e44ae");
assert.equal(points[0], 0);
assert.equal(points.at(-1), declared);
assert(points.slice(1).every((point, index) => point > points[index]! && point - points[index]! <= 65536 && (point - points[index]! === 65536 || point === declared)));
const impossible = async () => { throw Error("this fixture has no external content closure"); };
const restored = await opened.restore([], impossible, { get: impossible, put: impossible }, control.signal);
assert.equal(restored.size, declared);
const cursor = createDocumentArchiveEncoderV1(decodeDocumentArchiveBytes(opened.archive));
assert.equal(cursor.length, declared);
const encoded = createHash("sha256");
let emitted = 0;
const page = new Uint8Array(65536);
for (let length = cursor.write(page); length !== 0; length = cursor.write(page)) {
  assert(length === Math.min(page.length, declared - emitted));
  encoded.update(page.subarray(0, length));
  emitted += length;
}
assert.equal(emitted, declared);
assert.equal(encoded.digest("hex"), digest(opened.archive));
const cancelled = new AbortController();
const reason = new Error("cancelled after the first page");
const cancelledPoints: number[] = [];
await assert.rejects(openPortableArchiveBlobV1(input, { signal: cancelled.signal, progress(bytes) {
  cancelledPoints.push(bytes);
  if (bytes > 0) cancelled.abort(reason);
} }), error => error === reason);
assert.deepEqual(cancelledPoints, [0, 65536]);
console.log(JSON.stringify({ canonicalBytes: declared, pages: points.length - 1, elapsedMs, cancelledAt: cancelledPoints.at(-1), closureEntries: 0 }));

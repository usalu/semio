import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { parseRange, rangeResponse, responseLength } from "./range.mjs";

const vectors = JSON.parse(await readFile(new URL("./range-vectors.json", import.meta.url)));
for (const { header, length, ...expected } of vectors) assert.deepEqual(parseRange(header, length), expected);
for (const header of ["", "items=1-2", "bytes=1-2,4-5", "bytes=2-1", "bytes=-", "bytes=a-b"]) assert.equal(parseRange(header, 10), null);
const bytes = new TextEncoder().encode("abcdefghij");
let pulled = 0, cancelled = false;
const response = new Response(new ReadableStream({ pull(controller) { if (pulled === bytes.length) return controller.close(); controller.enqueue(bytes.subarray(pulled, ++pulled)); }, cancel() { cancelled = true; } }), { headers: { "content-type": "application/octet-stream" } });
const partial = rangeResponse(response, { start: 2, end: 4 }, 10);
assert.equal(partial.status, 206); assert.equal(partial.headers.get("content-range"), "bytes 2-4/10"); assert.equal(partial.headers.get("content-length"), "3"); assert.equal(await partial.text(), "cde");
assert.ok(pulled < bytes.length); assert.equal(cancelled, true);
assert.equal(await responseLength(new Response(bytes)), 10);
const empty = rangeResponse(new Response(bytes), { unsatisfiable: true }, 10); assert.equal(empty.status, 416); assert.equal(empty.headers.get("content-range"), "bytes */10");
console.log("PASS: byte range vectors, bounded streaming, length and 416 response");

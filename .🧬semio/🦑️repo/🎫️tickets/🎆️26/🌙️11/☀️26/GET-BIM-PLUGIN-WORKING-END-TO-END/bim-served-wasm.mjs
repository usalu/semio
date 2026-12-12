import assert from "node:assert/strict";
import {createHash} from "node:crypto";

export async function verifyServedWasmStreamV1(stream, expected) {
  assert.ok(Number.isSafeInteger(expected.bytes) && expected.bytes > 0, "Invalid served WASM size");
  assert.match(expected.sha256, /^[a-f0-9]{64}$/u, "Invalid served WASM digest");
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of stream) {
    assert.ok(chunk instanceof Uint8Array, "Invalid served WASM chunk");
    assert.ok(chunk.byteLength <= expected.bytes - bytes, "Served WASM exceeds its receipt");
    hash.update(chunk);
    bytes += chunk.byteLength;
  }
  assert.equal(bytes, expected.bytes, "Served WASM size differs from receipt");
  assert.equal(hash.digest("hex"), expected.sha256, "Served WASM digest differs from receipt");
}

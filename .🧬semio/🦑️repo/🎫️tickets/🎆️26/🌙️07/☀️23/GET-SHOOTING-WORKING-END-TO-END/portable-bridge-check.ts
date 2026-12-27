import { strict as assert } from "node:assert";
import { blake3 } from "@noble/hashes/blake3.js";

const CHUNK_BYTES = 65_536;
const digest = (content: Uint8Array) => Buffer.from(blake3(content));

/** 🧪️ Verifies the Bridge fixture independently of the archive and byte-store readers. */
export function verifyArchivedBridge(file: Buffer, original: Buffer): string {
  assert.equal(original.length, 367772, "Expected the Bridge GLB");
  assert(file.length >= 16, "Archive header is truncated");
  assert.equal(file.toString("ascii", 0, 8), "SEMIOAP1");
  const documentLength = Number(file.readBigUInt64BE(8));
  assert(Number.isSafeInteger(documentLength) && documentLength > 0 && documentLength <= file.length - 16, "Invalid canonical document length");

  const blobs = new Map<string, Buffer>();
  let cursor = 16 + documentLength;
  while (cursor < file.length) {
    assert(cursor + 4 <= file.length, "Incomplete blob length");
    const length = file.readUInt32BE(cursor);
    cursor += 4;
    assert(length > 0 && length <= CHUNK_BYTES && cursor + length <= file.length, "Invalid blob extent");
    const bytes = file.subarray(cursor, cursor + length);
    const address = digest(bytes).toString("hex");
    assert(!blobs.has(address), "Duplicate archive blob");
    blobs.set(address, bytes);
    cursor += length;
  }

  const children: Buffer[] = [];
  for (let offset = 0; offset < original.length; offset += CHUNK_BYTES) {
    children.push(digest(original.subarray(offset, offset + CHUNK_BYTES)));
  }
  const expectedRoot = Buffer.concat(children);
  const rootAddress = digest(expectedRoot).toString("hex");
  assert.deepEqual(blobs.get(rootAddress), expectedRoot, "The archived Bridge tree root is missing or changed");
  const pieces = children.map(address => {
    const bytes = blobs.get(address.toString("hex"));
    assert(bytes, "The archived Bridge tree is missing a leaf");
    return bytes;
  });
  assert.deepEqual(Buffer.concat(pieces), original, "The archived Bridge bytes differ from the selected GLB");
  return `semio-blob:${rootAddress}:${original.length}b`;
}

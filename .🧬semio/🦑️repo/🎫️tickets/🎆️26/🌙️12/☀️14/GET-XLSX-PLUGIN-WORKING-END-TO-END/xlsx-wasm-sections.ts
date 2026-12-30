/** 📦 Accounts for the release's packed WASM sections without loading the complete core into memory. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { join } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";

const [directory, wanted] = process.argv.slice(2);
assert(directory && wanted, "provide the site directory and exact WASM path from its packing receipt");
const receipt = await Bun.file(join(directory, "🧾️packed.json")).json() as {
  files: { path: string; bytes: number; sha256: string; encodedBytes: number; parts: { path: string; bytes: number; sha256: string }[] }[];
};
const asset = receipt.files.find(file => file.path === wanted);
assert(asset, "the packing receipt does not own this module");

let encoded = 0;
async function* packedBytes() {
  for (const part of asset!.parts) {
    const hash = createHash("sha256");
    let bytes = 0;
    for await (const chunk of createReadStream(join(directory, part.path))) {
      hash.update(chunk);
      bytes += chunk.length;
      yield chunk;
    }
    assert.equal(bytes, part.bytes);
    assert.equal(hash.digest("hex"), part.sha256);
    encoded += bytes;
  }
}
const decoded = createGunzip();
const finished = pipeline(Readable.from(packedBytes()), decoded);
void finished.catch(() => {});
const reader = decoded[Symbol.asyncIterator]();
const hash = createHash("sha256");
let chunk = new Uint8Array();
let consumedInChunk = 0;
let readBytes = 0;

async function hasBytes(): Promise<boolean> {
  while (consumedInChunk === chunk.length) {
    const entry = await reader.next();
    if (entry.done) return false;
    chunk = entry.value;
    consumedInChunk = 0;
    hash.update(chunk);
  }
  return true;
}

async function byte(): Promise<number> {
  assert(await hasBytes(), "truncated WASM section");
  readBytes++;
  return chunk[consumedInChunk++]!;
}

async function length(): Promise<number> {
  let total = 0;
  for (let shift = 0; shift < 35; shift += 7) {
    const value = await byte();
    total += (value & 0x7f) * 2 ** shift;
    if (value < 0x80) {
      assert(total <= 0xffffffff, "WASM section length exceeds u32");
      return total;
    }
  }
  throw Error("unterminated WASM section length");
}

const magic = [];
for (let index = 0; index < 8; index++) magic.push(await byte());
assert.deepEqual(magic, [0, 97, 115, 109, 1, 0, 0, 0]);
const sections = [];
while (await hasBytes()) {
  const offset = readBytes;
  const id = await byte();
  const bytes = await length();
  const limit = readBytes + bytes;
  assert(limit <= asset.bytes, "section crosses packing receipt length");
  let name: string | undefined;
  if (id === 0) {
    const size = await length();
    assert(size <= 4_096 && readBytes + size <= limit, "invalid custom section name length");
    const text = new Uint8Array(size);
    for (let index = 0; index < size; index++) text[index] = await byte();
    name = new TextDecoder("utf-8", { fatal: true }).decode(text);
  }
  while (readBytes < limit) {
    assert(await hasBytes(), "truncated WASM section body");
    const advance = Math.min(chunk.length - consumedInChunk, limit - readBytes);
    consumedInChunk += advance;
    readBytes += advance;
  }
  sections.push({ id, name, offset, bytes });
}
await finished;
assert.equal(readBytes, asset.bytes);
assert.equal(encoded, asset.encodedBytes);
assert.equal(hash.digest("hex"), asset.sha256);
console.log(JSON.stringify({ asset: asset.path, decodedBytes: readBytes, encodedBytes: encoded, sections }));

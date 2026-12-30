/** 🧾️ Reads core WebAssembly section sizes without buffering a decompressed release module. */
import {createReadStream} from "node:fs";
import {compose} from "node:stream";
import {createGunzip} from "node:zlib";

const file = process.argv[2];
if (!file) throw Error("Expected a core WebAssembly or gzip file");
const source = createReadStream(file);
const stream = file.endsWith(".gz.bin") || file.endsWith(".gz") ? compose(source, createGunzip()) : source;
const chunks = stream[Symbol.asyncIterator]();
let chunk: Uint8Array = new Uint8Array(), offset = 0, bytes = 0;

async function available(): Promise<boolean> {
  if (offset < chunk.length) return true;
  const next = await chunks.next();
  if (next.done) return false;
  chunk = next.value;
  offset = 0;
  return true;
}

async function transfer(length: number, output?: Uint8Array): Promise<void> {
  for (let copied = 0; copied < length;) {
    if (!await available()) throw Error("Truncated WebAssembly section");
    const size = Math.min(chunk.length - offset, length - copied);
    if (output) output.set(chunk.subarray(offset, offset + size), copied);
    copied += size;
    offset += size;
    bytes += size;
  }
}

async function byte(): Promise<number> {
  if (!await available()) throw Error("Truncated WebAssembly length");
  bytes++;
  return chunk[offset++]!;
}

async function length(): Promise<number> {
  let value = 0;
  for (let shift = 0; shift <= 28; shift += 7) {
    const part = await byte();
    value += (part & 127) * 2 ** shift;
    if (value > 0xffffffff) break;
    if (part < 128) return value;
  }
  throw Error("Invalid WebAssembly length");
}

const header = new Uint8Array(8);
await transfer(header.length, header);
if (Buffer.from(header).toString("hex") !== "0061736d01000000") throw Error("Expected a version-one core WebAssembly header");
const sections: {id: number; bytes: number; name?: string}[] = [];
while (await available()) {
  const id = await byte(), size = await length(), end = bytes + size;
  const row: typeof sections[number] = {id, bytes: size};
  if (id === 0) {
    const size = await length();
    if (size > end - bytes) throw Error("Invalid WebAssembly custom-section name");
    const name = new Uint8Array(Math.min(size, 4096));
    await transfer(name.length, name);
    row.name = new TextDecoder("utf-8", {fatal: size === name.length}).decode(name) + (size > name.length ? "…" : "");
  }
  await transfer(end - bytes);
  sections.push(row);
}
console.log(JSON.stringify({bytes, sections}));

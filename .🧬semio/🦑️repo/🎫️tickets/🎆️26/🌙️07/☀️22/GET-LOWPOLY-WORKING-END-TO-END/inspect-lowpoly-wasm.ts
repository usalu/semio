/** 🧰️ Measures WebAssembly sections without instantiating or retaining the expanded guest. */
import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { Readable } from "node:stream";
import { createGunzip } from "node:zlib";

const root = resolve(process.argv[2]!);
const toFile = (name: string) => {
  const file = resolve(root, name);
  assert(file.startsWith(root + sep), name);
  return file;
};
const parse = async (name: string) => JSON.parse(await readFile(toFile(name), "utf8"));
const core = ({ path }: { path: string }) => path.endsWith("semio_hub_lowpoly_component.core.wasm");
const packed = (await parse("🧾️packed.json")).files.find(core);
const entry = packed ?? (await parse(".semio-site.json")).files.find(core);
assert(entry, "no Lowpoly core");
const parts = async function* () {
  for (const part of packed.parts) yield* createReadStream(toFile(part.path));
};
if (packed) assert.equal(packed.encoding, "gzip");
const stream = (packed ? Readable.from(parts()).pipe(createGunzip()) : createReadStream(toFile(entry.path)))[Symbol.asyncIterator]();
let slab = Buffer.alloc(0);
let offset = 0;
async function available() {
  if (offset >= slab.length) {
    const next = await stream.next();
    if (next.done) return false;
    slab = next.value;
    offset = 0;
  }
  return true;
}
async function byte(): Promise<number> {
  assert(await available(), "unexpected component end");
  return slab[offset++]!;
}
async function number(): Promise<[number, number]> {
  let value = 0;
  for (let count = 0; count < 5; count++) {
    const next = await byte();
    value += (next & 127) * 2 ** (count * 7);
    if ((next & 128) === 0) return [value, count + 1];
  }
  throw Error("component length exceeds u32");
}
async function skip(bytes: number) {
  while (bytes > 0) {
    assert(await available(), "truncated section");
    const step = Math.min(bytes, slab.length - offset);
    offset += step;
    bytes -= step;
  }
}
const header = [];
for (let index = 0; index < 8; index++) header.push(await byte());
assert.deepEqual(header, [0, 97, 115, 109, 1, 0, 0, 0]);
const labels = ["custom", "type", "import", "function", "table", "memory", "global", "export", "start", "element", "code", "data", "data count", "tag"];
const sections: { name: string; bytes: number }[] = [];
let decoded = 8;
while (await available()) {
  const section = await byte();
  const [length, bytes] = await number();
  decoded += 1 + bytes + length;
  if (section !== 0) {
    sections.push({ name: labels[section] ?? String(section), bytes: length });
    await skip(length);
    continue;
  }
  const [nameLength, nameBytes] = await number();
  assert(nameLength <= 1024 && nameLength + nameBytes <= length, "invalid custom section name");
  const name = [];
  for (let index = 0; index < nameLength; index++) name.push(await byte());
  sections.push({ name: Buffer.from(name).toString("utf8"), bytes: length });
  await skip(length - nameLength - nameBytes);
}
assert.equal(decoded, entry.bytes);
console.log(JSON.stringify({ decoded, encoded: packed?.encodedBytes ?? entry.bytes, sections: sections.sort((left, right) => right.bytes - left.bytes) }, null, 2));

/** 🧰️ Lists WebAssembly sections in the staged split Forms core without buffering the module. */
import { createReadStream } from "node:fs";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip, createGzip } from "node:zlib";

const root = process.argv[2];
if (!root) throw Error("Provide the staged Forms checkout");
const {files} = JSON.parse(await readFile(join(root, "semio-site.json"), "utf8"));
const core = files.find((row: {path: string}) => row.path.endsWith("/semio_hub_forms_component.core.wasm.gz.bin"));
if (!core?.parts?.length) throw Error("Split Forms core required");
async function* parts() {
 for (const part of core.parts) yield* createReadStream(join(root, decodeURIComponent(part.path)));
}
const chunks = Readable.from(parts()).pipe(createGunzip())[Symbol.asyncIterator]();
let segment = Buffer.alloc(0), cursor = 0, total = 0;
async function ready() {
 while (cursor === segment.length) {
  const {done, value} = await chunks.next();
  if (done) return false;
  segment = value;
  cursor = 0;
 }
 return true;
}
async function byte() {
 if (!await ready()) throw Error("Unexpected end of core module");
 total++;
 return segment[cursor++]!;
}
async function integer() {
 let value = 0;
 for (let shift = 0; shift < 35; shift += 7) {
  const current = await byte();
  value += (current & 127) * 2 ** shift;
  if (current < 128) return value;
 }
 throw Error("Invalid WebAssembly section length");
}
async function skip(bytes: number) {
 while (bytes > 0) {
  if (!await ready()) throw Error("Truncated core module");
  const count = Math.min(bytes, segment.length - cursor);
  total += count;
  cursor += count;
  bytes -= count;
 }
}
const magic = [];
for (let index = 0; index < 8; index++) magic.push(await byte());
if (Buffer.from(magic).toString("hex") !== "0061736d01000000") throw Error("Invalid WebAssembly header");
const sections = [];
while (await ready()) {
 const type = await byte(), bytes = await integer(), start = total;
 let name: string | undefined;
 if (type === 0) {
  const length = await integer();
  if (length > 256 || length > bytes - total + start) throw Error("Invalid custom section name");
  const characters = [];
  for (let index = 0; index < length; index++) characters.push(await byte());
  name = Buffer.from(characters).toString("utf8");
 }
 await skip(bytes - total + start);
 sections.push({type, name, bytes});
}
console.log(JSON.stringify({compressed: core.bytes, decompressed: total, sections}));

if (process.argv[3] === "--gzip-9") {
 const initial = createHash("sha256"), restored = createHash("sha256");
 let encoded = 0;
 await pipeline(
  Readable.from(parts()),
  createGunzip(),
  new Transform({transform(chunk, _encoding, done) { initial.update(chunk); done(null, chunk); }}),
  createGzip({level: 9}),
  new Transform({transform(chunk, _encoding, done) { encoded += chunk.length; done(null, chunk); }}),
  createGunzip(),
  new Writable({write(chunk, _encoding, done) { restored.update(chunk); done(); }}),
 );
 const digest = initial.digest("hex");
 if (digest !== restored.digest("hex")) throw Error("Gzip round trip changed the module");
 console.log(JSON.stringify({level: 9, encoded, saved: core.bytes - encoded, digest}));
}

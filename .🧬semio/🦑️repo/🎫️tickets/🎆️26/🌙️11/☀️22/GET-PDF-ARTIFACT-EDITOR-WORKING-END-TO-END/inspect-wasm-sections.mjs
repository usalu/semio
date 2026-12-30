import { createReadStream } from "node:fs";
import { createGunzip } from "node:zlib";

const path = process.argv[2];
if (!path) throw Error("expected gzipped core wasm path");
let offset = 0, state = "header", header = [], id = 0, remaining = 0, value = 0, shift = 0, nameLength = 0, name = [], start = 0;
const sections = [];
function varint(byte) { value += (byte & 127) * 2 ** shift; shift += 7; if (shift > 35) throw Error("invalid section length"); return !(byte & 128); }
function reset() { value = 0; shift = 0; }
for await (const chunk of createReadStream(path).pipe(createGunzip())) {
  for (let i = 0; i < chunk.length;) {
    if (state === "skip") { const n = Math.min(remaining, chunk.length - i); i += n; offset += n; remaining -= n; if (!remaining) state = "id"; continue; }
    const byte = chunk[i++]; offset++;
    if (state === "header") { header.push(byte); if (header.length === 8) { if (Buffer.from(header).toString("hex") !== "0061736d01000000") throw Error("not core wasm v1"); state = "id"; } }
    else if (state === "id") { start = offset - 1; id = byte; state = "size"; reset(); }
    else if (state === "size" && varint(byte)) { remaining = value; reset(); if (id === 0 && remaining) state = "name-size"; else { sections.push({ id, start, bytes: remaining }); state = remaining ? "skip" : "id"; } }
    else if (state === "name-size") { remaining--; if (varint(byte)) { nameLength = value; reset(); if (nameLength > remaining || nameLength > 4096) throw Error("invalid custom section name"); name = []; state = nameLength ? "name" : "record-name"; if (!nameLength) { sections.push({ id, start, bytes: remaining, name: "" }); state = remaining ? "skip" : "id"; } } }
    else if (state === "name") { name.push(byte); remaining--; if (name.length === nameLength) { sections.push({ id, start, bytes: remaining, name: Buffer.from(name).toString("utf8") }); state = remaining ? "skip" : "id"; } }
  }
}
if (state !== "id") throw Error("truncated section");
console.log(JSON.stringify({ bytes: offset, sections }, null, 2));

/** 📦️ Measures emitted WebAssembly sections without loading the complete guest into memory. */
import assert from "node:assert/strict";
import { open } from "node:fs/promises";

const path = process.argv[2];
const file = await open(path, "r");
const { size } = await file.stat();
const names = ["custom", "type", "import", "function", "table", "memory", "global", "export", "start", "element", "code", "data", "data-count", "tag"];
const fetch = async (position, count) => {
  const buffer = Buffer.alloc(count);
  const { bytesRead } = await file.read(buffer, 0, count, position);
  return buffer.subarray(0, bytesRead);
};
const leb = (buffer, from) => {
  let value = 0;
  for (let offset = from; offset < Math.min(buffer.length, from + 5); offset++) {
    const byte = buffer[offset];
    value += (byte & 127) * 2 ** (7 * (offset - from));
    if (byte < 128) return [value, offset + 1];
  }
  throw Error("Invalid WebAssembly section length");
};
try {
  assert.equal((await fetch(0, 8)).toString("hex"), "0061736d01000000");
  const sections = [];
  let at = 8;
  while (at < size) {
    const header = await fetch(at, 16);
    const id = header[0];
    const [bytes, offset] = leb(header, 1);
    const next = at + offset + bytes;
    assert.ok(next <= size, "WebAssembly section ends outside the core");
    const section = { name: names[id] ?? String(id), bytes };
    if (id === 0 && bytes > 0) {
      const [length, start] = leb(header, offset);
      assert.ok(length <= bytes - start + offset && length <= 4096);
      section.custom = (await fetch(at + start, length)).toString("utf8");
    }
    if (id === 3 || id === 10 || id === 11) section.entries = leb(header, offset)[0];
    sections.push(section);
    at = next;
  }
  assert.equal(at, size);
  console.log(JSON.stringify({ bytes: size, sections }, null, 2));
} finally {
  await file.close();
}

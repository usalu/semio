import assert from "node:assert/strict";
import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { basename } from "node:path";
import { createGunzip } from "node:zlib";

const header = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);
const debugName = /^(?:name|sourceMappingURL|external_debug_info|\.debug_.+)$/u;
async function inventory(path) {
  const input = createReadStream(path);
  const stream = path.endsWith(".gz.bin") ? input.pipe(createGunzip()) : input;
  const parts = stream[Symbol.asyncIterator]();
  let chunk = Buffer.alloc(0), offset = 0, position = 0;
  async function fill() {
    while (offset === chunk.length) {
      const row = await parts.next();
      if (row.done) return false;
      chunk = row.value;
      offset = 0;
    }
    return true;
  }
  async function read(count, copy) {
    const output = copy ? Buffer.alloc(count) : null;
    let remaining = count;
    while (remaining) {
      assert(await fill(), "Unexpected end of Wasm section");
      const size = Math.min(remaining, chunk.length - offset);
      if (output) chunk.copy(output, count - remaining, offset, offset + size);
      offset += size;
      position += size;
      remaining -= size;
    }
    return output;
  }
  async function leb(limit = Number.MAX_SAFE_INTEGER) {
    let value = 0;
    for (let shift = 0; shift <= 28; shift += 7) {
      assert(position < limit, "Wasm section length extends past the section");
      const byte = (await read(1, true))[0];
      assert(shift !== 28 || byte <= 15, "Wasm length does not fit u32");
      value += (byte & 127) * 2 ** shift;
      if (!(byte & 128)) return value;
    }
    assert.fail("Invalid WebAssembly unsigned integer");
  }
  let debug = 0, sections = 0;
  const metadata = [];
  try {
    assert((await read(8, true)).equals(header), "Expected a core WebAssembly module");
    while (await fill()) {
      const start = position;
      const id = (await read(1, true))[0];
      const size = await leb();
      const end = position + size;
      if (id === 0) {
        const nameLength = await leb(end);
        assert(nameLength <= end - position && nameLength <= 4096, "Unbounded custom section name");
        const name = new TextDecoder("utf-8", { fatal: true }).decode(await read(nameLength, true));
        const extent = end - start;
        if (debugName.test(name)) debug += extent;
        metadata.push({ name, bytes: extent });
      }
      await read(end - position, false);
      sections++;
    }
    return { file: basename(path), storedBytes: (await stat(path)).size, wasmBytes: position, debug, sections, metadata };
  } finally {
    stream.destroy();
    input.destroy();
  }
}
for (const path of process.argv.slice(2)) console.log(JSON.stringify(await inventory(path)));

const fs = require("node:fs/promises");
const path = require("node:path");
const assert = require("node:assert/strict");
const { blake3 } = require("@noble/hashes/blake3.js");

async function main() {
  const shape = JSON.parse(await fs.readFile(path.join(__dirname, "🧪️range-pump.json")));
  const folder = await fs.mkdtemp(path.join(process.argv[2], "range-pump-"));
  const file = Buffer.alloc(shape.fileLength, 19);
  const names = [path.join(folder, "missing"), path.join(folder, "exact")];
  const body = Buffer.alloc(shape.length);
  const touched = [];
  let descriptor;
  try {
    await fs.writeFile(names[1], file);
    for (const [index, name] of names.entries()) {
      touched.push(index);
      try {
        descriptor = await fs.open(name, "r");
        break;
      } catch (error) {
        if (error.code !== "ENOENT") throw error;
      }
    }
    assert.ok(descriptor);
    assert.deepEqual(touched, shape.opened);
    assert.equal((await descriptor.stat()).size, shape.fileLength);
    let offset = 0;
    while (offset < body.length) {
      const requested = Math.min(256, body.length - offset);
      const { bytesRead } = await descriptor.read(body, offset, requested, shape.offset + offset);
      assert.ok(bytesRead > 0);
      offset += bytesRead;
    }
    assert.equal(body.length, shape.receivedLength);
    const expected = file.subarray(shape.offset, shape.offset + shape.receivedLength);
    assert.deepEqual(blake3(body), blake3(expected));
    console.log("native caller fixture: " + touched.length + " scoped lookup attempts, " + body.length + " exact range bytes");
  } finally {
    if (descriptor) await descriptor.close();
    await fs.rm(folder, { recursive: true, force: true });
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });

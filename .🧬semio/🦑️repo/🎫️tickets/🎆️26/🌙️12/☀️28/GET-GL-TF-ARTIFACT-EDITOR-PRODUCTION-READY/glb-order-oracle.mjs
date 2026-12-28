import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import validator from "gltf-validator";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const nativeDir = process.argv[3];
const nativeCases = [];
if (nativeDir) await mkdir(nativeDir, { recursive: true });
for (const { chunks, accepted, error } of fixture.orders) {
  const withBin = chunks.includes("BIN");
  const document = withBin ? fixture.document : { asset: { version: "2.0" } };
  const encoded = chunks.map((name) => {
    const source = name === "JSON" ? Buffer.from(JSON.stringify(document))
      : name === "BIN" ? Buffer.from(fixture.bin) : Buffer.alloc(0);
    const length = Math.ceil(source.length / 4) * 4;
    const bytes = Buffer.alloc(8 + length, name === "JSON" ? 0x20 : 0);
    bytes.writeUInt32LE(length, 0);
    bytes.write(name === "BIN" ? "BIN\0" : name, 4, "ascii");
    source.copy(bytes, 8);
    return bytes;
  });
  const header = Buffer.alloc(12);
  header.write("glTF", 0, "ascii");
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(12 + encoded.reduce((sum, bytes) => sum + bytes.length, 0), 8);
  const bytes = Buffer.concat([header, ...encoded]);
  const { issues } = await validator.validateBytes(new Uint8Array(bytes), { uri: "chunk-order.glb" });
  assert.equal(issues.numErrors === 0, accepted, JSON.stringify({ chunks, issues }));
  const expectedOffsets = encoded.map((_, ordinal) =>
    12 + encoded.slice(0, ordinal).reduce((sum, chunk) => sum + chunk.length, 0));
  if (nativeDir) {
    const file = nativeDir + "/layout-" + nativeCases.length + ".glb";
    const json = expectedOffsets[0] + 8;
    const bin = chunks[1] === "BIN" ? expectedOffsets[1] + 8 : null;
    const binRange = bin === null ? "-" : bin + ":" + (bin + encoded[1].length - 8);
    const expected = accepted ? json + ":" + (json + encoded[0].length - 8) + "," + binRange : error;
    await writeFile(file, bytes);
    nativeCases.push({ file, expected });
  }
  if (!accepted) continue;
  for (const width of fixture.headerPageItems) {
    const pages = Array.from({ length: Math.ceil(bytes.length / width) }, (_, index) =>
      bytes.subarray(index * width, (index + 1) * width));
    let bytesRead = 0;
    const read = (offset, length) => {
      bytesRead += length;
      return Buffer.from(Array.from({ length }, (_, step) => {
        const index = offset + step;
        return pages[Math.floor(index / width)][index % width];
      }));
    };
    assert.equal(read(0, 12).readUInt32LE(8), bytes.length);
    let offset = 12;
    const offsets = [];
    while (offset < bytes.length) {
      offsets.push(offset);
      offset += 8 + read(offset, 8).readUInt32LE();
    }
    assert.deepEqual(offsets, expectedOffsets);
    assert.equal(offset, bytes.length);
    assert.equal(bytesRead, 12 + 8 * chunks.length);
    assert.ok(bytesRead < bytes.length);
  }
}
if (nativeDir) {
  const exportCases = [];
  for (const { asset, bin } of fixture.canonicalExports) {
    const document = { asset };
    if (bin) document.buffers = [{ byteLength: bin.length }];
    const json = Buffer.from(JSON.stringify(document));
    const paddedJson = (json.length + 3) & ~3;
    const paddedBin = bin ? (bin.length + 3) & ~3 : 0;
    const bytes = Buffer.alloc(20 + paddedJson + (bin ? paddedBin + 8 : 0));
    bytes.write("glTF", 0);
    bytes.writeUInt32LE(2, 4);
    bytes.writeUInt32LE(bytes.length, 8);
    bytes.writeUInt32LE(paddedJson, 12);
    bytes.write("JSON", 16);
    bytes.fill(0x20, 20, 20 + paddedJson);
    json.copy(bytes, 20);
    if (bin) {
      bytes.writeUInt32LE(paddedBin, 20 + paddedJson);
      bytes.write("BIN\0", 24 + paddedJson);
      Buffer.from(bin).copy(bytes, 28 + paddedJson);
    }
    const { issues } = await validator.validateBytes(new Uint8Array(bytes), { uri: "export.glb" });
    assert.equal(issues.numErrors, 0, JSON.stringify(issues));
    const prefix = nativeDir + "/export-" + exportCases.length;
    await writeFile(prefix + ".json", json);
    await writeFile(prefix + ".glb", bytes);
    if (bin) await writeFile(prefix + ".bin", Buffer.from(bin));
    exportCases.push({ prefix, hasBin: !!bin });
  }
  await writeFile(nativeDir + "/cases.json", JSON.stringify(nativeCases));
  await writeFile(nativeDir + "/export-cases.json", JSON.stringify(exportCases));
}
console.log(fixture.orders.length + " GLB layouts matched Khronos Validator");

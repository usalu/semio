export function fixtureGlb(document, bin) {
  const json = Buffer.from(JSON.stringify(document));
  const size = Math.ceil(json.length / 4) * 4;
  const chunk = Buffer.alloc(8 + size, 0x20);
  chunk.writeUInt32LE(size, 0);
  chunk.write("JSON", 4);
  json.copy(chunk, 8);
  const binary = bin === null ? Buffer.alloc(0) : Buffer.alloc(8 + bin.length);
  if (bin !== null) {
    binary.writeUInt32LE(bin.length, 0);
    binary.write("BIN\0", 4, "ascii");
    Buffer.from(bin).copy(binary, 8);
  }
  const header = Buffer.alloc(12);
  header.write("glTF");
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(header.length + chunk.length + binary.length, 8);
  return Buffer.concat([header, chunk, binary]);
}

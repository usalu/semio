import recipe from "./paged-fixture.json" with { type: "json" };

const PNG_SIGNATURE = Buffer.from("89504e470d0a1a0a", "hex");

function crc32(bytes) {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) {
      crc = (crc >>> 1) ^ ((crc & 1) ? 0xedb88320 : 0);
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function pngChunk(name, data) {
  const header = Buffer.alloc(8);
  header.writeUInt32BE(data.length);
  header.write(name, 4, "ascii");

  const checksum = Buffer.alloc(4);
  checksum.writeUInt32BE(crc32(Buffer.concat([header.subarray(4), data])));
  return Buffer.concat([header, data, checksum]);
}

function storedZlib(data) {
  if (data.length > 65_535) throw Error("fixture exceeds one stored block");
  const header = Buffer.alloc(7);
  header.set([0x78, 0x01, 0x01]);
  header.writeUInt16LE(data.length, 3);
  header.writeUInt16LE(data.length ^ 0xffff, 5);

  let low = 1, high = 0;
  for (const byte of data) {
    low = (low + byte) % 65_521;
    high = (high + low) % 65_521;
  }
  const checksum = Buffer.alloc(4);
  checksum.writeUInt32BE(((high << 16) | low) >>> 0);
  return Buffer.concat([header, data, checksum]);
}

/** 🖼️ Builds a deterministic checkerboard that crosses multiple signed original pages. */
export function signedPagedImageFixtureV1() {
  const { width, height, blockSize, colors, blake3 } = recipe;
  const stride = 1 + width * 4;
  const scanlines = Buffer.alloc(height * stride);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const color = colors[(Math.floor(x / blockSize) + Math.floor(y / blockSize)) % 2];
      scanlines.set(color, y * stride + 1 + x * 4);
    }
  }

  const imageHeader = Buffer.alloc(13);
  imageHeader.writeUInt32BE(width);
  imageHeader.writeUInt32BE(height, 4);
  imageHeader[8] = 8;
  imageHeader[9] = 6;
  const png = Buffer.concat([
    PNG_SIGNATURE,
    pngChunk("IHDR", imageHeader),
    pngChunk("IDAT", storedZlib(scanlines)),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);

  return Object.freeze({
    name: "original-paged.png",
    mime: "image/png",
    width,
    height,
    address: "blake3:" + blake3,
    base64: png.toString("base64"),
  });
}

/** 🧫️ Writes the fixture of `🏷️asset-metadata`: files made by sharp (libvips) with hand-added text chunks and comments.
 * Usage: bun asset-metadata-fixtures.ts <crate folder>. The read expectations are authored here; the written bytes come from
 * the TypeScript twin and are checked against sharp by its test and against the Rust writer by the crate test. */
import { crc32 } from "node:zlib";
import sharp from "sharp";

const folder = process.argv[2]!;
const { writeAssetMetadata, parseAssetMetadata } = await import(`${folder}/🟦️.ts`);
const u32 = (value: number) => { const out = Buffer.alloc(4); out.writeUInt32BE(value >>> 0); return out; };
const chunk = (kind: string, data: Buffer) => Buffer.concat([u32(data.length), Buffer.from(kind), data, u32(crc32(Buffer.concat([Buffer.from(kind), data])))]);
const text = (key: string, value: string) => chunk("tEXt", Buffer.from(`${key}\0${value}`, "latin1"));
const pixels = { raw: { width: 2, height: 1, channels: 3 as const } };
const rgb = Buffer.from([10, 20, 30, 200, 210, 220]);

const png16 = await sharp(rgb, pixels).toColourspace("rgb16").withMetadata({ density: 300, icc: "p3" }).png().toBuffer();
const png = Buffer.concat([png16.subarray(0, 33), text("Title", "Sunset"), text("XML:com.adobe.xmp", "<gps/>"), text("Raw profile type exif", "gps"), png16.subarray(33)]);
const jpeg0 = await sharp(rgb, pixels).withExif({ IFD0: { Make: "SecretCam", Model: "X1" }, IFD3: { GPSLatitudeRef: "N", GPSLatitude: "47/1 22/1 0/1" } }).withMetadata({ density: 240 }).jpeg().toBuffer();
const comment = Buffer.from("Title: Sunset");
const jpeg = Buffer.concat([jpeg0.subarray(0, 2), Buffer.from([255, 254, 0, comment.length + 2]), comment, jpeg0.subarray(2)]);
const tiff = await sharp(rgb, pixels).tiff({ xres: 150 / 25.4, yres: 150 / 25.4, resolutionUnit: "inch", compression: "none" }).toBuffer();
const profile = (await sharp(png).metadata()).icc!;
const name = (() => {
  for (let index = 0; index < profile.readUInt32BE(128); index++) {
    const at = 132 + index * 12;
    if (profile.toString("latin1", at, at + 4) !== "desc") continue;
    const element = profile.subarray(profile.readUInt32BE(at + 4));
    if (element.toString("latin1", 0, 4) === "desc") return element.toString("latin1", 12, 12 + element.readUInt32BE(8) - 1);
    const from = element.readUInt32BE(24);
    return Buffer.from(element.subarray(from, from + element.readUInt32BE(20))).swap16().toString("utf16le").replace(/\0+$/, "");
  }
  throw Error("profile without description");
})();

const bmp = Buffer.alloc(58);
bmp.write("BM");
bmp.writeUInt32LE(58, 2);
bmp.writeUInt32LE(54, 10);
bmp.writeUInt32LE(40, 14);
bmp.writeInt32LE(1, 18);
bmp.writeInt32LE(1, 22);
bmp.writeUInt16LE(1, 26);
bmp.writeUInt16LE(32, 28);
const plainPng = await sharp(rgb, pixels).png().toBuffer();
const plainJpeg = await sharp(rgb, pixels).jpeg().toBuffer();
const written = `{"resolution":{"x":300,"y":150,"unit":"inch"},"text":[["Title","Sunset"],["Comment","café – 1"]]}`;
const write = [["png", plainPng], ["jpeg", plainJpeg], ["bmp", bmp]].map(([format, input]) => ({
  format: format as string,
  line: written,
  input: (input as Buffer).toString("base64"),
  output: Buffer.from(writeAssetMetadata(parseAssetMetadata(written)!, new Uint8Array(input as Buffer))).toString("base64"),
}));

const long = "k".repeat(80);
const fixture = {
  read: [
    { name: "png 16-bit with profile and resolution", base64: png.toString("base64"), line: JSON.stringify({ resolution: { x: 11811, y: 11811, unit: "metre" }, sourceProfile: name, bitDepth: 16 }) },
    { name: "jpeg with comment, density and location data", base64: jpeg.toString("base64"), line: JSON.stringify({ resolution: { x: 240, y: 240, unit: "inch" }, sourceProfile: "sRGB", bitDepth: 8, text: [["Title", "Sunset"]] }) },
    { name: "tiff with resolution", base64: tiff.toString("base64"), line: JSON.stringify({ resolution: { x: 150, y: 150, unit: "inch" }, bitDepth: 8 }) },
    { name: "not an image", base64: Buffer.from("hello").toString("base64"), line: null },
  ],
  fileName: { given: "/home/someone/Pictures\\holiday.png", kept: "holiday.png" },
  text: {
    given: [["Title", "first"], ["Title", "café"], ["GPSPosition", "47N"], ["Location", "home"], ["SerialNumber", "1"], ["XML:com.adobe.xmp", "<x/>"], ["Raw profile type iptc", "x"], [long, "dropped"], ["", "dropped"], ["Description", ""]],
    line: JSON.stringify({ text: [["Title", "first"], ["Title", "café"], ["Description", ""]] }),
  },
  refused: ['{"gps":"47N"}', '{"bitDepth":0}', '{"resolution":{"x":0,"y":1,"unit":"inch"}}', '{"resolution":{"x":1,"y":1,"unit":"foot"}}', '{"text":[["GPSLatitude","47"]]}', '{"fileName":""}', "[]", "{"],
  write,
};
await Bun.write(`${folder}/🧪️tests/🧫️fixtures/🔣️.json`, JSON.stringify(fixture, null, 2) + "\n");
console.log(name, fixture.read.map((row) => row.base64.length), write.map((row) => row.output.length));

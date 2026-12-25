// 🛰️ Writes the capture-metadata fixture: EXIF GPS and time through sharp (libvips + libexif, the third-party writer),
// drone XMP checked with fast-xml-parser, QuickTime boxes assembled after the file format specification.
// Usage (repo root): node <this file> [output.json]
import sharp from "sharp";
import { XMLParser } from "fast-xml-parser";
import { writeFileSync } from "node:fs";
import assert from "node:assert";

const out = process.argv[2] ?? "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🖼️images/🧪️tests/🧫️fixtures/📷️photos/🔣️capture-metadata.json";
const pixels = () => sharp({ create: { width: 8, height: 8, channels: 3, background: "#808080" } });
const jpeg = (exif) => pixels().withExif(exif).jpeg().toBuffer();
// libvips cannot write EXIF BYTE values and stores the altitude reference as 0: set the one byte to "below sea level".
const belowSeaLevel = (bytes) => {
  const entry = Buffer.from([5, 0, 1, 0, 1, 0, 0, 0, 0]);
  const at = bytes.indexOf(entry);
  assert(at > 0, "little-endian GPSAltitudeRef entry");
  bytes[at + 8] = 1;
  return bytes;
};

const xmp = `<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:drone-dji="http://www.dji.com/drone-dji/1.0/" drone-dji:GimbalYawDegree="-45.5" drone-dji:GimbalPitchDegree="-89.9" drone-dji:GimbalRollDegree="+0.00" drone-dji:AbsoluteAltitude="+512.25"/></rdf:RDF></x:xmpmeta>`;
const parsed = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: "" }).parse(xmp)["x:xmpmeta"]["rdf:RDF"]["rdf:Description"];
const app1 = (bytes, payload) => {
  const head = Buffer.alloc(4);
  head.writeUInt16BE(0xffe1, 0);
  head.writeUInt16BE(payload.length + 2, 2);
  return Buffer.concat([bytes.subarray(0, 2), head, payload, bytes.subarray(2)]);
};
const gps = { GPSLatitudeRef: "N", GPSLatitude: "47/1 22/1 3600/100", GPSLongitudeRef: "W", GPSLongitude: "8/1 32/1 1800/100", GPSAltitudeRef: "1", GPSAltitude: "1250/100", GPSHPositioningError: "5/1" };
const photo = belowSeaLevel(await jpeg({ IFD2: { DateTimeOriginal: "2024:05:17 13:45:30", SubSecTimeOriginal: "250", OffsetTimeOriginal: "+02:00" }, IFD3: gps }));
const drone = app1(belowSeaLevel(await jpeg({ IFD3: { ...gps, GPSLongitudeRef: "E" } })), Buffer.concat([Buffer.from("http://ns.adobe.com/xap/1.0/\0"), Buffer.from(xmp)]));

const box = (kind, ...parts) => {
  const body = Buffer.concat(parts);
  const head = Buffer.alloc(8);
  head.writeUInt32BE(body.length + 8, 0);
  head.write(kind, 4, "latin1");
  return Buffer.concat([head, body]);
};
const u32 = (value) => { const bytes = Buffer.alloc(4); bytes.writeUInt32BE(value >>> 0); return bytes; };
const created = Date.UTC(2024, 4, 17, 11, 45, 30);
const mvhd = box("mvhd", u32(0), u32(created / 1000 + 2082844800), Buffer.alloc(88));
const keys = ["com.apple.quicktime.location.ISO6709", "com.apple.quicktime.camera.focal_length.35mm_equivalent", "com.apple.quicktime.location.accuracy.horizontal"];
const values = [[1, Buffer.from("+47.3767+008.5417+408.000/")], [23, (() => { const bytes = Buffer.alloc(4); bytes.writeFloatBE(26); return bytes; })()], [1, Buffer.from("4.5")]];
const meta = box("meta", box("hdlr", Buffer.alloc(24)), box("keys", u32(0), u32(keys.length), ...keys.map((name) => box("mdta", Buffer.from(name)))), box("ilst", ...values.map(([type, value], index) => box(u32(index + 1).toString("latin1"), box("data", u32(type), u32(0), value)))));
const movie = Buffer.concat([box("ftyp", Buffer.from("qt  \0\0\0\0qt  ")), box("mdat", Buffer.alloc(16)), box("moov", mvhd, meta)]);
const android = Buffer.concat([box("ftyp", Buffer.from("isom\0\0\0\0isom")), box("moov", mvhd, box("udta", box("\xa9xyz", Buffer.from([0, 18, 0x15, 0xc7]), Buffer.from("-33.8568+151.2153/"))))]);

const dms = (text) => text.split(" ").map((part) => part.split("/").map(Number)).reduce((total, [n, d], index) => total + n / d / 60 ** index, 0);
const fixture = {
  photos: [
    { name: "gps-and-time", bytes: photo.toString("hex"), expected: { latitudeDeg: dms(gps.GPSLatitude), longitudeDeg: -dms(gps.GPSLongitude), altitudeM: -12.5, horizontalSigmaM: 5, capturedAtMs: Date.parse("2024-05-17T13:45:30.250+02:00") } },
    { name: "drone-gimbal", bytes: drone.toString("hex"), expected: { latitudeDeg: dms(gps.GPSLatitude), longitudeDeg: dms(gps.GPSLongitude), altitudeM: Number(parsed["drone-dji:AbsoluteAltitude"]), horizontalSigmaM: 5, yawDeg: Number(parsed["drone-dji:GimbalYawDegree"]), pitchDeg: Number(parsed["drone-dji:GimbalPitchDegree"]), rollDeg: Number(parsed["drone-dji:GimbalRollDegree"]) } },
    { name: "none", bytes: (await pixels().jpeg().toBuffer()).toString("hex"), expected: {} },
  ],
  videos: [
    { name: "quicktime-keys", bytes: movie.toString("hex"), expected: { latitudeDeg: 47.3767, longitudeDeg: 8.5417, altitudeM: 408, horizontalSigmaM: 4.5, focalLength35mm: 26, capturedAtMs: created } },
    { name: "android-xyz", bytes: android.toString("hex"), expected: { latitudeDeg: -33.8568, longitudeDeg: 151.2153, capturedAtMs: created } },
  ],
  unsupported: [["WebP", "52494646000000005745425056503820"], ["HEIC", "000000186674797068656963000000006d696631"], ["TIFF", "49492a0008000000"], [null, photo.subarray(0, 16).toString("hex")]],
};
assert(fixture.photos.length === 3);
writeFileSync(out, `${JSON.stringify(fixture, null, 1)}\n`);
console.log("wrote", out);

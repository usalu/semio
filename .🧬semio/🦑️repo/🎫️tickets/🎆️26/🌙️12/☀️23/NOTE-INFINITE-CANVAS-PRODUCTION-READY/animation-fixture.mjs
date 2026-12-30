import { PNG } from "pngjs";
import Crc from "pngjs/lib/crc.js";
import sharp from "sharp";
import { writeFileSync } from "node:fs";

const png = PNG.sync.write({ width: 1, height: 1, data: Buffer.from([255, 0, 0, 255]) });
const chunks = [];
for (let at = 8; at < png.length;) {
  const size = png.readUInt32BE(at), end = at + size + 12;
  chunks.push({ type: png.toString("ascii", at + 4, at + 8), bytes: png.subarray(at, end), data: png.subarray(at + 8, end - 4) });
  at = end;
}
const chunk = (type, data) => {
  const name = Buffer.from(type), out = Buffer.alloc(data.length + 12);
  out.writeUInt32BE(data.length); name.copy(out, 4); data.copy(out, 8);
  out.writeUInt32BE(Crc.crc32(Buffer.concat([name, data])) >>> 0, out.length - 4);
  return out;
};
const animation = Buffer.alloc(8); animation.writeUInt32BE(2);
const frame = sequence => { const data = Buffer.alloc(26); data.writeUInt32BE(sequence); data.writeUInt32BE(1, 4); data.writeUInt32BE(1, 8); data.writeUInt16BE(1, 20); data.writeUInt16BE(10, 22); return chunk("fcTL", data); };
const idat = chunks.find(item => item.type === "IDAT");
const sequence = Buffer.alloc(4); sequence.writeUInt32BE(2);
const apng = Buffer.concat([png.subarray(0, 8), chunks.find(item => item.type === "IHDR").bytes, chunk("acTL", animation), frame(0), idat.bytes, frame(1), chunk("fdAT", Buffer.concat([sequence, idat.data])), chunks.find(item => item.type === "IEND").bytes]);
const pixels = Buffer.from([255,0,0,255,0,0,255,255]);
const webp = await sharp(pixels, { raw: { width: 1, height: 2, channels: 4, pageHeight: 1 } }).webp({ loop: 0, delay: [100,100] }).toBuffer();
const staticWebp = await sharp(png).webp().toBuffer();
const animationMeta = await sharp(webp, { animated: true }).metadata();
if (animationMeta.pages !== 2 || PNG.sync.read(apng).width !== 1 || PNG.sync.read(png).width !== 1) throw Error("independent image check failed");
const cases = [["animated-png", "image/png", apng, true], ["still-png", "image/png", png, false], ["animated-webp", "image/webp", webp, true], ["still-webp", "image/webp", staticWebp, false]].map(([name, mime, bytes, animated]) => ({ name, mime, bytes: [...bytes], animated }));
writeFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🗜️ink-change-budget/animation.json", JSON.stringify({ cases }, null, 2) + "\n");
console.log(JSON.stringify({ cases: cases.map(({name,bytes}) => [name,bytes.length]), webpPages: animationMeta.pages, apngWidth: PNG.sync.read(apng).width }));

/** [DEBUG] Where two dumped rasters differ: blocks of 20 px, signed mean difference in grey values; writes an amplified difference image. */
import sharp from "sharp";
const d = process.env.DUMP!;
const [a, b] = await Promise.all(["a-screen", "a-dots"].map((n) => sharp(`${d}/${n}.png`).greyscale().raw().toBuffer({ resolveWithObject: true })));
const { width, height } = a.info;
const out = new Uint8Array(width * height);
let worst: [number, number, number] = [0, 0, 0];
const rows: string[] = [];
for (let y0 = 0; y0 + 20 <= height; y0 += 20) {
  let line = "";
  for (let x0 = 0; x0 + 20 <= width; x0 += 20) {
    let sum = 0;
    for (let y = y0; y < y0 + 20; y++) for (let x = x0; x < x0 + 20; x++) sum += a.data[y * width + x]! - b.data[y * width + x]!;
    const v = Math.abs(sum / 400 / 255);
    if (v > worst[0]) worst = [v, x0 / 20, y0 / 20];
    line += v > 0.008 ? "#" : v > 0.004 ? "+" : ".";
  }
  rows.push(line);
}
for (let i = 0; i < out.length; i++) out[i] = Math.min(255, 128 + (a.data[i]! - b.data[i]!));
await sharp(Buffer.from(out), { raw: { width, height, channels: 1 } }).png().toFile(`${d}/diff.png`);
console.log(width, height, JSON.stringify(worst));
console.log(rows.join("\n"));

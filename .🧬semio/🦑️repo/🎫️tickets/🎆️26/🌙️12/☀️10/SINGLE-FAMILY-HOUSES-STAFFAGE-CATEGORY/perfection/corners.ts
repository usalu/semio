/** 🔍️ Enlarges the outer corners of walls and slabs in the 1:50 drawings of a house, each in a window of 1.5 m: `HOUSE=<slug> bun corners.ts <house.json> <corners.json> <out.png> <columns>`. */
import { readFileSync } from "node:fs";
import sharp from "../../../../../../../../node_modules/sharp";
import { defaultDepictionOptions, depictDrawing } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts";

const [file, corners, out, columnText] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const list = JSON.parse(readFileSync(corners!, "utf8"))[process.env.HOUSE!] as [string, number, number][];
const SIZE = 420, WINDOW_M = 1.5, columns = Number(columnText);
const drawn = new Map<string, string>();
const parts: { input: Buffer; left: number; top: number }[] = [];
for (const [n, [id, x, y]] of list.entries()) {
  if (!drawn.has(id)) {
    const { viewpoint: _viewpoint, scale: _scale, representation: _representation, ...options } = defaultDepictionOptions("realistic", "light-line" as never, "de" as never, 50 as never, "front" as never) as Record<string, any>;
    drawn.set(id, writeSvg(depictDrawing(asset as never, 50, id as never, { ...options, annotations: { ...options.annotations, legend: false } } as never)));
  }
  const svg = drawn.get(id)!, origin = (name: string): number => Number(svg.match(new RegExp(`origin-${name}-mm="([-\\d.]+)"`, "u"))![1]);
  const side = WINDOW_M * 20, left = origin("x") + x * 20 - side / 2, top = origin("y") - y * 20 - side / 2;
  const view = svg.replace(/width="[\d.]+mm" height="[\d.]+mm" viewBox="[^"]+"/u, `width="${side}mm" height="${side}mm" viewBox="${left} ${top} ${side} ${side}"`);
  const label = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${SIZE}" height="24"><rect width="100%" height="100%" fill="#fff"/><text x="4" y="17" font-size="15" font-family="Helvetica">${id} ${n + 1}</text></svg>`);
  const cell = { left: (n % columns) * (SIZE + 8), top: Math.floor(n / columns) * (SIZE + 32) };
  parts.push({ input: await sharp(Buffer.from(view), { density: 360 }).resize(SIZE, SIZE).flatten({ background: "#ffffff" }).png().toBuffer(), left: cell.left, top: cell.top + 24 }, { input: label, ...cell });
}
await sharp({ create: { width: columns * (SIZE + 8), height: Math.ceil(list.length / columns) * (SIZE + 32), channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(out!);
console.log(process.env.HOUSE, list.length, "corners");

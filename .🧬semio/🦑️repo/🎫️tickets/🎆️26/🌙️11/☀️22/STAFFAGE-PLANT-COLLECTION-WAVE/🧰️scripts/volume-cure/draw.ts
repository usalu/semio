/** 🖼️ A plain look at the drawing of one scale: the evaluated shapes of the default pose in the three views side by side (filled shapes in their order with their tone, outlines and strokes dark). Usage: bun draw.ts <slug>|--file <json> <scale> <png>
 * @see ./pair.ts */
import { readFileSync, writeFileSync } from "node:fs";
import { deflateSync } from "node:zlib";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { Mask, VIEWPOINTS } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args.shift()}/🔣️.json`;
const [d, out] = [Number(args[0]), args[1]!];
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
type Item = { shape: { role: string; filled?: boolean; tone?: number; z?: number }; rings: { x: number; y: number }[][]; closed: boolean };
const panels = VIEWPOINTS.map((view) => {
  const items = [...(state.shapes[view] as readonly Item[])].sort((a, b) => (a.shape.z ?? 0) - (b.shape.z ?? 0));
  const box = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
  for (const i of items) for (const r of i.rings) for (const p of r) { box.minX = Math.min(box.minX, p.x); box.maxX = Math.max(box.maxX, p.x); box.minY = Math.min(box.minY, p.y); box.maxY = Math.max(box.maxY, p.y); }
  const cell = Math.max(box.maxX - box.minX, box.maxY - box.minY) / 760;
  const frame = { minX: box.minX - 10 * cell, minY: box.minY - 10 * cell, maxX: box.maxX + 10 * cell, maxY: box.maxY + 10 * cell };
  const probe = new Mask(frame, cell);
  const [w, h] = [probe.width, probe.height];
  const grey = new Uint8Array(w * h).fill(255);
  const line = (a: { x: number; y: number }, b: { x: number; y: number }, v: number): void => {
    const n = Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / cell) * 2 + 1;
    for (let k = 0; k <= n; k++) { const [x, y] = [a.x + ((b.x - a.x) * k) / n, a.y + ((b.y - a.y) * k) / n]; const [i, j] = [Math.floor((x - frame.minX) / cell), Math.floor((y - frame.minY) / cell)]; if (i >= 0 && j >= 0 && i < w && j < h) grey[j * w + i] = v; }
  };
  for (const item of items) {
    const filled = item.closed && item.shape.filled !== false;
    if (filled) { const m = new Mask(frame, cell); m.fill(item.rings as never, true); const tone = Math.round(255 * (1 - 0.75 * (item.shape.tone ?? 0.3))); for (let k = 0; k < w * h; k++) if (m.cells[k]) grey[k] = tone; }
    if (item.shape.role === "texture" && d >= 0) { for (const r of item.rings) for (let k = 0; k + 1 < r.length; k++) line(r[k]!, r[k + 1]!, 90); continue; }
    for (const r of item.rings) for (let k = 0; k < r.length - (item.closed ? 0 : 1); k++) line(r[k]!, r[(k + 1) % r.length]!, 30);
  }
  return { w, h, grey };
});
const W = panels.reduce((s, p) => s + p.w + 20, 0), H = Math.max(...panels.map((p) => p.h));
const raw = Buffer.alloc((W + 1) * H, 255);
let x0 = 0;
for (const p of panels) { for (let j = 0; j < p.h; j++) for (let i = 0; i < p.w; i++) raw[(H - 1 - j) * (W + 1) + 1 + x0 + i] = p.grey[j * p.w + i]!; x0 += p.w + 20; }
for (let j = 0; j < H; j++) raw[j * (W + 1)] = 0;
const crc = (b: Buffer): number => { let c = ~0; for (const x of b) { c ^= x; for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1)); } return ~c >>> 0; };
const chunk = (t: string, data: Buffer): Buffer => { const body = Buffer.concat([Buffer.from(t), data]); const o = Buffer.alloc(8 + data.length + 4); o.writeUInt32BE(data.length, 0); body.copy(o, 4); o.writeUInt32BE(crc(body), 8 + data.length); return o; };
const head = Buffer.alloc(13); head.writeUInt32BE(W, 0); head.writeUInt32BE(H, 4); head[8] = 8; head[9] = 0;
writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]));
console.log(out);

/** ✏️ Quick shaded sketch (env `K` pixels per metre, `BOX` = xmin,xmax,ymin,ymax in metres to crop) of stages of a season file in seconds, for shaping meshes before the real sheets: `bun sketch.ts <asset> <season.json> <scale> <elevation|front|plan> <out.png> <stage>[@progress] …` paints every triangle of the seasoned body back to front in its daylight colour, lit from the upper left. No hidden lines, no outlines: it is no substitute for the season preview.
 *
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts — the transform
 */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { seasonedAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts";
import { readPlant, type Scale } from "../kit/🟦️.ts";
import { shellOf } from "./lib.ts";

const [id, file, scaleText, view, out, ...states] = process.argv.slice(2);
const plant = readPlant(id!);
const season = JSON.parse(readFileSync(file!, "utf8")).season;
const k = Number(process.env.K ?? 420);
const [xmin, xmax, ymin, ymax] = (process.env.BOX ?? "-99,99,-99,99").split(",").map(Number);
const cells: string[] = [];
let offset = 0;
let tall = 0;
for (const state of states) {
  const [stage, progress = "0.5"] = state.split("@");
  const made = seasonedAsset(plant.asset, season, { stage: stage!, progress: Number(progress), snow: 0, drought: 0, frost: 0 });
  const colour = new Map(made.materials.map((m) => [m.id, m.colour ?? "#888888"]));
  const body = (made.volumes[`${Number(scaleText) as Scale}`] as { body: readonly VolumeSolid[] }).body;
  const faces: { depth: number; text: string }[] = [];
  let [lo, hi, top] = [Infinity, -Infinity, 0];
  for (const solid of body) {
    const shell = shellOf(plant, [solid]);
    const rgb = (colour.get(solid.material) ?? "#888888").match(/[0-9a-f]{2}/g)!.map((h) => parseInt(h, 16));
    for (const [a, b, c] of shell.t) {
      const p = [shell.v[a]!, shell.v[b]!, shell.v[c]!];
      if (p.some((q) => q[0] < xmin! || q[0] > xmax! || q[1] < ymin! || q[1] > ymax!)) continue;
      const [u, v] = [[p[1]![0] - p[0]![0], p[1]![1] - p[0]![1], p[1]![2] - p[0]![2]], [p[2]![0] - p[0]![0], p[2]![1] - p[0]![1], p[2]![2] - p[0]![2]]];
      const n = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
      const length = Math.hypot(n[0]!, n[1]!, n[2]!) || 1;
      const light = 0.72 + 0.28 * Math.abs((-0.4 * n[0]! + 0.8 * n[1]! + 0.45 * n[2]!) / length);
      const flat = p.map((q) => (view === "front" ? [-q[2], q[1]] : view === "plan" ? [q[0], q[2] + 1.5] : [q[0], q[1]]) as [number, number]);
      for (const [x, y] of flat) [lo, hi, top] = [Math.min(lo, x), Math.max(hi, x), Math.max(top, y)];
      const depth = (view === "front" ? p[0]![0] + p[1]![0] + p[2]![0] : view === "plan" ? p[0]![1] + p[1]![1] + p[2]![1] : p[0]![2] + p[1]![2] + p[2]![2]) / 3;
      const fill = `rgb(${rgb.map((x) => Math.round(x * light)).join(",")})`;
      faces.push({ depth, text: `<path d="M${flat.map(([x, y]) => `${(x * k).toFixed(1)},${(-y * k).toFixed(1)}`).join("L")}Z" fill="${fill}" stroke="${fill}" stroke-width="0.6"/>` });
    }
  }
  faces.sort((a, b) => a.depth - b.depth);
  cells.push(`<g transform="translate(${(offset - lo * k + 20).toFixed(1)},0)">${faces.map((f) => f.text).join("")}<text x="${(lo * k).toFixed(0)}" y="26" font-family="Helvetica" font-size="20">${state}</text></g>`);
  offset += (hi - lo) * k + 40;
  tall = Math.max(tall, top);
}
const [w, h] = [Math.ceil(offset + 20), Math.ceil(tall * k + 60)];
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 ${-(h - 40)} ${w} ${h}"><rect x="0" y="${-(h - 40)}" width="${w}" height="${h}" fill="#f5f1e3"/>${cells.join("")}</svg>`;
const sharp = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/")("sharp");
await sharp(Buffer.from(svg), { limitInputPixels: false }).png().toFile(out!);
console.log(out, body_count());
function body_count(): string { return `${w}x${h}`; }

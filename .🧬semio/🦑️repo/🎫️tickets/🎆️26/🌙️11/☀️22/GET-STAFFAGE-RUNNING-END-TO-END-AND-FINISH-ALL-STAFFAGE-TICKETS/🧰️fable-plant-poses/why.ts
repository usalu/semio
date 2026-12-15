/** 🔦 Names what a failing row of the guard measure is about: in one view of a pose, the filled shapes that reach farthest beyond the projected body and the solids that reach farthest beyond the filled shapes, on a raster of a quarter feature (strokes are left out, so this is a pointer and no measure).
 * Usage: bun why.ts <asset json> <scale> <pose> <elevation|front|plan> [rows]
 * @see ./bodies.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { distanceField } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

type Json = any;
type Point = { x: number; y: number };
const [file, d, pose, view, rows = "8"] = process.argv.slice(2) as [string, string, string, string, string?];
const asset = JSON.parse(readFileSync(file, "utf8")).asset as Json;
const probe: Json = structuredClone(asset);
const solids = (asset.volumes[d].body as Json[]).filter((s) => s.envelope !== true && s.texture !== true);
(probe.representations[d].geometry[view] as Json[]).push(...solids.map((s) => ({ kind: "body", id: `probe--${s.id}`, bone: s.bone, role: "detail", z: 0, filled: true, tone: 0.5, of: [s.id] })));
const items = (evaluate(probe as never, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(d) } } as never).shapes as Json)[view] as { shape: Json; rings: Point[][] }[];
const filled = items.filter((i) => i.shape.filled === true && i.rings.some((r) => r.length >= 3) && (String(i.shape.id).startsWith("probe--") || ["body", "detail", "glazing"].includes(i.shape.role)) && i.shape.groundProjection !== true);
const cell = featureOf(Number(d)) / 4;
let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
for (const i of filled) for (const r of i.rings) for (const p of r) [x0, y0, x1, y1] = [Math.min(x0, p.x), Math.min(y0, p.y), Math.max(x1, p.x), Math.max(y1, p.y)];
[x0, y0] = [x0 - 4 * cell, y0 - 4 * cell];
const [w, h] = [Math.ceil((x1 - x0) / cell) + 4, Math.ceil((y1 - y0) / cell) + 4];
const [drawn, body] = [new Uint8Array(w * h), new Uint8Array(w * h)];
const cellsOf = (rings: Point[][]): number[] => {
  const out: number[] = [];
  let [b0, b1] = [Infinity, -Infinity];
  for (const r of rings) for (const p of r) [b0, b1] = [Math.min(b0, p.y), Math.max(b1, p.y)];
  for (let j = Math.max(0, Math.floor((b0 - y0) / cell)); j <= Math.min(h - 1, Math.ceil((b1 - y0) / cell)); j++) {
    const y = y0 + (j + 0.5) * cell;
    const xs: number[] = [];
    for (const ring of rings) for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) if (ring[i]!.y > y !== ring[k]!.y > y) xs.push(((ring[k]!.x - ring[i]!.x) * (y - ring[i]!.y)) / (ring[k]!.y - ring[i]!.y) + ring[i]!.x);
    xs.sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k += 2) for (let i = Math.max(0, Math.ceil((xs[k]! - x0) / cell - 0.5)); i <= Math.min(w - 1, Math.floor((xs[k + 1]! - x0) / cell - 0.5)); i++) out.push(j * w + i);
  }
  return out;
};
const cells = filled.map((i) => ({ i, cells: cellsOf(i.rings.filter((r) => r.length >= 3)), probe: String(i.shape.id).startsWith("probe--") }));
for (const c of cells) for (const k of c.cells) (c.probe ? body : drawn)[k] = 1;
const [toBody, toDrawn] = [distanceField(body, w, h), distanceField(drawn, w, h)];
const worst = cells.map((c) => {
  const field = c.probe ? toDrawn : toBody;
  let [far, at] = [0, -1];
  for (const k of c.cells) if (field[k]! > far) [far, at] = [field[k]!, k];
  return { c, far: Math.sqrt(far) * cell, at };
}).filter((x) => x.far > cell).sort((a, b) => b.far - a.far);
const say = (x: (typeof worst)[number]): string => `${x.far.toFixed(3)} m at ${(x0 + ((x.at % w) + 0.5) * cell).toFixed(2)} ${(y0 + (Math.floor(x.at / w) + 0.5) * cell).toFixed(2)}: ${x.c.probe ? `solid ${String(x.c.i.shape.id).slice(7)}` : `${x.c.i.shape.kind} ${x.c.i.shape.id}`} on ${x.c.i.shape.bone}${x.c.probe ? ` (${solids.find((s) => `probe--${s.id}` === x.c.i.shape.id)?.slender === true ? "slender, " : ""}${solids.find((s) => `probe--${s.id}` === x.c.i.shape.id)?.material})` : ` z ${x.c.i.shape.z} of ${JSON.stringify(x.c.i.shape.of?.slice(0, 4) ?? "-")}`}`;
console.log(`${asset.id} 1:${d} ${pose} ${view}, cell ${cell} m, two features ${(8 * cell).toFixed(3)} m`);
console.log("shapes beyond the body:");
for (const x of worst.filter((x) => !x.c.probe).slice(0, Number(rows))) console.log(`  ${say(x)}`);
console.log("solids beyond the shapes:");
for (const x of worst.filter((x) => x.c.probe).slice(0, Number(rows))) console.log(`  ${say(x)}`);

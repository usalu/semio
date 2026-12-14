/** 🪵 How much wood a drawing paints over its crown: per view the area in m2 of the filled shapes that are not foliage and stay visible on top of a foliage shape painted before them, with the shapes that show most, so that a coarse scale can be held against the finer one, where the same wood is hidden. Usage: bun shown.ts <slug>|--file <json> <scale>... [--cell <metres, default 0.01>] [--top <n, default 6>]
 * @see ./draw.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { Mask, VIEWPOINTS } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => { const at = args.indexOf(name); return at < 0 ? undefined : args.splice(at, 2)[1]; };
const cell = Number(flag("--cell") ?? 0.01), top = Number(flag("--top") ?? 6);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args.shift()}/🔣️.json`;
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const soft = new Set((asset.thermal.regions as { id: string; kind: string; areaBasis?: string }[]).filter((r) => r.areaBasis === "exchange" || r.kind === "foliage").map((r) => r.id));
type Item = { shape: { id: string; role: string; filled?: boolean; z?: number; region?: string; regions?: string[] }; rings: { x: number; y: number }[][]; closed: boolean };
for (const d of args.map(Number)) {
  const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
  for (const view of VIEWPOINTS) {
    const items = (state.shapes[view] as readonly Item[]).filter((i) => i.closed && i.shape.filled !== false).map((item, at) => ({ item, at })).sort((a, b) => (a.item.shape.z ?? 0) - (b.item.shape.z ?? 0) || a.at - b.at).map((x) => x.item);
    const box = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
    for (const i of items) for (const r of i.rings) for (const p of r) { box.minX = Math.min(box.minX, p.x); box.maxX = Math.max(box.maxX, p.x); box.minY = Math.min(box.minY, p.y); box.maxY = Math.max(box.maxY, p.y); }
    const frame = { minX: box.minX - 2 * cell, minY: box.minY - 2 * cell, maxX: box.maxX + 2 * cell, maxY: box.maxY + 2 * cell };
    const probe = new Mask(frame, cell);
    const n = probe.width * probe.height;
    const [owner, leafy] = [new Int32Array(n).fill(-1), new Uint8Array(n)];
    items.forEach((item, at) => {
      const m = new Mask(frame, cell); m.fill(item.rings as never, true);
      const foliage = [item.shape.region, ...(item.shape.regions ?? [])].some((r) => r !== undefined && soft.has(r));
      for (let k = 0; k < n; k++) if (m.cells[k]) { owner[k] = at; if (foliage) leafy[k] = 1; else if (leafy[k]) leafy[k] = 2; }
    });
    const over = new Map<number, number>();
    for (let k = 0; k < n; k++) if (leafy[k] === 2 && owner[k]! >= 0) over.set(owner[k]!, (over.get(owner[k]!) ?? 0) + 1);
    const list = [...over].filter(([at]) => ![items[at]!.shape.region, ...(items[at]!.shape.regions ?? [])].some((r) => r !== undefined && soft.has(r))).sort((a, b) => b[1] - a[1]);
    const m2 = (cells: number): string => (cells * cell * cell).toFixed(3);
    console.log(`${asset.id} 1:${d} ${view}: wood over foliage ${m2(list.reduce((s, x) => s + x[1], 0))} m2 in ${list.length} shapes; ${list.slice(0, top).map(([at, c]) => `${items[at]!.shape.id} ${m2(c)}`).join(", ")}`);
  }
}

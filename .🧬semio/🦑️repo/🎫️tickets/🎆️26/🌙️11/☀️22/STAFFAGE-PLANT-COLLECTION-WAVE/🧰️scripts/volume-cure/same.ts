/** 🪞 Compares every `body` shape of one scale with the solids it names: per view the box of the outline the evaluator draws against the box of the projected vertices of those solids as the silhouette guard places them, the area only one of the two covers, and which of the solids are slender. Usage: bun same.ts <slug>|--file <json> <scale> [shape id] [--quiet: only shapes that differ by 0.01 m2 or more]
 * @see ./spot.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { Mask, VIEWPOINTS, worldSolids, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args.shift()}/🔣️.json`;
const d = Number(args[0]);
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const sc = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
const worlds = worldSolids(asset as never, sc.bones as never, d, "body") as readonly World[];
const AXES: Record<string, [number, number]> = { elevation: [0, 1], front: [2, 1], plan: [0, 2] };
const f = (x: number): string => x.toFixed(3);
for (const view of VIEWPOINTS) {
  const [ax, ay] = AXES[view]!;
  for (const item of sc.shapes[view as never] as readonly { shape: { id: string; kind: string; of?: string[] }; rings: { x: number; y: number }[][] }[]) {
    if (item.shape.kind !== "body" || (args[1] !== undefined && !args[1].startsWith("--") && item.shape.id !== args[1])) continue;
    const drawn = item.rings.flat();
    const solids = worlds.filter((w) => item.shape.of!.includes(w.id));
    const xs: number[] = [], ys: number[] = [];
    for (const s of solids) for (let i = 0; i < s.positions.length; i += 3) { xs.push(s.positions[i + ax]!); ys.push(s.positions[i + ay]!); }
    const box = [Math.min(...drawn.map((p) => p.x)), Math.max(...drawn.map((p) => p.x)), Math.min(...drawn.map((p) => p.y)), Math.max(...drawn.map((p) => p.y))];
    const body = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const off = Math.max(...box.map((v, i) => Math.abs(v - body[i]!)));
    const cell = 0.005;
    const mbox = { minX: Math.min(box[0]!, body[0]!) - 0.1, minY: Math.min(box[2]!, body[2]!) - 0.1, maxX: Math.max(box[1]!, body[1]!) + 0.1, maxY: Math.max(box[3]!, body[3]!) + 0.1 };
    const [ma, mb] = [new Mask(mbox, cell), new Mask(mbox, cell)];
    ma.fill(item.rings);
    for (const s of solids) for (let t = 0; t < s.indices.length; t += 3) mb.fill([[0, 1, 2].map((k) => ({ x: s.positions[s.indices[t + k]! * 3 + ax]!, y: s.positions[s.indices[t + k]! * 3 + ay]! }))]);
    let [only, lack] = [0, 0];
    for (let k = 0; k < ma.cells.length; k++) { if (ma.cells[k] && !mb.cells[k]) only++; if (!ma.cells[k] && mb.cells[k]) lack++; }
    if (only + lack < 400 && args.includes("--quiet")) continue;
    console.log(`${view} ${item.shape.id}: drawn ${box.map(f).join(" ")} | solids ${body.map(f).join(" ")} | off ${(off * 1000).toFixed(0)} mm | drawn only ${(only * cell * cell).toFixed(4)} m2, solids only ${(lack * cell * cell).toFixed(4)} m2 | slender ${solids.filter((s) => s.slender === true).map((s) => s.id).join(",") || "-"} | missing ${item.shape.of!.filter((id) => !solids.some((s) => s.id === id)).join(",") || "-"}`);
  }
}

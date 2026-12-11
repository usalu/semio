/** 📦 The body solids of one scale in the world (default pose): id, kind, bone, material, centre and half extents of the bounding box in metres. Usage: bun lobes.ts <slug>|--file <json> <scale> [list] -> lines.
 * @see ./pair.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args.shift()}/🔣️.json`;
const d = Number(args[0]);
const list = (args[1] ?? "body") as "body";
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
const body = worldSolids(asset as never, state.bones as never, d, "body") as readonly World[];
const worlds = list === "body" ? body : (worldSolids(asset as never, state.bones as never, d, list, body) as readonly World[]);
const kinds = new Map((asset.volumes[String(d)][list] as { id: string; kind?: string; of?: string }[]).map((s) => [s.id, s.kind ?? `of ${s.of}`]));
for (const w of worlds) {
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < w.positions.length; i++) { lo[i % 3] = Math.min(lo[i % 3]!, w.positions[i]!); hi[i % 3] = Math.max(hi[i % 3]!, w.positions[i]!); }
  console.log(`${w.id}\t${kinds.get(w.id)}\t${w.bone}\t${w.material}\tc ${lo.map((v, k) => ((v + hi[k]!) / 2).toFixed(2)).join(" ")}\th ${lo.map((v, k) => ((hi[k]! - v) / 2).toFixed(2)).join(" ")}${w.slender ? "\tslender" : ""}`);
}

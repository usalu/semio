/** 🦶️ The body in the frame of one bone, in the default pose: `bun profile.ts <asset document json> <scale> <bone> <body id pattern> [step mm]` prints per step along the bone the range across (v) and sideways (w) of the matching body solids' vertices, in mm, so a skeleton can be laid inside the flesh.
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [file, scaleText, bone, pattern, stepText] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const d = Number(scaleText);
const step = Number(stepText ?? 10) / 1000;
const state = evaluate(asset, { kind: "pose", pose: process.env.POSE ?? asset.presentation.defaultPose }, asset.representations[`${d}`]?.status === "authored" ? { kind: "scale", scale: { denominator: d } } : undefined);
type Axis = { x: number; y: number; z: number };
const frame = state.bones[bone!]!.frame as unknown as { o: Axis; u: Axis; v: Axis; w: Axis };
const rows = new Map<number, number[]>();
for (const solid of worldSolids(asset, state.bones, d, "body").filter((w) => new RegExp(pattern!).test(w.id))) for (let n = 0; n < solid.positions.length / 3; n++) {
  const e = [solid.positions[3 * n]! - frame.o.x, solid.positions[3 * n + 1]! - frame.o.y, solid.positions[3 * n + 2]! - frame.o.z];
  const [u, v, w] = [frame.u, frame.v, frame.w].map((a) => e[0]! * a.x + e[1]! * a.y + e[2]! * a.z) as [number, number, number];
  const k = Math.round(u / step);
  const row = rows.get(k) ?? [Infinity, -Infinity, Infinity, -Infinity];
  rows.set(k, [Math.min(row[0]!, v), Math.max(row[1]!, v), Math.min(row[2]!, w), Math.max(row[3]!, w)]);
}
for (const [k, row] of [...rows].sort((a, b) => a[0] - b[0])) console.log(`u ${(k * step * 1000).toFixed(0)}: v ${(row[0]! * 1000).toFixed(1)}…${(row[1]! * 1000).toFixed(1)} w ${(row[2]! * 1000).toFixed(1)}…${(row[3]! * 1000).toFixed(1)}`);

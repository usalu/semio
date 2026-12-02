/** 🧍 Prints the posed frame of every bone of an asset (origin and axes in standing metres: ahead, up, left) and, per bone, the rough local reach of the realistic 1:50 solids as a size guide for hand-placing props in the frame of their bone.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- e-posed.ts <category/slug> [pose|-] [frame-bones-regex] [reach-bones-regex]`; with `json` as the third argument it writes the posed frames to `../🗑️generated/goofy/frames/<slug>.posed.json` instead (read by `e_kit.py` to state the paint order as the figure is carried).
 * @see ./board.py
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const [slug, poseId, filter, reachFilter] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog", slug!, "🔣️.json"), "utf8")).asset;
const state = evaluate(asset, { kind: "pose", pose: poseId && poseId !== "-" ? poseId : asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } });
const f = (v: any): string => [v.x ?? v[0], v.y ?? v[1], v.z ?? v[2]].map((n: number) => n.toFixed(3)).join(",");
const frames = state.bones;
if (filter === "json") {
  const out = join(HERE, "../🗑️generated/goofy/frames");
  mkdirSync(out, { recursive: true });
  const vec = (v: any): number[] => [v.x, v.y, v.z];
  writeFileSync(join(out, `${slug!.split("/").pop()}.posed.json`), JSON.stringify(Object.fromEntries(asset.rig.bones.map((b: any) => [b.id, { o: vec(frames[b.id].frame.o), u: vec(frames[b.id].frame.u), v: vec(frames[b.id].frame.v), w: vec(frames[b.id].frame.w) }]))));
  process.exit(0);
}
const match = new RegExp(filter ?? ".");
const reaching = new RegExp(reachFilter ?? "^$");
for (const bone of asset.rig.bones) {
  if (!match.test(bone.id)) continue;
  const fr = frames?.[bone.id]?.frame ?? frames?.[bone.id];
  const reach: string[] = [];
  for (const solid of asset.volumes["50"].body.filter((s: any) => s.bone === bone.id)) {
    const pts: number[][] = [];
    const t = solid.transform?.translation ?? [0, 0, 0];
    if (solid.sections) for (const s of solid.sections) pts.push([s.at[0], s.at[1], s.at[2], Math.max(s.rx, s.ry)]);
    else if (solid.p0) pts.push([...solid.p0, solid.r0], [...solid.p1, solid.r1]);
    else if (solid.radii) pts.push([...t, Math.max(...solid.radii)]);
    else if (solid.size) pts.push([...t, Math.max(...solid.size) / 2]);
    else if (solid.profile) pts.push([...(solid.origin ?? t), Math.max(...solid.profile.map((p: number[]) => Math.max(Math.abs(p[0]), p[1])))]);
    else pts.push([...t, 0]);
    const lo = [0, 1, 2].map((i) => Math.min(...pts.map((p) => p[i]! - p[3]!)).toFixed(2));
    const hi = [0, 1, 2].map((i) => Math.max(...pts.map((p) => p[i]! + p[3]!)).toFixed(2));
    reach.push(`${solid.id}:${solid.kind}:${solid.material}[${lo}|${hi}]`);
  }
  console.log(`${bone.id} o(${fr ? f(fr.o) : "?"}) u(${fr ? f(fr.u) : "?"}) v(${fr ? f(fr.v) : "?"}) w(${fr ? f(fr.w) : "?"})` + (reaching.test(bone.id) ? "\n   " + reach.join("\n   ") : ""));
}

/** ⚖️ Compares bounded smooth joint channels with the previous unbounded tangents on the same live catalog. */
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import type { Asset, Bone, Clip } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";

const staffage = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const generated = join(import.meta.dir, "🗑️generated");
const animation = join(staffage, "🔨️modules/🎞️animation/🟦️.ts");
const snapshot = join(generated, "unbounded-tangent-oracle.ts");
const unboundedReturn = "return clamp(slope, 3 * Math.max(below / afterS, -above / beforeS), 3 * Math.min(above / afterS, -below / beforeS));";
const currentCode = readFileSync(animation, "utf8");
if (!currentCode.includes(unboundedReturn)) throw Error("The control-point limit implementation changed");
writeFileSync(snapshot, currentCode.replace(unboundedReturn, "return slope;").replace(/from "(\.\.[^"]+)"/g, (_match, path: string) => `from "${resolve(dirname(animation), path)}"`));
const { sampleClip } = await import(pathToFileURL(animation).href);
const before = (await import(pathToFileURL(snapshot).href)).sampleClip as typeof sampleClip;
const { solveChain, sinCosDeg } = await import(pathToFileURL(join(staffage, "🔨️modules/🦴️rig/🟦️.ts")).href) as typeof import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts");
type Values = Readonly<Record<string, {angleDeg: number; abductionDeg: number; twistDeg: number; dx: number; dy: number}>>;
function excess({ id, joint }: Bone, offsets: Values) {
  const offset = offsets[id]!;
  const compare = (value: number, min: number | undefined, max: number | undefined) => Math.max((min ?? -Infinity) - value, value - (max ?? Infinity), 0);
  if (joint.type === "revolute" && !joint.continuousTwist) {
    return Math.max(compare(offset.angleDeg, joint.minDeg, joint.maxDeg), compare(offset.abductionDeg, -180, 180), compare(offset.twistDeg, joint.twistMinDeg ?? -180, joint.twistMaxDeg ?? 180)) > 1e-5;
  }
  if (joint.type === "prismatic") {
    const { cos, sin } = sinCosDeg(joint.axisDeg ?? 0);
    return compare(offset.dx * cos + offset.dy * sin, joint.minM, joint.maxM) > 1e-7;
  }
  return false;
}

type Point = readonly [number, number, number];
const distance = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const catalog = join(staffage, "🗂️catalog");
const manifest = read(join(catalog, "🔣️.json"));
const folders = new Map<string, string>(manifest.categories.map(({ id, folder }: { id: string; folder: string }) => [id, folder]));
const selected = new Set(process.argv.slice(2));
const rows = [];
for (const { id, category } of manifest.entries) {
  if (selected.size > 0 && !selected.has(id) && !selected.has(category)) continue;
  const asset = read(join(catalog, folders.get(category)!, id, "🔣️.json")).asset as Asset;
  for (const clip of asset.clips) {
    const times = [...new Set([0, ...clip.keys.map((key) => key.t), clip.durationS])].sort((a,b) => a-b);
    const samples = new Set(times);
    for (let i = 1; i < times.length; i++) {
      const dt = times[i]! - times[i-1]!;
      for (let step = 1; step < 16; step++) samples.add(times[i-1]! + dt * step / 16);
    }
    const beforeExceeded = new Set<string>();
    const afterExceeded = new Set<string>();
    const keyedExceeded = new Set<string>();
    let maxPosition = 0;
    let maxAnchor = 0;
    let maxAnchorBone = "";
    let timeAtMaxAnchor = 0;
    const planted = new Map();
    for (const span of clip.contacts) {
      const anchor = asset.anchors.find((x) => x.id === span.anchor);
      if (anchor) planted.set(span, anchor);
    }
    for (const time of samples) {
      const old = before(asset, clip as Clip, time);
      const now = sampleClip(asset, clip, time);
      for (const bone of asset.rig.bones) {
        if (excess(bone, old.offsets)) beforeExceeded.add(bone.id);
        if (excess(bone, now.offsets)) {
          afterExceeded.add(bone.id);
          if (times.includes(time)) keyedExceeded.add(bone.id);
        }
      }
      const a = solveChain(asset.rig, old.offsets, old.root);
      const b = solveChain(asset.rig, now.offsets, now.root);
      for (const bone of asset.rig.bones) maxPosition = Math.max(maxPosition, distance(a[bone.id]!.frame.o, b[bone.id]!.frame.o));
      for (const [{ fromS, toS }, anchor] of planted) {
        if (time < fromS || time > toS) continue;
        const placed = (frame: (typeof a)[string]["frame"]) => frame.o.map((v, i) => v + anchor.x * frame.u[i]! + anchor.y * frame.v[i]! + (anchor.z ?? 0) * frame.w[i]!) as unknown as Point;
        const change = distance(placed(a[anchor.bone]!.frame), placed(b[anchor.bone]!.frame));
        if (change > maxAnchor) {
          maxAnchor = change;
          maxAnchorBone = anchor.id;
          timeAtMaxAnchor = time;
        }
      }
    }
    rows.push({ id, category, clip: clip.id, samples: samples.size, maxPosition, maxAnchor, maxAnchorBone, timeAtMaxAnchor, beforeExceeded: [...beforeExceeded], afterExceeded: [...afterExceeded], keyedExceeded: [...keyedExceeded] });
  }
}
writeFileSync(join(generated, "joint-travel-comparison.json"), JSON.stringify(rows));
console.log(`${rows.length} clips, ${rows.reduce((n,r) => n + r.samples, 0)} samples, ${rows.filter(r => r.beforeExceeded.length).length} clips exceeded before, ${rows.filter(r => r.afterExceeded.length).length} exceed now (${rows.filter(r => r.keyedExceeded.length).length} at keys)`);

/** 🔎️ What the balance does not show, never a write: `bun audit.ts <file.json> <clip id> [--on <anchor>…] [--gap <anchor> <anchor>]…` samples the clip 481 times and prints every joint that leaves its limits (angle, or travel along the axis of a sliding joint), for each anchor after `--on` its height over the ground and its speed along (least and most), and for each pair after `--gap` the least and largest distance of the two anchors.
 * @see ./lab.ts — the bench */
import { readFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, clipId, ...rest] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const clip = asset.clips.find((c: any) => c.id === clipId);
const on: string[] = [];
const gaps: [string, string][] = [];
for (let i = 0; i < rest.length; i++) {
  if (rest[i] === "--gap") gaps.push([rest[++i]!, rest[++i]!]);
  else if (rest[i] !== "--on") on.push(rest[i]!);
}
const span = () => ({ low: Number.POSITIVE_INFINITY, high: Number.NEGATIVE_INFINITY });
const widen = (s: { low: number; high: number }, v: number) => ((s.low = Math.min(s.low, v)), (s.high = Math.max(s.high, v)));
const out = new Map<string, { low: number; high: number; limit: string }>();
const heights = on.map(span);
const speeds = on.map(span);
const distances = gaps.map(span);
const count = 480;
const step = clip.durationS / count;
let previous: any;
for (let k = 0; k <= count; k++) {
  const state = evaluate(asset, { kind: "clip", clip: clipId, timeS: Math.min(k * step, clip.durationS - 1e-9) } as any) as any;
  for (const bone of asset.rig.bones) {
    const offset = state.bones[bone.id]?.offset;
    const joint = bone.joint;
    if (!offset || !joint) continue;
    const axis = ((joint.axisDeg ?? 0) * Math.PI) / 180;
    const [value, low, high] = joint.type === "prismatic" ? [(offset.dx ?? 0) * Math.cos(axis) + (offset.dy ?? 0) * Math.sin(axis), joint.minM, joint.maxM] : [offset.angleDeg ?? 0, joint.minDeg, joint.maxDeg];
    if (joint.type === "fixed" || low === undefined || high === undefined || (value >= low - 1e-6 && value <= high + 1e-6)) continue;
    const entry = out.get(bone.id) ?? { ...span(), limit: `${low} to ${high}` };
    widen(entry, value);
    out.set(bone.id, entry);
  }
  on.forEach((id, i) => {
    widen(heights[i]!, state.anchors[id].at.y);
    if (previous && k < count) widen(speeds[i]!, (state.anchors[id].at.x - previous.anchors[id].at.x) / step);
  });
  gaps.forEach(([a, b], i) => widen(distances[i]!, Math.hypot(state.anchors[a].at.x - state.anchors[b].at.x, state.anchors[a].at.y - state.anchors[b].at.y)));
  previous = state;
}
console.log(`${asset.id} ${clipId}: ${out.size ? [...out].map(([id, e]) => `${id} ${e.low.toFixed(3)} to ${e.high.toFixed(3)} outside ${e.limit}`).join("; ") : "every joint inside its limits"}`);
on.forEach((id, i) => console.log(`  ${id}: height ${(heights[i]!.low * 1000).toFixed(2)} to ${(heights[i]!.high * 1000).toFixed(2)} mm, speed along ${speeds[i]!.low.toFixed(3)} to ${speeds[i]!.high.toFixed(3)} m/s`));
gaps.forEach(([a, b], i) => console.log(`  ${a} to ${b}: ${(distances[i]!.low * 1000).toFixed(2)} to ${(distances[i]!.high * 1000).toFixed(2)} mm apart`));

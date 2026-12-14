/** 🦯️ The hand re-key of the elder's clip `cane-gait`, as a trial copy and never a write of the catalog: `bun elderly-with-cane.ts <catalog file> <out file>`.
 *
 * What was wrong: the planted anchors disagreed about where the pelvis is. While the left ball and the right heel stood together (0.85 to 1.088 s) the right heel crept 1.1 mm against the left ball, and the cane tip 1.5 mm. The cane tip is the earliest planted contact of the left stance, so the engine drove the root from the tip towards the left ball and never crossfaded to the right heel; when tip and ball left together at 1.088 s the root jumped those 1.1 mm onto the right heel within one sample: 4.3 kN.
 *
 * What is keyed now: nothing of the gait changes (same keys, cadence, stride, contact spans), but every anchor that stands holds its place exactly at every key. The leading foot leads: the root path is the one its heel and ball give (`MASTER`). The trailing leg is solved (thigh, shank) so that its ball stays over the place where it stood until it leaves (at the height the clip gives it: the foot rolls over the toes and the ball rises 2 mm), and the cane arm (upper arm, forearm) so that the tip stays where it landed through the whole left stance. A key is added at 1.088 s, the instant tip and ball leave, so the handover to the right heel happens on a key.
 * @see ./ik.ts — the placement tools */
import { measure, round } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { keyOffsets, place, posed, sampledKey, state, world } from "./ik.ts";

import { readBase, writeSpliced } from "./splice.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const clip = asset.clips.find((c: any) => c.id === "cane-gait");
const D = clip.durationS;
const OFF_S = 1.088;
const MASTER = [
  { anchor: "heel-l", fromS: 0, toS: 0.578 },
  { anchor: "ball-l", fromS: 0.238, toS: 0.85 },
  { anchor: "heel-r", fromS: 0.85, toS: 1.428 },
  { anchor: "ball-r", fromS: OFF_S, toS: D },
];
const SLAVES = [
  { anchor: "cane-tip", bones: ["arm-r", "forearm-r"], fromS: 0, toS: OFF_S, plantS: 0, lap: 0 },
  { anchor: "ball-l", bones: ["thigh-l", "shank-l"], fromS: 0.85, toS: OFF_S, plantS: 0.85, lap: 0 },
  { anchor: "ball-r", bones: ["thigh-r", "shank-r"], fromS: 0, toS: 0.238, plantS: D - 1e-7, lap: 1 },
];
if (!clip.keys.some((key: any) => key.t === OFF_S)) clip.keys = [...clip.keys, sampledKey(base.doc.asset, base.doc.asset.clips.find((c: any) => c.id === "cane-gait"), OFF_S)].sort((a: any, b: any) => a.t - b.t);
const lead = structuredClone(asset);
const leadClip = lead.clips.find((c: any) => c.id === "cane-gait");
leadClip.contacts = MASTER;
leadClip.advanceM = 0;
const lap = world(lead, "cane-gait", D - 1e-7).root.x - world(lead, "cane-gait", 0).root.x;
let moved = 0;
for (const slave of SLAVES) {
  const stood = world(lead, "cane-gait", slave.plantS).anchor(slave.anchor).x - slave.lap * lap;
  for (const key of clip.keys) {
    if (key.t < slave.fromS || key.t > slave.toS) continue;
    const root = world(lead, "cane-gait", key.t).root;
    const before = keyOffsets(asset, key);
    const height = slave.anchor === "cane-tip" ? -root.y : posed(asset, before).anchor(slave.anchor).y;
    if (process.env.DEBUG) console.log(key.t, slave.anchor, "root", root, "now", posed(asset, before).anchor(slave.anchor), "to", stood - root.x, height);
    const solved = place(asset, before, slave.bones, (body) => [body.anchor(slave.anchor).x - (stood - root.x), body.anchor(slave.anchor).y - height], `${slave.anchor} at ${key.t}`);
    moved = Math.max(moved, ...slave.bones.map((bone) => Math.abs(solved[bone]!.angleDeg! - before[bone]!.angleDeg!)));
    state(asset, key, solved, slave.bones);
  }
}
console.log(`advance of the leading feet per cycle ${lap.toFixed(6)} m; largest change of a joint angle ${moved.toFixed(4)}°`);
clip.advanceM = round(measure(asset, "cane-gait").advanceM, 9);
const result = measure(asset, "cane-gait", ["thigh-l", "shank-l", "arm-r", "forearm-r"]);
writeSpliced(base, asset, out, { clips: ["cane-gait"] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);

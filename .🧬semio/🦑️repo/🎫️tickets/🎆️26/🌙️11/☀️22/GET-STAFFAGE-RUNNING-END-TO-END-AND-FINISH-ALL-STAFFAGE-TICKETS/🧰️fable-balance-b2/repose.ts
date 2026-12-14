/** 🧳️ Re-poses the pulling arm of `traveller-with-rolling-suitcase` so that the trolley rolls level at the steady speed of the walk: `bun repose.ts <catalog file> <out file> <tilt °> <wheel behind m>` reads the catalog file, keys the case of `pull-walk` at a constant tilt with its wheel patch on the ground at `-behind + speed × t` (the two sliding joints take the path of the pelvis out, the wheels make the whole number of turns that is nearest to rolling without slip, so the cycle closes), bends the left arm at every key so that the grip is on the handle (shoulder and elbow solved from the two-link reach, wrist straight), gives the six key poses of the walk and `pulling-suitcase` the same arm and case at their time of the cycle, states the texts that describe arm, tilt and speed, and writes the whole document to the out file. Legs, trunk, bag and right arm keep their keys. Prints the range of every solved channel against its joint limit.
 * @see ../🧰️fable-balance-b/stride.ts — `settle`, the Newton solve
 * @see ../🧰️fable-balance-b/recipes/traveller-with-rolling-suitcase.ts — the walk this builds on */
import { readFileSync, writeFileSync } from "node:fs";
import { sampleClip, samplePose } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { settle } from "../🧰️fable-balance-b/stride.ts";

type Offsets = Record<string, Record<"angleDeg" | "abductionDeg" | "twistDeg" | "dx" | "dy", number>>;
type Root = { x: number; y: number; angleDeg: number };
const [file, out, tiltArg, behindArg] = process.argv.slice(2) as string[];
const [tiltDeg, behindM] = [Number(tiltArg), Number(behindArg)];
const text = readFileSync(file!, "utf8");
const doc = JSON.parse(text);
if (JSON.stringify(doc, null, 1) + "\n" !== text) throw new Error("the catalog file is not in the form this tool writes");
const asset = doc.asset;
const clip = asset.clips.find((c: any) => c.id === "pull-walk");
const MINE = ["arm-l", "forearm-l", "hand-l", "case-lift", "case-slide", "suitcase", "case-wheels"] as const;
const CHANNELS = ["angleDeg", "abductionDeg", "twistDeg", "dx", "dy"] as const;
const round = (value: number): number => Number(value.toFixed(5)) + 0;
const anchor = (offsets: Offsets, id: string, root: Root) => {
  const a = asset.anchors.find((x: any) => x.id === id);
  const { o, u, v, w } = (solveChain(asset.rig, offsets as any, root) as any)[a.bone].frame;
  return { x: o[0] + u[0] * a.x + v[0] * a.y + w[0] * (a.z ?? 0), y: o[1] + u[1] * a.x + v[1] * a.y + w[1] * (a.z ?? 0) };
};
const speedMS = clip.advanceM / clip.durationS;
const turnDeg = -360 * Math.round(clip.advanceM / (2 * Math.PI * asset.rig.bones.find((b: any) => b.id === "case-wheels").lengthM));
const spans = new Map<string, [number, number]>();
const note = (name: string, value: number) => spans.set(name, [Math.min(spans.get(name)?.[0] ?? value, value), Math.max(spans.get(name)?.[1] ?? value, value)]);

/** 🦾️ Puts case and arm of `offsets` in place: `rootOf` gives the root the offsets stand on (it may depend on them), `wheelX` the place of the wheel patch relative to that root. */
const place = (offsets: Offsets, rootOf: () => Root, wheelX: number): void => {
  offsets.suitcase!.angleDeg = tiltDeg;
  offsets["hand-l"]!.angleDeg = 0;
  settle(offsets, [["case-lift", "dx"], ["case-slide", "dx"]], () => {
    const root = rootOf();
    const at = anchor(offsets, "case-wheel-patch", root);
    return [at.x - root.x - wheelX, at.y];
  });
  const first = rootOf();
  const frames = solveChain(asset.rig, offsets as any, first) as any;
  const shoulder = { x: frames["arm-l"].frame.o[0], y: frames["arm-l"].frame.o[1] };
  const handle = anchor(offsets, "case-handle", first);
  const [upper, lower] = [Math.hypot(frames["forearm-l"].frame.o[0] - shoulder.x, frames["forearm-l"].frame.o[1] - shoulder.y), Math.hypot(anchor(offsets, "grip-l", first).x - frames["forearm-l"].frame.o[0], anchor(offsets, "grip-l", first).y - frames["forearm-l"].frame.o[1])];
  const reach = Math.hypot(handle.x - shoulder.x, handle.y - shoulder.y);
  if (reach > upper + lower - 0.002) throw new Error(`the handle is ${(reach * 1000).toFixed(1)} mm from the shoulder, the arm is ${((upper + lower) * 1000).toFixed(1)} mm long`);
  offsets["forearm-l"]!.angleDeg = (Math.acos((reach * reach - upper * upper - lower * lower) / (2 * upper * lower)) * 180) / Math.PI;
  const grip = anchor(offsets, "grip-l", first);
  offsets["arm-l"]!.angleDeg += ((Math.atan2(handle.y - shoulder.y, handle.x - shoulder.x) - Math.atan2(grip.y - shoulder.y, grip.x - shoulder.x)) * 180) / Math.PI;
  settle(offsets, [["arm-l", "angleDeg"], ["forearm-l", "angleDeg"]], () => {
    const root = rootOf();
    const [grip, handle] = [anchor(offsets, "grip-l", root), anchor(offsets, "case-handle", root)];
    return [grip.x - handle.x, grip.y - handle.y];
  });
  for (const bone of MINE) for (const channel of ["angleDeg", "dx"] as const) offsets[bone]![channel] = round(offsets[bone]![channel]);
};

const times = clip.keys.map((k: any) => k.t) as number[];
const solved = times.map((t) => {
  const sample = sampleClip(asset, clip, t === clip.durationS ? 0 : t) as any;
  const offsets = structuredClone(sample.offsets) as Offsets;
  const root = sample.root as Root;
  place(offsets, () => root, -behindM + speedMS * (t === clip.durationS ? 0 : t) - root.x);
  offsets["case-wheels"]!.angleDeg = round((turnDeg * t) / clip.durationS);
  for (const bone of MINE) for (const channel of ["angleDeg", "dx"] as const) if (bone !== "case-wheels") note(`${bone}.${channel}`, offsets[bone]![channel]);
  return { t, offsets, root };
});

const WALK: Record<string, number> = { "contact-left": 0, "loading-left": 0.15, "passing-left": 0.3, "contact-right": 0.6, "loading-right": 0.75, "passing-right": 0.9, "pulling-suitcase": 0.9 };
for (const [id, t] of Object.entries(WALK)) {
  const pose = asset.poses.find((p: any) => p.id === id);
  const at = solved.find((s) => Math.abs(s.t - t) < 1e-9)!;
  const wheelX = -behindM + speedMS * t - at.root.x;
  const offsets = structuredClone((samplePose(asset, pose) as any).offsets) as Offsets;
  const rootOf = (): Root => {
    const trial = { ...pose, bones: { ...pose.bones, ...Object.fromEntries(MINE.map((bone) => [bone, { ...pose.bones[bone], angleDeg: offsets[bone]!.angleDeg, dx: offsets[bone]!.dx }])) } };
    return (samplePose(asset, trial) as any).root;
  };
  place(offsets, rootOf, wheelX);
  for (const bone of MINE) {
    if (bone === "case-wheels") continue;
    const channel = bone.startsWith("case-") ? "dx" : "angleDeg";
    pose.bones[bone] = { [channel]: offsets[bone]![channel] };
  }
  const root = rootOf();
  console.log(`pose ${id} (${t} s): arm ${offsets["arm-l"]!.angleDeg} forearm ${offsets["forearm-l"]!.angleDeg} lift ${offsets["case-lift"]!.dx} slide ${offsets["case-slide"]!.dx}; wheel ${(anchor(offsets, "case-wheel-patch", root).y * 1e6).toFixed(1)} µm over the ground, hand to handle ${(Math.hypot(anchor(offsets, "grip-l", root).x - anchor(offsets, "case-handle", root).x, anchor(offsets, "grip-l", root).y - anchor(offsets, "case-handle", root).y) * 1e6).toFixed(1)} µm`);
}

const base = asset.poses.find((p: any) => p.id === "contact-left").bones;
clip.keys = clip.keys.map((key: any, i: number) => {
  if (key.pose !== "contact-left") throw new Error(`key ${key.t} stands on ${key.pose}`);
  const { offsets } = solved[i]!;
  const bones: Record<string, Record<string, number>> = {};
  for (const bone of asset.rig.bones) {
    if (!(MINE as readonly string[]).includes(bone.id)) {
      if (key.bones?.[bone.id]) bones[bone.id] = key.bones[bone.id];
      continue;
    }
    const stated: Record<string, number> = {};
    for (const channel of CHANNELS) if (Math.abs(offsets[bone.id]![channel] - (base[bone.id]?.[channel] ?? 0)) > 5e-6) stated[channel] = offsets[bone.id]![channel];
    if (Object.keys(stated).length) bones[bone.id] = stated;
  }
  return { ...key, bones };
});

const restate = (holder: any, pairs: readonly (readonly [string, string, string])[]) => {
  for (const [language, from, to] of pairs) {
    if (!holder.description[language].includes(from)) throw new Error(`the ${language} text has no "${from}"`);
    holder.description[language] = holder.description[language].replace(from, to);
  }
};
const lean = Math.round(Math.abs(tiltDeg));
restate(clip, [
  ["en", "the right arm swings, the left holds the grip behind; the trolley tilts a little with every step and its wheels make five turns per cycle of 1.22 m.", `the right hand holds the strap of the bag at the shoulder, the left arm holds the grip behind with a bent elbow that gives with every step; the trolley rolls level at that speed, tilted ${lean} degrees, and its wheels make five turns per cycle of 1.22 m.`],
  ["de", "der rechte Arm schwingt, der linke hält hinten den Griff; der Trolley kippt mit jedem Schritt ein wenig und seine Räder drehen sich fünfmal je Zyklus von 1,22 m.", `die rechte Hand hält den Taschenriemen an der Schulter, der linke Arm hält hinten den Griff mit gebeugtem Ellbogen, der bei jedem Schritt nachgibt; der Trolley rollt gleichmäßig mit dieser Geschwindigkeit, um ${lean} Grad gekippt, und seine Räder drehen sich fünfmal je Zyklus von 1,22 m.`],
]);
restate(asset.poses.find((p: any) => p.id === "pulling-suitcase"), [
  ["en", "Midstance of a steady walk at 1.2 m/s: the left arm reaches back to the grip, the trolley trails tilted about 45 degrees on its two wheels.", `Midstance of a steady walk at 1.0 m/s (3.7 km/h): the left arm reaches back to the grip with a bent elbow, the trolley trails tilted ${lean} degrees on its two wheels.`],
  ["de", "Mittlere Standphase beim gleichmäßigen Gehen mit 1,2 m/s: der linke Arm greift nach hinten zum Griff, der Trolley folgt um etwa 45 Grad gekippt auf seinen zwei Rädern.", `Mittlere Standphase beim gleichmäßigen Gehen mit 1,0 m/s (3,7 km/h): der linke Arm greift mit gebeugtem Ellbogen nach hinten zum Griff, der Trolley folgt um ${lean} Grad gekippt auf seinen zwei Rädern.`],
]);

for (const [name, [low, high]] of spans) {
  const [bone, channel] = name.split(".") as [string, string];
  const joint = asset.rig.bones.find((b: any) => b.id === bone).joint;
  const [min, max] = channel === "dx" ? [joint.minM, joint.maxM] : [joint.minDeg, joint.maxDeg];
  console.log(`${name}: ${low} to ${high} (limit ${min} to ${max})${low < min || high > max ? " OUTSIDE" : ""}`);
}
writeFileSync(out!, JSON.stringify(doc, null, 1) + "\n");
console.log(`${out} written: tilt ${tiltDeg}°, wheel ${behindM} m behind, ${speedMS.toFixed(4)} m/s, wheels ${turnDeg.toFixed(2)}° per cycle`);

/** 🛠️ Authors the centre-stand manoeuvre of a two-wheeler so every channel has a continuous velocity: `author-stand.ts <asset json> <clip> <stand down from s> <touchdown s> <parked s> [--write]`.
 *
 * The stand swings down at rest in two halves (ease `in`, then `out` through the exact half-way pose). From touchdown to parked the bike follows the constraint path (both stand feet planted where they touched, front tyre on the ground and rolling, rear wheel keeping its world orientation) with a constant acceleration to the middle and a constant deceleration from it: six equal intervals at the path fractions 0, 1/18, 4/18, 9/18, 14/18, 17/18, 1. The second and the second last key lie on the chord of their neighbours (a quarter in), which is what makes ease `in` and `out` meet the `smooth` segments without a step of velocity. Touchdown and parked poses stay as authored; the rolling of the front wheel is scaled to close on the authored parked angle. Without `--write` it only prints.
 *
 * `--stand-x <m>` moves the pivot of the stand bone along the frame first and re-authors the parked pose from the end of the path (root, rear wheel, and the front wheel by pure rolling); the named poses that stand on the stand (`parked-on-stand`, `idling-seat-open`) take its root angle. That is the redesign for a vehicle whose centre of mass lay behind the stand feet: with the feet behind it the front tyre carries load and the parked pose is balanced in moments. */
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import type { Asset, AssetDocument, Pose } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

type Channels = { stand: number; twist: number; wf: number; wr: number; x: number; angle: number };
const CHANNELS = ["stand", "twist", "wf", "wr", "x", "angle"] as const;

const [file, clipId, downS, touchS, parkedS] = process.argv.slice(2) as [string, string, string, string, string];
const write = process.argv.includes("--write");
const standAt = process.argv.indexOf("--stand-x");
const standX = standAt >= 0 ? Number(process.argv[standAt + 1]) : undefined;
const path = resolve(file);
const source = readFileSync(path, "utf8");
const document = JSON.parse(source) as AssetDocument;
if (JSON.stringify(document, null, 1) !== source.trimEnd()) throw new Error("the document does not round-trip byte for byte");
const asset = (standX === undefined ? document.asset : { ...document.asset, rig: { ...document.asset.rig, bones: document.asset.rig.bones.map((bone) => (bone.id === "stand" ? { ...bone, x: standX } : bone)) } }) as Asset;
const poseOf = (id: string): Pose => asset.poses.find((pose) => pose.id === id)!;
const channelsOf = (pose: Pose): Channels => ({ stand: pose.bones["stand"]?.angleDeg ?? 0, twist: pose.bones["steer"]?.twistDeg ?? 0, wf: pose.bones["wheel-f"]?.angleDeg ?? 0, wr: pose.bones["wheel-r"]?.angleDeg ?? 0, x: pose.root?.x ?? 0, angle: pose.root?.angleDeg ?? 0 });
const steers = poseOf("parked-stopped").bones["steer"]?.twistDeg !== undefined;
const posed = (id: string, base: Pose, c: Channels, contacts: readonly string[]): Pose => ({ ...base, id, bones: { stand: { angleDeg: c.stand }, ...(steers ? { steer: { twistDeg: c.twist } } : {}), "wheel-f": { angleDeg: c.wf }, "wheel-r": { angleDeg: c.wr } }, root: { x: c.x, y: 0, angleDeg: c.angle }, contacts: [...contacts] }) as Pose;
const stateOf = (pose: Pose) => evaluate({ ...asset, poses: [...asset.poses, { ...pose, id: "probe" }] } as Asset, { kind: "pose", pose: "probe" });
const mix = (a: Channels, b: Channels, w: number): Channels => Object.fromEntries(CHANNELS.map((k) => [k, a[k] + (b[k] - a[k]) * w])) as Channels;

const rest = poseOf("rolled-to-stop");
const touch = poseOf("stand-touchdown");
const parked = poseOf("parked-stopped");
const c0 = channelsOf(touch);
const c1 = channelsOf(parked);
const STANDING = ["parked-on-stand", "idling-seat-open"];
const lifted = ["contact-f", "stand-foot-left", "stand-foot-right"];
const radius = asset.rig.bones.find((bone) => bone.id === "wheel-f")!.lengthM;
const touched = stateOf(touch);
const footX = touched.anchors["stand-foot-left"]!.at.x;
const hubX = touched.bones["wheel-f"]!.origin.x;

function onPath(fraction: number): { c: Channels; roll: number } {
  const stand = c0.stand + (c1.stand - c0.stand) * fraction;
  const twist = c0.twist + (c1.twist - c0.twist) * fraction;
  const gap = (angle: number): number => {
    const s = stateOf(posed("probe", touch, { ...c0, stand, twist, angle, x: 0 }, lifted));
    return s.anchors["stand-foot-left"]!.at.y - s.anchors["contact-f"]!.at.y;
  };
  let lo = c0.angle - 6;
  let hi = c0.angle + 1;
  const rising = gap(hi) > gap(lo);
  if (Math.sign(gap(lo)) === Math.sign(gap(hi))) throw new Error(`no root angle puts the stand foot and the front tyre on the ground at fraction ${fraction}`);
  for (let i = 0; i < 60; i++) {
    const mid = (lo + hi) / 2;
    if (gap(mid) > 0 === rising) hi = mid;
    else lo = mid;
  }
  const angle = (lo + hi) / 2;
  const free = stateOf(posed("probe", touch, { ...c0, stand, twist, angle, x: 0 }, lifted));
  const x = footX - free.anchors["stand-foot-left"]!.at.x;
  const roll = -(angle - c0.angle) - (((free.bones["wheel-f"]!.origin.x + x - hubX) / radius) * 180) / Math.PI;
  return { c: { stand, twist, wf: c0.wf, wr: c0.wr - (angle - c0.angle), x, angle }, roll };
}

const end = onPath(1);
console.log(`${asset.id}: path end against the authored parked pose: x ${(end.c.x - c1.x).toExponential(2)} m, angle ${(end.c.angle - c1.angle).toExponential(2)}°, rear wheel ${(end.c.wr - c1.wr).toExponential(2)}°, rolling ${end.roll.toFixed(4)}° against authored ${(c1.wf - c0.wf).toFixed(4)}°`);
if (standX !== undefined) Object.assign(c1, { x: end.c.x, angle: end.c.angle, wr: end.c.wr, wf: c0.wf + end.roll });
const path3 = [4 / 18, 9 / 18, 14 / 18].map((fraction) => {
  const { c, roll } = onPath(fraction);
  return { ...c, wf: c0.wf + ((c1.wf - c0.wf) * roll) / end.roll };
});
const [k2, k3, k4] = path3 as [Channels, Channels, Channels];
const k1 = mix(c0, k2, 1 / 4);
const k5 = mix(c1, k4, 1 / 4);
const half = mix(channelsOf(rest), c0, 1 / 2);
const transfer = { en: "Centre stand transfer with both pads fixed to the pavement and the front tyre rolling.", de: "Beim Aufbocken stehen beide Ständerfüße auf dem Boden und der Vorderreifen rollt." };
const authored: Pose[] = [
  { ...posed("stand-swinging-down", touch, half, rest.contacts), title: { en: "Stand swinging down", de: "Ständer schwenkt aus" }, description: { en: "Technical key: the stand is half-way down, the vehicle at rest on both tyres.", de: "Technische Schlüsselstellung: der Ständer ist halb ausgeklappt, das Fahrzeug ruht auf beiden Reifen." } },
  touch,
  { ...posed("rear-tyre-leaving", touch, k1, lifted), title: { en: "Rear tyre leaving the ground", de: "Hinterreifen löst sich vom Boden" }, description: transfer },
  { ...posed("rear-tyre-rising", touch, k2, lifted), title: { en: "Rear tyre rising", de: "Hinterreifen hebt ab" }, description: transfer },
  { ...posed("rock-onto-stand", touch, k3, lifted), title: { en: "Rocking onto the stand", de: "Auf den Ständer aufbocken" }, description: transfer },
  { ...posed("stand-nearing-upright", touch, k4, lifted), title: { en: "Stand nearing upright", de: "Ständer fast senkrecht" }, description: transfer },
  { ...posed("stand-settling", touch, k5, lifted), title: { en: "Settling on the stand", de: "Setzt sich auf den Ständer" }, description: transfer },
];
for (const pose of authored) {
  const s = stateOf(pose);
  const y = (a: string) => (s.anchors[a]!.at.y * 1000).toFixed(3);
  console.log(`${pose.id}: ${JSON.stringify(channelsOf(pose))} | heights mm: front ${y("contact-f")} rear ${y("contact-r")} foot ${y("stand-foot-left")}`);
}
const replaced = new Set(["stand-touchdown", "rear-tyre-rising", "rock-onto-stand", "stand-upright", ...authored.map((pose) => pose.id)]);
const at = asset.poses.findIndex((pose) => pose.id === "stand-touchdown");
const kept = asset.poses.filter((pose) => !replaced.has(pose.id));
const before = asset.poses.slice(0, at).filter((pose) => !replaced.has(pose.id)).length;
const reparked = (pose: Pose): Pose => (standX === undefined ? pose : pose.id === "parked-stopped" ? posed(pose.id, pose, c1, pose.contacts) : STANDING.includes(pose.id) ? ({ ...pose, root: { ...pose.root, angleDeg: c1.angle } } as Pose) : pose);
const poses = [...kept.slice(0, before), ...authored.map((pose) => structuredClone(pose)), ...kept.slice(before)].map(reparked);
if (standX !== undefined) console.log(`parked-stopped: ${JSON.stringify(c1)}`);
const t0 = Number(downS);
const t1 = Number(touchS);
const t2 = Number(parkedS);
const clip = asset.clips.find((candidate) => candidate.id === clipId)!;
const round = (t: number): number => Math.round(t * 1e6) / 1e6;
const step = (t2 - t1) / 6;
const lead = clip.keys.filter((key) => key.t < t0);
const keys = [
  ...lead,
  { t: t0, pose: "rolled-to-stop", ease: "in" },
  { t: round((t0 + t1) / 2), pose: "stand-swinging-down", ease: "out" },
  { t: t1, pose: "stand-touchdown", ease: "in" },
  { t: round(t1 + step), pose: "rear-tyre-leaving", ease: "smooth" },
  { t: round(t1 + 2 * step), pose: "rear-tyre-rising", ease: "smooth" },
  { t: round(t1 + 3 * step), pose: "rock-onto-stand", ease: "smooth" },
  { t: round(t1 + 4 * step), pose: "stand-nearing-upright", ease: "smooth" },
  { t: round(t1 + 5 * step), pose: "stand-settling", ease: "out" },
  { t: t2, pose: "parked-stopped", ease: "linear" },
  { t: clip.durationS, pose: "parked-stopped", ease: "linear" },
];
const old = clip.contacts.find((span) => span.anchor === "contact-r")!.toS;
const retime = (t: number): number => (t === old ? t1 : t);
const next = {
  ...clip,
  keys,
  contacts: clip.contacts.map((span) => ({ ...span, fromS: retime(span.fromS), toS: retime(span.toS) })),
  phases: clip.phases.map((phase) => (phase.id === "stand" ? { ...phase, fromS: t0, toS: t2 } : phase)),
  events: clip.events.map((event) => ({ ...event, t: retime(event.t) })),
};
console.log(JSON.stringify(keys));
console.log(JSON.stringify(next.contacts));
if (write) {
  if (readFileSync(path, "utf8") !== source) throw new Error("the document changed while it was authored: run again");
  const out = { ...document, asset: { ...asset, poses, clips: asset.clips.map((candidate) => (candidate.id === clipId ? next : candidate)) } };
  writeFileSync(path, JSON.stringify(out, null, 1) + source.slice(source.trimEnd().length));
  console.log(`written ${path}`);
}

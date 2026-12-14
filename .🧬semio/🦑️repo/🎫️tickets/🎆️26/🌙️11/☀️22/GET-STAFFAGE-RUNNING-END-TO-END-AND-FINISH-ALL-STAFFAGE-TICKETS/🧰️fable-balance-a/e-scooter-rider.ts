/** 🛴️ The hand re-key of the rider's clip `kick-start`, as a trial copy and never a write of the catalog: `bun e-scooter-rider.ts <catalog file> <out file>`.
 *
 * What was wrong, three things. The clip does not loop and its keys are `smooth`, so the last key has no slope: the scooter, still gaining 2.1 m/s² at 3.4 m/s, was stopped within the last 25 ms (47 kN at 3.2 s). The kicking foot came down at speed, so the spline carried it 0.2 mm under the road right after its contact began and the whole scooter was thrown up within one sample (108 N at 1.19 s). And the kicking leg was solved against the knee stop: straight at 1.175 to 1.2 s under the hip and again at 1.975 to 2 s behind the scooter, each a kink in thigh and shank (317 and 331 N at 1.975 and 2.025 s).
 *
 * What is keyed now, with the numbers of `MOTOR`, `HIP`, `LAND` and `SWING`: the motor still pulls with 2.1 m/s² from 2.2 s, eases off between `easeS` and `steadyS` and holds its speed from there; the rider's settling onto the deck, which took until 3.2 s, is done at `steadyS`, and the last key interval is `linear`, so the clip ends rolling at 11 km/h instead of stopping. The pelvis sinks `dropM` more while the foot is set down, so the knee keeps some flexion, and the standing leg is solved to keep its foot on the deck. The kicking foot comes down on a minimum-jerk path with a key `stepS` before the landing and keys `stepS` apart from there to the push-off (the leg sweeps fast under the rolling scooter, and with keys 25 ms apart the spline let the planted foot wander 0.7 mm), stands flat at its place while the heel is in contact and turns about its ball at that place until 1.9 s; one key `stepS` later the ball is still over its place, `aboveM` up, so that the lift does not pull the spline under the road before the push-off ends; from there to `untilS` thigh, shank and foot run on one cubic from the push-off to the swing, clear of the knee stop.
 * @see ./ik.ts — the placement tools */
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { bump, measure, minJerk, round } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { fold, hermite, keyOffsets, place, posed, sampledKey, state, type Offsets, type Posed } from "./ik.ts";
import { readBase, writeSpliced } from "./splice.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const ID = "kick-start";
const clip = asset.clips.find((c: any) => c.id === ID);
const was = base.doc.asset.clips.find((c: any) => c.id === ID);
const MOTOR = { fromS: 2.2, easeS: 2.95, steadyS: 3.15, settleFromS: 2.7 };
const HIP = { fromS: 1, toS: 1.4, dropM: 0.006 };
const LAND = { fromS: 1.05, onS: 1.15, heelOffS: 1.48, offS: 1.9, stepS: 0.0125, aboveM: 0.00015 };
const SWING = { untilS: 2.15 };
const LEG_L = ["thigh-l", "shank-l", "foot-l"];
const LEG_R = ["thigh-r", "shank-r", "foot-r"];
const oldAt = (t: number): Offsets => sampleClip(base.doc.asset, was, t).offsets as Offsets;
const keyAt = (t: number): any => clip.keys.find((key: any) => Math.abs(key.t - t) < 1e-9);
const between = Array.from({ length: Math.round((LAND.offS - LAND.onS) / 0.025) + 2 }, (_, k) => round(LAND.onS - LAND.stepS + k * 0.025));
clip.keys = [...clip.keys, ...between.map((t) => sampledKey(base.doc.asset, was, t))].sort((a: any, b: any) => a.t - b.t);
const stated = [...new Set<string>(was.keys.flatMap((key: any) => Object.keys(key.bones ?? {})))];
const rider = stated.filter((bone) => !["deck", "wheel-f", "wheel-r"].includes(bone));

const deckOf = (key: any): number => keyOffsets(asset, key).deck!.dx!;
const from = keyAt(MOTOR.fromS);
const pull = (2 * (deckOf(keyAt(MOTOR.fromS + 0.05)) - deckOf(from) - (deckOf(from) - deckOf(keyAt(MOTOR.fromS - 0.05))))) / 0.05 ** 2;
const perMetre = keyOffsets(asset, from)["wheel-r"]!.angleDeg! / deckOf(from);
let [x, v, clock] = [deckOf(from), (deckOf(from) - deckOf(keyAt(MOTOR.fromS - 0.05))) / 0.05, MOTOR.fromS];
const H = 1e-5;
const gain = (t: number): number => pull * (t < MOTOR.easeS ? 1 : 1 - minJerk((t - MOTOR.easeS) / (MOTOR.steadyS - MOTOR.easeS)));
for (const key of clip.keys) {
  if (key.t <= MOTOR.fromS) continue;
  for (; clock < key.t - H / 2; clock += H) {
    v += gain(clock + H / 2) * H;
    x += v * H;
  }
  key.bones.deck = { ...key.bones.deck, dx: round(x) };
  for (const wheel of ["wheel-f", "wheel-r"]) key.bones[wheel] = { ...key.bones[wheel], angleDeg: round(x * perMetre) };
  if (key.t > MOTOR.settleFromS) state(asset, key, oldAt(key.t >= MOTOR.steadyS ? clip.durationS : MOTOR.settleFromS + ((key.t - MOTOR.settleFromS) * (clip.durationS - MOTOR.settleFromS)) / (MOTOR.steadyS - MOTOR.settleFromS)), rider);
}
clip.keys[clip.keys.length - 2].ease = "linear";
console.log(`motor ${pull.toFixed(3)} m/s², ${perMetre.toFixed(4)}° of wheel per metre; the clip ends at ${x.toFixed(4)} m with ${v.toFixed(4)} m/s (${(v * 3.6).toFixed(1)} km/h)`);

const flat = posed(asset, keyOffsets(base.doc.asset, was.keys.find((key: any) => Math.abs(key.t - 1.25) < 1e-9)));
const stand = { heelX: flat.anchor("heel-r").x, ballX: flat.anchor("ball-r").x, footDeg: flat.angleDeg("foot-r") };
const start = posed(asset, oldAt(LAND.fromS));
let low = Number.POSITIVE_INFINITY;
for (const key of clip.keys) {
  const t = key.t;
  if (t <= HIP.fromS || t >= SWING.untilS) continue;
  const old = posed(asset, oldAt(t));
  let offsets = keyOffsets(asset, key);
  if (t < HIP.toS) {
    const dy = round(offsets["hip-lift"]!.dy! - HIP.dropM * bump((t - HIP.fromS) / (HIP.toS - HIP.fromS)));
    key.bones["hip-lift"] = { ...key.bones["hip-lift"], dy };
    offsets = { ...offsets, "hip-lift": { ...offsets["hip-lift"], dy } };
    offsets = place(asset, offsets, LEG_L, (body) => [body.anchor("heel-l").x - old.anchor("heel-l").x, body.anchor("heel-l").y - old.anchor("heel-l").y, (fold(body.angleDeg("foot-l") - old.angleDeg("foot-l")) * Math.PI) / 900], `left foot at ${t}`);
    state(asset, key, offsets, LEG_L);
  }
  if (t > LAND.offS + LAND.stepS + 1e-9) {
    const [a, b] = [keyAt(round(LAND.offS + LAND.stepS)), keyAt(LAND.offS)];
    const [c, d, e] = [SWING.untilS, SWING.untilS - 0.025, SWING.untilS + 0.025].map((time) => keyOffsets(base.doc.asset, was.keys.find((k: any) => Math.abs(k.t - time) < 1e-9)));
    for (const bone of LEG_R) {
      const [va, vb] = [keyOffsets(asset, a)[bone]!.angleDeg!, keyOffsets(asset, b)[bone]!.angleDeg!];
      offsets = { ...offsets, [bone]: { ...offsets[bone], angleDeg: round(hermite(t, LAND.offS + LAND.stepS, va, (va - vb) / LAND.stepS, SWING.untilS, c![bone]!.angleDeg!, (e![bone]!.angleDeg! - d![bone]!.angleDeg!) / 0.05)) } };
    }
    low = Math.min(low, posed(asset, offsets).anchor("ball-r").y, posed(asset, offsets).anchor("heel-r").y);
  } else if (t >= LAND.fromS) {
    const w = minJerk((t - LAND.fromS) / (LAND.onS - LAND.fromS));
    const residual = (body: Posed): number[] => {
      const [h, b] = [body.anchor("heel-r"), body.anchor("ball-r")];
      if (t < LAND.onS) return [h.x - (start.anchor("heel-r").x + (stand.heelX - start.anchor("heel-r").x) * w), h.y - start.anchor("heel-r").y * (1 - w), (fold(body.angleDeg("foot-r") - (start.angleDeg("foot-r") + fold(stand.footDeg - start.angleDeg("foot-r")) * w)) * Math.PI) / 900];
      if (t < LAND.heelOffS) return [h.x - stand.heelX, h.y, b.y];
      return [b.x - stand.ballX, b.y - (t > LAND.offS + 1e-9 ? LAND.aboveM : 0), (fold(body.angleDeg("foot-r") - old.angleDeg("foot-r")) * Math.PI) / 900];
    };
    offsets = place(asset, { ...offsets, "shank-r": { ...offsets["shank-r"], angleDeg: Math.min(offsets["shank-r"]!.angleDeg!, -8) } }, LEG_R, residual, `right foot at ${t}`);
    if (offsets["shank-r"]!.angleDeg! > -2) throw new Error(`the knee is straight at ${t}`);
  }
  state(asset, key, offsets, LEG_R);
}
console.log(`the kicking foot stands at heel ${(stand.heelX * 1000).toFixed(2)} mm, ball ${(stand.ballX * 1000).toFixed(2)} mm; lowest point of the foot between push-off and swing ${(low * 1000).toFixed(1)} mm`);
clip.description = {
  en: clip.description.en.replace("and the motor takes over;", "and the motor takes over and settles at 11 km/h;"),
  de: clip.description.de.replace("und der Motor übernimmt;", "und der Motor übernimmt und pendelt sich bei 11 km/h ein;"),
};
if (clip.description.en === was.description.en || clip.description.de === was.description.de) throw new Error("the description has no motor sentence");
const result = measure(asset, ID, ["thigh-r", "shank-r", "foot-r", "shank-l"]);
writeSpliced(base, asset, out, { clips: [ID] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);

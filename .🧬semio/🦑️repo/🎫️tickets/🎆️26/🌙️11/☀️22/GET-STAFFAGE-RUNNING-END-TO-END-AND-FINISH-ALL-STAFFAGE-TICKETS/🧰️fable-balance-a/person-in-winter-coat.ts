/** 🥾️ The hand re-key of the winter coat's clip `stamp-feet`, as a trial copy and never a write of the catalog: `bun person-in-winter-coat.ts <catalog file> <out file>` (the file it reads is the trial copy of `walker.ts` when the walk is re-keyed first).
 *
 * What was wrong: the boot was lifted with ease `out` and set down with ease `in`, so the leg started at full speed at 0.05 s and stopped from full speed at 0.65 s (and at 1.25 and 1.85 s for the left boot): a step in speed within one sample of the kinematics, 2.1 and 3.2 kN along the ground against the friction of one standing boot.
 *
 * What is keyed now, with the numbers of `LIFT`: every key is `smooth`. The boot leaves the ground at rest, rises on a minimum-jerk profile to the named pose (thigh 38°, shank −62°, foot 14°) in `upS`, and comes down faster than it rose (`downS`) on a minimum-jerk profile whose time is bent by `drive`, so the speed peaks late and the boot is braked in the last tenth of a second: set down hard, and at rest when the contact begins. Keys are `stepS` apart, and `edgeS` apart next to lift-off and touch-down so that the spline neither dips before the lift nor rebounds after the stamp. The standing leg stays straight as it was.
 * @see ../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts — the tools */
import { measure, minJerk, round } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";

import { readBase, writeSpliced } from "./splice.ts";

const [file, out] = process.argv.slice(2) as [string, string];
const base = readBase(file);
const asset = structuredClone(base.doc.asset);
const clip = asset.clips.find((c: any) => c.id === "stamp-feet");
const LIFT = { offS: 0.05, upS: 0.35, downS: 0.25, drive: Number(process.env.DRIVE ?? 1.25), stepS: 0.025, edgeS: 0.0125, halfS: 1.2, thighDeg: 38, shankDeg: -62, footDeg: 14 };
const topS = LIFT.offS + LIFT.upS;
const onS = topS + LIFT.downS;
const lift = (s: number): number => (s <= LIFT.offS || s >= onS ? 0 : s <= topS ? minJerk((s - LIFT.offS) / LIFT.upS) : 1 - minJerk(((s - topS) / LIFT.downS) ** LIFT.drive));
const times = new Set<number>([0, LIFT.offS, onS, onS + LIFT.offS]);
for (let k = 1; round(LIFT.offS + k * LIFT.stepS) < onS; k++) times.add(round(LIFT.offS + k * LIFT.stepS));
for (const t of [LIFT.offS + LIFT.edgeS, onS - LIFT.edgeS]) times.add(round(t));
const half = [...times].sort((a, b) => a - b);
const zero = { thigh: 0, shank: 0, foot: 0, toe: 0 };
const leg = (side: string, w: number) => Object.fromEntries(Object.entries(w === 0 ? zero : { thigh: LIFT.thighDeg * w, shank: LIFT.shankDeg * w, foot: LIFT.footDeg * w, toe: 0 }).map(([bone, deg]) => [`${bone}-${side}`, { angleDeg: round(deg, 4) }]));
const named: Record<string, string> = { r: "stamping-feet", l: "stamping-left" };
clip.keys = [
  ...(["r", "l"] as const).flatMap((side, i) => half.map((s) => ({ t: round(i * LIFT.halfS + s), pose: Math.abs(s - topS) < 1e-9 ? named[side]! : "hands-in-pockets", ease: "smooth", bones: { ...leg("l", side === "l" ? lift(s) : 0), ...leg("r", side === "r" ? lift(s) : 0) } }))),
  { t: clip.durationS, pose: "hands-in-pockets", ease: "smooth", bones: { ...leg("l", 0), ...leg("r", 0) } },
];
clip.description = {
  en: "Waiting in the frost with the hands in the pockets and stamping right, then left, to bring warmth back into the feet: each boot leaves the ground for 0.6 s, is lifted in 0.35 s and driven down in 0.25 s, fastest just above the ground and set down hard.",
  de: "Warten im Frost mit den Händen in den Taschen und abwechselnd rechts, dann links aufstampfen, damit die Füße wieder warm werden: jeder Stiefel verlässt den Boden für 0,6 s, wird in 0,35 s gehoben und in 0,25 s nach unten getrieben, am schnellsten knapp über dem Boden, und kräftig aufgesetzt.",
};
const result = measure(asset, "stamp-feet", ["thigh-r", "shank-r", "foot-r", "thigh-l"]);
writeSpliced(base, asset, out, { clips: ["stamp-feet"] });
console.log(`trial copy ${out}: ${result.above} times above on the grids 9, 17, 33 and fine`);

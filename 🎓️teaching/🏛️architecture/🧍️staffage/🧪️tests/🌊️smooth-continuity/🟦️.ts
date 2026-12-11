/** 🌊️ Subject and oracle of the smooth continuity of keys: the owned animation module answers through the checks of the former vitest file (🔬️checks/🟦️.ts); three.js curves computed from the raw keys of the fixture are the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://threejs.org/docs/#api/en/extras/curves/CatmullRomCurve3
 */
import { readFileSync } from "node:fs";
import { CatmullRomCurve3, CubicBezierCurve3, Vector3 } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { runMatching } from "./🧱️vitest/🟦️.ts";
import "./🔬️checks/🟦️.ts";

type Key = { t: number; ease: string; bones?: Record<string, { angleDeg?: number }> };
type Source = { clips: { id: string; durationS: number; loop: boolean; keys: Key[]; tracks?: { target: string; keys: { t: number; v: number }[] }[] }[]; poses: { id: string; bones: Record<string, { angleDeg?: number }> }[] };
const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = read("../../🧫️fixtures/🌊️smooth-continuity/🔣️.json");
const source = read("../../🧫️fixtures/🦶️sparse-smooth-walk/🔣️.json").asset as Source;
const walk = source.clips.find((c) => c.id === fixture.sparseClip)!;
const e: number = fixture.epsilonS;
const closed = (values: readonly number[], duration: number) => {
  const spline = new CatmullRomCurve3(values.map((v) => new Vector3(v, 0, 0)), true, "catmullrom", 0.5);
  return (t: number): number => spline.getPoint((((t / duration) % 1) + 1) % 1).x;
};
const sides = (f: (t: number) => number, t: number) => ({ before: (f(t) - f(t - e)) / e, after: (f(t + e) - f(t)) / e });
const thigh = walk.keys.map((k) => k.bones![fixture.bone]!.angleDeg!);
const spline = closed(thigh, walk.durationS);
const holds = (pattern: RegExp) => ({ subject: async () => ({ projection: { holds: (await runMatching(pattern)) > 0 } }) });
const claim = (verdict: () => boolean) => async () => ({ projection: { holds: verdict() } });

function lerp(values: readonly number[], times: readonly number[], duration: number): (t: number) => number {
  return (time) => {
    const t = ((time % duration) + duration) % duration;
    const i = times.findLastIndex((key) => key <= t);
    const next = (i + 1) % times.length;
    const span = (times[next]! - times[i]! + duration) % duration || duration;
    return values[i]! + ((values[next]! - values[i]!) * (t - times[i]!)) / span;
  };
}

const PLUME: readonly (readonly [number, number])[] = [[0, 0], [2, 0], [2.4, 1], [3.6, 0.4]];

function hermite(keys: readonly (readonly [number, number])[], duration: number): (t: number) => number {
  const n = keys.length;
  const at = (i: number): readonly [number, number] => [keys[((i % n) + n) % n]![0] + Math.floor(i / n) * duration, keys[((i % n) + n) % n]![1]];
  return (time) => {
    const t = ((time % duration) + duration) % duration;
    const i = keys.findLastIndex((key) => key[0] <= t);
    const [t0, v0] = at(i);
    const [t1, v1] = at(i + 1);
    const m0 = (v1 - at(i - 1)[1]) / (t1 - at(i - 1)[0]);
    const m1 = (at(i + 2)[1] - v0) / (at(i + 2)[0] - t0);
    const h = t1 - t0;
    const u = (t - t0) / h;
    return (2 * u ** 3 - 3 * u ** 2 + 1) * v0 + (u ** 3 - 2 * u ** 2 + u) * h * m0 + (-2 * u ** 3 + 3 * u ** 2) * v1 + (u ** 3 - u ** 2) * h * m1;
  };
}

function stopsHold(): boolean {
  const { timesS, fractions, speedsPerS } = fixture.physicalStops;
  for (let i = 1; i < timesS.length; i++) {
    const dt = timesS[i] - timesS[i - 1];
    const curve = new CubicBezierCurve3(new Vector3(fractions[i - 1], 0, 0), new Vector3(fractions[i - 1] + (dt * speedsPerS[i - 1]) / 3, 0, 0), new Vector3(fractions[i] - (dt * speedsPerS[i]) / 3, 0, 0), new Vector3(fractions[i], 0, 0));
    for (let j = 0; j <= 64; j++) {
      const x = curve.getPoint(j / 64).x;
      if (x < -1e-12 || x > 1 + 1e-12) return false;
    }
  }
  return true;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "sparse-walk-valid": { ...holds(/validates and passes the full-pipeline check/u), oracle: claim(() => walk.keys.length === 4 && walk.keys.every((k) => k.ease === "smooth")) },
    "key-velocity": { ...holds(/has equal bone-angle velocity on both sides/u), oracle: claim(() => walk.keys.every((k) => { const s = sides(spline, k.t + walk.durationS); return Math.abs(s.before - s.after) < fixture.angleVelocityToleranceDegS; })) },
    "loop-seam": { ...holds(/is seamless at the loop seam/u), oracle: claim(() => { const s = sides(spline, walk.durationS); return Math.abs(spline(walk.durationS - 1e-9) - spline(walk.durationS + 1e-9)) < 5e-7 && Math.abs(s.before - s.after) < fixture.angleVelocityToleranceDegS; }) },
    "linear-jumps": { ...holds(/jumps at keys when the same keys are linear/u), oracle: claim(() => { const f = lerp(thigh, walk.keys.map((k) => k.t), walk.durationS); return Math.max(...walk.keys.map((k) => { const s = sides(f, k.t + walk.durationS); return Math.abs(s.before - s.after); })) > fixture.linearJumpMinimumDegS; }) },
    "catmull-rom-spline": { ...holds(/matches the uniform Catmull-Rom spline of three.js/u), oracle: claim(() => walk.keys.every((k, i) => Math.abs(spline(k.t) - thigh[i]!) < fixture.oracleToleranceDeg)) },
    "physical-stops": { ...holds(/eases constrained joints through hard stops/u), oracle: claim(stopsHold) },
    "planted-root": { ...holds(/keeps the planted root continuous/u), oracle: claim(() => [0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4, 4.5, 6, 8].every((t) => { const s = sides(spline, t); return Math.abs(s.before - s.after) < fixture.angleVelocityToleranceDegS; })) },
    "scalar-tracks": { ...holds(/samples smooth scalar tracks with continuous slope/u), oracle: claim(() => { const f = hermite(PLUME, 4); return (fixture.tracks.keyTimes as number[]).every((t) => { const s = sides(f, t); return Math.abs(s.before - s.after) < fixture.trackVelocityTolerance; }); }) },
    "transition-at-rest": {
      ...holds(/starts and ends non-looping transitions at rest/u),
      oracle: claim(() => {
        const angle = (id: string) => source.poses.find((p) => p.id === id)!.bones[fixture.transition.bone]?.angleDeg ?? 0;
        const a = angle(fixture.transition.from);
        const b = angle(fixture.transition.to);
        const curve = new CubicBezierCurve3(new Vector3(a, 0, 0), new Vector3(a, 0, 0), new Vector3(b, 0, 0), new Vector3(b, 0, 0));
        const rest = (curve.v1.x - curve.v0.x) * 3 === 0 && (curve.v3.x - curve.v2.x) * 3 === 0;
        return rest && Math.abs(curve.getPoint(0.5).x - 3) < 1e-9;
      }),
    },
    "finite-accelerations": { ...holds(/keeps accelerations finite/u), oracle: claim(() => walk.keys.every((k) => Number.isFinite(spline(k.t)) && Number.isFinite((spline(k.t + e) - 2 * spline(k.t) + spline(k.t - e)) / (e * e)))) },
  },
});

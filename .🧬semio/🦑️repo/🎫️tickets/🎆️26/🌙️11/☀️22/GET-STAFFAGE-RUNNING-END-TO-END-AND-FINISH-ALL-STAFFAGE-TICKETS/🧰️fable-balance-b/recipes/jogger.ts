/** 🏃️ `stretch` of the jogger: the right foot left the floor over its toes while its contacts had ended (1.5 s), keyed from three key sets laid over each other (1/12 s, 0.1 s and 2/11 s): the right thigh swung 8° forward and snapped 15° back within 0.1 s at 1.7 s, and wiggled the same way before the foot came down at 8 s; the standing foot could not hold the swing (up to 1.2 kN). The right leg (thigh, shank, foot, toes) now leaves its standing pose from rest at 1.5 s on one cubic to where the old path is at 2.25 s (value and speed), and comes down the same way from 7.25 s to rest in the standing pose at 8 s, the foot turned toes-up by up to 10° and 12° on the way (`16u²(1 − u)²`) so its ball clears the floor; the keys off the 1/12 s grid inside the two windows are gone, every other joint is the old path at the grid keys.
 * @see ../lab.ts — the bench */
import type { Bench } from "../lab.ts";

const LEG = ["thigh-r", "shank-r", "foot-r", "toe-r"] as const;
const CHANNELS = ["angleDeg", "abductionDeg", "twistDeg"] as const;

export default ({ clip, was, key }: Bench): void => {
  const speed = (t: number, bone: string, channel: (typeof CHANNELS)[number]): number => (was(t + 1e-3)[bone]![channel] - was(t - 1e-3)[bone]![channel]) / 2e-3;
  const cubic = (va: number, ma: number, vb: number, mb: number, dt: number, u: number): number => (2 * u ** 3 - 3 * u ** 2 + 1) * va + (u ** 3 - 2 * u ** 2 + u) * dt * ma + (-2 * u ** 3 + 3 * u ** 2) * vb + (u ** 3 - u ** 2) * dt * mb;
  const windows = [
    { from: 1.5, to: 2.25, restAt: "from", toesUp: 10 },
    { from: 7.25, to: 8, restAt: "to", toesUp: 12 },
  ] as const;
  const onGrid = (t: number): boolean => Math.abs(t * 12 - Math.round(t * 12)) < 1e-3;
  clip.keys = clip.keys.flatMap((k: any) => {
    const w = windows.find((x) => k.t > x.from + 1e-6 && k.t < x.to - 1e-6);
    if (w === undefined) return [k];
    if (!onGrid(k.t)) return [];
    const offsets = structuredClone(was(k.t));
    const [a, b] = [was(w.from), was(w.to)];
    for (const bone of LEG) for (const channel of CHANNELS) offsets[bone]![channel] = cubic(a[bone]![channel], w.restAt === "from" ? 0 : speed(w.from, bone, channel), b[bone]![channel], w.restAt === "to" ? 0 : speed(w.to, bone, channel), w.to - w.from, (k.t - w.from) / (w.to - w.from));
    const u = (k.t - w.from) / (w.to - w.from);
    offsets["foot-r"]!.angleDeg += w.toesUp * 16 * u * u * (1 - u) * (1 - u);
    return [key(k.t, k.pose, offsets)];
  });
};

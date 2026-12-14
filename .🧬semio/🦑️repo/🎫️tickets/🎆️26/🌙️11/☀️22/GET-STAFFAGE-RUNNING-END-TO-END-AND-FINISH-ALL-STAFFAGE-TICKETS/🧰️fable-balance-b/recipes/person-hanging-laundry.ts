/** 🧺️ `hang-shirt` of the person hanging laundry: the way back to the basket (5.6 to 7 s) left the held pegging pose at full speed, a step of the trunk's speed at the key of 5.6 s. The same path is run on the clock `g(s) = 3s² − 3s³ + s⁴` (rest at 5.6 s, the old speed and no acceleration at 7 s, where the loop goes on into the lift), stated at the same key times.
 * @see ../lab.ts — the bench */
import type { Bench } from "../lab.ts";

export default ({ clip, was, key }: Bench): void => {
  const [from, to] = [5.6, 7];
  const clock = (t: number): number => {
    const s = (t - from) / (to - from);
    return from + (to - from) * (3 * s * s - 3 * s ** 3 + s ** 4);
  };
  clip.keys = clip.keys.map((k: any) => (k.t > from && k.t < to ? key(k.t, k.pose, was(clock(k.t))) : k));
};

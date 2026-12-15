/** 🎛️ The controls the fixes of this lane steer with: feet that move against the body (so the body moves over planted feet, or a swinging foot runs ahead or behind), and joint channels that are added to, with every limb solved back onto its foot afterwards.
 * @see ./steer.ts — `steer`, `Control`
 * @see ./kit.ts — `hold`, `limbOf` */
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Limb } from "../🧰️fable-balance-moment/body.ts";
import { type State, hold } from "./kit.ts";
import type { Control } from "./steer.ts";

type Extra = { readonly limit?: number; readonly window?: readonly (readonly [number, number])[] };

/** 🦿️ The controls over a set of limbs. `move` shifts the feet of the limbs `which` (all when `null`) by `sign` times the value along an axis of the root frame (0 ahead, 1 up, 2 left): with `sign` -1 on every limb the body moves by the value over its feet. `channel` adds the value to a joint channel. `after` solves every limb onto its foot (only the limbs and times `when` accepts) and returns the largest miss in metres: pass it to the plan. */
export function controlsOf(asset: Asset, limbs: readonly Limb[], when: (limb: number, timeS: number) => boolean = () => true): { move: (name: string, which: readonly number[] | null, axis: 0 | 1 | 2, sign: number, weight: number, smooth: number, extra?: Extra) => Control; channel: (bone: string, channel: "angleDeg" | "abductionDeg" | "twistDeg" | "dx" | "dy" | "dz", weight: number, smooth: number, extra?: Extra) => Control; after: (state: State, base: State) => number } {
  const shifts = new WeakMap<State, [number, number, number][]>();
  const of = (state: State): [number, number, number][] => {
    let shift = shifts.get(state);
    if (shift === undefined) { shift = limbs.map(() => [0, 0, 0]); shifts.set(state, shift); }
    return shift;
  };
  return {
    move: (name, which, axis, sign, weight, smooth, extra = {}) => ({ name, weight, smooth, ...extra, apply: (state, value) => { const shift = of(state); (which ?? limbs.map((_, index) => index)).forEach((index) => (shift[index]![axis] += sign * value)); } }),
    channel: (bone, channel, weight, smooth, extra = {}) => ({ name: `${bone}:${channel}`, weight, smooth, ...extra, apply: (state, value) => { state.offsets[bone]![channel] += value; } }),
    after: (state, base) => { const shift = of(state); return limbs.reduce((miss, limb, index) => (when(index, state.t) ? Math.max(miss, hold(asset, [limb], base, state.offsets, shift[index]!)) : miss), 0); },
  };
}

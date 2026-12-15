/** 🪶️ Smooths keyed joint channels over time without flattening the motion: a five-key least-squares cubic (Savitzky–Golay, weights -3, 12, 17, 12, -3 over 35) leaves every cubic run of keys as it is and pulls a key that jumps out of line (a limb solver that changed branch for one key) back between its neighbours; the kink such a key puts into the accelerations is what the moment rule sees.
 * @see https://doi.org/10.1021/ac60214a047 — Savitzky, Golay: smoothing by simplified least squares
 * @see ./kit.ts — `fresh` */
import type { Asset, Clip, ClipKey } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { fresh } from "./kit.ts";

const WEIGHTS = [-3, 12, 17, 12, -3].map((weight) => weight / 35);

/** 🧹️ Smooths the channels of `bones` that every key of the clip carries, `passes` times, between the key times `from` and `to` (the whole clip when absent); a looping clip is smoothed around its seam (its closing key follows its first key), another clip keeps its two first and two last keys. Returns the clip, which replaces the clip of the asset, and the largest change per channel. */
export function smoothKeys(asset: Asset, clip: Clip, bones: readonly string[], passes: number, from = -Infinity, to = Infinity): { clip: Clip; changed: Record<string, number> } {
  const closing = clip.loop && Math.abs(clip.keys[clip.keys.length - 1]!.t - clip.durationS) < 1e-9;
  const count = closing ? clip.keys.length - 1 : clip.keys.length;
  const keys = clip.keys.map((key) => ({ ...key, bones: Object.fromEntries(Object.entries(key.bones ?? {}).map(([id, offset]) => [id, { ...offset }])) })) as (ClipKey & { bones: Record<string, Record<string, number>> })[];
  const changed: Record<string, number> = {};
  for (const bone of bones)
    for (const channel of ["angleDeg", "abductionDeg", "twistDeg", "dx", "dy", "dz"]) {
      if (!keys.every((key) => key.bones[bone]?.[channel] !== undefined)) continue;
      const first = keys.slice(0, count).map((key) => key.bones[bone]![channel]!);
      let values = first;
      for (let pass = 0; pass < passes; pass++)
        values = values.map((value, index) => {
          if (keys[index]!.t < from - 1e-9 || keys[index]!.t > to + 1e-9 || (!clip.loop && (index < 2 || index > count - 3))) return value;
          return WEIGHTS.reduce((sum, weight, tap) => sum + weight * values[(((index + tap - 2) % count) + count) % count]!, 0);
        });
      const digits = channel.endsWith("Deg") ? 4 : 5;
      values.forEach((value, index) => (keys[index]!.bones[bone]![channel] = Number(value.toFixed(digits))));
      if (closing) keys[count]!.bones[bone]![channel] = keys[count]!.bones[bone]![channel]! - first[0]! + keys[0]!.bones[bone]![channel]!;
      changed[`${bone}:${channel}`] = values.reduce((most, value, index) => Math.max(most, Math.abs(value - first[index]!)), 0);
    }
  return { clip: fresh(asset, clip, { keys }), changed };
}

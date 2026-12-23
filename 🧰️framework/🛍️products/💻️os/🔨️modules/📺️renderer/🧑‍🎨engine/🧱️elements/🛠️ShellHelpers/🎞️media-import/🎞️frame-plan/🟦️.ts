/** 🎯️ Which frames of a video an import keeps: every `stride`-th one, a finer step when that would leave a reconstruction
 * too few (a clip shorter than the minimum keeps every frame), or — above the limit — the limit's worth spread evenly from
 * the first to the last frame.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | media-import}; corpus: {@link ./🧪️tests/🔣️.json}.
 */

/** 🧮️ The fewest frames an import takes from a clip that has them, so that a reconstruction has views to match. */
export const MINIMUM_CLIP_FRAMES_V1 = 24;

/** 🎯️ Ascending frame indexes to keep; `spread` when the limit replaced the stride, which would have kept `eligible`. */
export type FramePlanV1 = { readonly indexes: readonly number[]; readonly eligible: number; readonly spread: boolean };

/** 🎯️ Plans `count` frames under `stride` (`0` = every frame), `maximum` (`0` = unlimited) and `minimum` (`0` = none). */
export function planFramesV1(count: number, stride: number, maximum: number, minimum: number = MINIMUM_CLIP_FRAMES_V1): FramePlanV1 {
  const floor = maximum > 0 ? Math.min(minimum, maximum) : minimum;
  const requested = Math.max(1, Math.floor(stride) || 1);
  const step = floor > 0 ? Math.max(1, Math.min(requested, Math.floor(count / floor))) : requested;
  const eligible = Math.ceil(Math.max(0, count) / step);
  if (maximum <= 0 || eligible <= maximum) return { indexes: Array.from({ length: eligible }, (_, index) => index * step), eligible, spread: false };
  return { indexes: Array.from({ length: maximum }, (_, index) => (maximum === 1 ? 0 : Math.round((index * (count - 1)) / (maximum - 1)))), eligible, spread: true };
}

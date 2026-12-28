/** 🎚️ Export tessellation presets; explicit solid segment counts always take precedence.
 * @see ./🧬️schema/🔣️.json */
import type { Quality } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

export type ModelGeometryQuality = "authored" | "fine";

/** 🔺️ Refines adaptive circles while keeping the authored minimum and roundness rule. */
export function exportQuality(quality: Quality, preset: ModelGeometryQuality = "authored"): Quality {
  if (preset === "authored") return quality;
  if (preset !== "fine") throw new RangeError("Unknown model geometry quality");
  return { ...quality, chordM: quality.chordM / 4, maxSegments: Math.min(128, quality.maxSegments * 2) };
}

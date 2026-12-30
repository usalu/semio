/** 🧬️ Variants of an asset: a derived asset (a plant in one stage of its year) prints under the suitability of the asset it was derived from, so a change of season never measures print again and never loses the drawing.
 *
 * What a variant adds is proven printable where it is authored: the season check holds every part against the print minimum of its scale.
 *
 * @see ../🟦️.ts — `resolveRepresentation`
 * @see ../../🍂️season/🩺️check/🟦️.ts — the print minimum of seasonal parts
 */
import type { Asset } from "../../../🧬️schema/🟦️.ts";

const ORIGINS = new WeakMap<Asset, Asset>();

/** 🔗️ Records that `variant` was derived from `origin`, and returns the variant. */
export function derived(variant: Asset, origin: Asset): Asset {
  if (variant !== origin) ORIGINS.set(variant, originOf(origin));
  return variant;
}

/** 🌱️ The authored asset a variant was derived from, or the asset itself. */
export const originOf = (asset: Asset): Asset => ORIGINS.get(asset) ?? asset;

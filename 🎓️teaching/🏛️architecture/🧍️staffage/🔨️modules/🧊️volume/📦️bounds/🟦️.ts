/** 📦️ The axis-aligned bounds of the solids of a volume list at rest: the posed envelope the style contract compares between a styled body and the realistic one.
 *
 * The solids are tessellated by the neutral kernel at the quality of the denominator and carried by the rest placement of their bones (weighted solids stay where their bind matrix puts them, which at rest is the world), exactly as the axonometric depiction poses them at rest; ground solids are left out as the ground line is in the planar views.
 * The frame is the neutral one (right-handed, +Y up, +Z ahead, +X left, metres); {@link WORLD_AXES} names its axes the way the planar views do.
 *
 * @see ../🧊️solids/🟦️.ts — `solidOf`
 * @see ../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🧱️solid/🟦️.ts — `tessellateSolid`
 */
import type { Asset } from "../../../🧬️schema/🟦️.ts";
import { restWorldMatrices, tessellateSolid, transformPoint, type M4 } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { skeletonOf } from "../🦴️skeleton/🟦️.ts";
import { type ListSolid, solidOf } from "../🧊️solids/🟦️.ts";

/** 🧭️ The three axes of the neutral frame by their name in the world frame of the planar views: index 0 is `left` (neutral X), 1 `up` (Y), 2 `ahead` (Z). */
export const WORLD_AXES = ["left", "up", "ahead"] as const;

/** 📦️ The bounds `min` and `max` per axis of {@link WORLD_AXES}. */
export type Bounds3 = { readonly min: readonly [number, number, number]; readonly max: readonly [number, number, number] };

const IDENTITY: M4 = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** 📐️ The bounds of the solids at rest on the rig of `asset` at the scale `denominator`; `null` for no solid outside the ground. */
export function restBounds(asset: Asset, solids: readonly ListSolid[], denominator: number): Bounds3 | null {
  const world = restWorldMatrices(skeletonOf(asset));
  const quality = { chordM: Math.min(0.05, Math.max(0.0005, (0.04 * denominator) / 1000)), minSegments: 12, maxSegments: 64 };
  const min: [number, number, number] = [Infinity, Infinity, Infinity];
  const max: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const solid of solids) {
    if (solid.role === "ground") continue;
    const weighted = (solid.weights ?? []).some((w) => w.weight > 0);
    const geometry = tessellateSolid(solidOf(solid, "m"), quality, weighted ? world.get(solid.bone)! : IDENTITY);
    const matrix = weighted ? IDENTITY : world.get(solid.bone)!;
    for (let i = 0; i < geometry.positions.length; i += 3) {
      const p = transformPoint(matrix, [geometry.positions[i]!, geometry.positions[i + 1]!, geometry.positions[i + 2]!]);
      for (let a = 0; a < 3; a++) {
        min[a] = Math.min(min[a]!, p[a]!);
        max[a] = Math.max(max[a]!, p[a]!);
      }
    }
  }
  return Number.isFinite(min[0]) ? { min, max } : null;
}

/** ⚖️ The relative deviation of every axis: the larger distance of the two faces of `styled` from those of `realistic`, divided by the realistic extent of the axis (zero for a flat realistic axis that agrees, infinite for one that does not). */
export function boundsDeviation(styled: Bounds3, realistic: Bounds3): readonly [number, number, number] {
  const of = (a: number): number => {
    const extent = realistic.max[a]! - realistic.min[a]!;
    const gap = Math.max(Math.abs(styled.min[a]! - realistic.min[a]!), Math.abs(styled.max[a]! - realistic.max[a]!));
    return extent > 0 ? gap / extent : gap === 0 ? 0 : Infinity;
  };
  return [of(0), of(1), of(2)];
}

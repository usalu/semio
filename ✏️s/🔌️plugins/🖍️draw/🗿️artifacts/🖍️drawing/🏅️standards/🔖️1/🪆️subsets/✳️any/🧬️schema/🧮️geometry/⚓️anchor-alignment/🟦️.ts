/** ⚓️ Averaging and aligning selected anchors: how far each one moves, its handles with it; twin of the Rust module. */

export type Point = readonly [number, number];
export type Axes = "x" | "y" | "both";
export type Target = "average" | "lowest" | "highest";

/** ⚓️ The move of every anchor so that the chosen coordinates agree at the target; nothing moves with fewer than two anchors. */
export function anchorMoves(anchors: readonly Point[], axes: Axes, target: Target): readonly Point[] {
  const goal = (axis: 0 | 1): number => {
    const values = anchors.map((anchor) => anchor[axis]);
    if (target === "lowest") return Math.min(...values);
    if (target === "highest") return Math.max(...values);
    return values.reduce((sum, value) => sum + value, 0) / values.length;
  };
  const x = axes === "y" || anchors.length < 2 ? null : goal(0);
  const y = axes === "x" || anchors.length < 2 ? null : goal(1);
  return anchors.map((anchor) => [x === null ? 0 : x - anchor[0], y === null ? 0 : y - anchor[1]]);
}

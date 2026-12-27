/** ⚓️ Averaging, aligning and distributing selected anchors: how far each one moves, its handles with it; twin of the Rust module. */

export type Point = readonly [number, number];
export type Axes = "x" | "y" | "both";
export type Target = "average" | "lowest" | "highest" | "spread";

/** ↔️ Each value's place when all of them are spaced evenly between the lowest and the highest, in their present order. */
function spread(values: readonly number[]): readonly number[] {
  const order = values.map((_, index) => index).sort((a, b) => values[a]! - values[b]!);
  const step = (values[order.at(-1)!]! - values[order[0]!]!) / (values.length - 1);
  const places = [...values];
  order.forEach((index, rank) => { places[index] = values[order[0]!]! + rank * step; });
  return places;
}

/** ⚓️ The move of every anchor so that the chosen coordinates agree at the target, or are spaced evenly; nothing moves with fewer than two anchors, and spreading needs three. */
export function anchorMoves(anchors: readonly Point[], axes: Axes, target: Target): readonly Point[] {
  if (target === "spread") {
    if (anchors.length < 3) return anchors.map(() => [0, 0]);
    const x = axes === "y" ? null : spread(anchors.map((anchor) => anchor[0]));
    const y = axes === "x" ? null : spread(anchors.map((anchor) => anchor[1]));
    return anchors.map((anchor, index) => [x === null ? 0 : x[index]! - anchor[0], y === null ? 0 : y[index]! - anchor[1]]);
  }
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

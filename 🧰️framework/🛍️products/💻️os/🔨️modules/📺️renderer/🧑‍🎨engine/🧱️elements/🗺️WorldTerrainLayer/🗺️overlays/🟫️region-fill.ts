/** 🟫️ The translucent fill of a region: the drawn terrain triangles inside its rings, split further where the outline crosses them. */

export type TerrainLocalRing = readonly (readonly [number, number])[];

const SUBDIVISIONS = 3;

/** 🎯️ Even-odd containment over all rings, so inner rings are holes. */
export function terrainPointInRings(x: number, y: number, rings: readonly TerrainLocalRing[]): boolean {
  let inside = false;
  for (const ring of rings) {
    for (let at = 0, before = ring.length - 1; at < ring.length; before = at, at += 1) {
      const [ax, ay] = ring[at]!;
      const [bx, by] = ring[before]!;
      if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) inside = !inside;
    }
  }
  return inside;
}

/** 🧩️ Flat triangle positions, lifted by `lift`, of the surface given by `positions` and `indices` that lies inside `rings`. */
export function terrainRegionFill(positions: ArrayLike<number>, indices: ArrayLike<number>, rings: readonly TerrainLocalRing[], lift: number): number[] {
  const corners = rings.flat();
  const xs = corners.map(([x]) => x);
  const ys = corners.map(([, y]) => y);
  const [west, east, south, north] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const fill: number[] = [];
  type Corner = readonly [number, number, number];
  const middle = (a: Corner, b: Corner): Corner => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
  const visit = (a: Corner, b: Corner, c: Corner, depth: number): void => {
    const [left, right] = [Math.min(a[0], b[0], c[0]), Math.max(a[0], b[0], c[0])];
    const [bottom, top] = [Math.min(a[1], b[1], c[1]), Math.max(a[1], b[1], c[1])];
    if (right < west || left > east || top < south || bottom > north) return;
    const inside = [a, b, c].filter(([x, y]) => terrainPointInRings(x, y, rings)).length;
    const cornered = corners.some(([x, y]) => x > left && x < right && y > bottom && y < top);
    if (depth < SUBDIVISIONS && ((inside > 0 && inside < 3) || cornered)) {
      const [ab, bc, ca] = [middle(a, b), middle(b, c), middle(c, a)];
      visit(a, ab, ca, depth + 1);
      visit(ab, b, bc, depth + 1);
      visit(ca, bc, c, depth + 1);
      visit(ab, bc, ca, depth + 1);
    } else if (terrainPointInRings((a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3, rings)) {
      for (const [x, y, z] of [a, b, c]) fill.push(x, y, z + lift);
    }
  };
  const corner = (index: number): Corner => [positions[3 * index]!, positions[3 * index + 1]!, positions[3 * index + 2]!];
  if (corners.length >= 3) for (let at = 0; at + 2 < indices.length; at += 3) visit(corner(indices[at]!), corner(indices[at + 1]!), corner(indices[at + 2]!), 0);
  return fill;
}

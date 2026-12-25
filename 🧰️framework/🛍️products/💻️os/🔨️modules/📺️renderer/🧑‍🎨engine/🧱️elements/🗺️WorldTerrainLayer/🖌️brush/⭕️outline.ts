/** ⭕️ Brush footprint ring draped on the rendered grid triangles, identical to the native terrain kernel.
 * An edit changes the samples closer than `radius + 1` sample spacings to its anchor, so the ring has that radius. */
export type TerrainOutlinePoint = readonly [number, number, number];

const TOLERANCE = 1e-11;
const drawnFaces = new WeakMap<ArrayLike<number>, ReadonlySet<number>>();

/** 🔺️ The drawn cell halves of one mesh, `2 * north-west vertex + half`, collected once while the pointer moves over it. */
function facesOf(indices: ArrayLike<number>): ReadonlySet<number> {
  let faces = drawnFaces.get(indices);
  if (!faces) {
    const halves = new Set<number>();
    for (let at = 0; at < indices.length; at += 3) halves.add(indices[at + 2] === indices[at]! + 1 ? 2 * indices[at]! : 2 * indices[at]! - 1);
    drawnFaces.set(indices, faces = halves);
  }
  return faces;
}

/** 🖌️ Open polylines around a `[column from west, row from south]` sample; the ring breaks where no triangle of `indices` supports it.
 * `positions` hold one vertex per sample in north-first row order. */
export function terrainBrushOutline(
  positions: ArrayLike<number>,
  indices: ArrayLike<number>,
  [width, height]: readonly [number, number],
  [column, row]: readonly [number, number],
  radius: number,
): TerrainOutlinePoint[][] {
  const faces = facesOf(indices);
  const cells = (value: number, extent: number): number[] => {
    const index = (at: number): number => Math.min(extent - 2, Math.max(0, Math.floor(at)));
    return [...new Set([index(value - TOLERANCE), index(value + TOLERANCE)])];
  };
  const drape = (x: number, y: number): TerrainOutlinePoint | undefined => {
    if (x < -TOLERANCE || x > width - 1 + TOLERANCE || y < -TOLERANCE || y > height - 1 + TOLERANCE) return undefined;
    for (const cellRow of cells(y, height)) {
      for (const cellColumn of cells(x, width)) {
        const first = cellRow * width + cellColumn;
        const u = x - cellColumn;
        const v = y - cellRow;
        const halves = [
          { vertices: [first, first + width, first + 1], weights: [1 - u - v, v, u] },
          { vertices: [first + 1, first + width, first + width + 1], weights: [1 - v, 1 - u, u + v - 1] },
        ];
        for (const [half, { vertices, weights }] of halves.entries()) {
          if (!faces.has(2 * first + half) || weights.some((weight) => weight < -TOLERANCE)) continue;
          return [0, 1, 2].map((axis) => vertices.reduce((sum, vertex, corner) => sum + positions[vertex * 3 + axis]! * weights[corner]!, 0)) as unknown as TerrainOutlinePoint;
        }
      }
    }
    return undefined;
  };
  const reach = radius + 1;
  const steps = Math.min(720, Math.max(64, Math.ceil(2 * Math.PI * reach * 4)));
  const lines: TerrainOutlinePoint[][] = [[]];
  for (let step = 0; step <= steps; step += 1) {
    const angle = (2 * Math.PI * step) / steps;
    const point = drape(column + reach * Math.cos(angle), height - 1 - row + reach * Math.sin(angle));
    const line = lines[lines.length - 1]!;
    if (point) line.push(point);
    else if (line.length > 0) lines.push([]);
  }
  return lines.filter((line) => line.length > 1);
}

/** ↕️ Height the ring is raised above the surface so depth testing keeps it visible: a twentieth of one cell, in metres. */
export function terrainBrushOutlineLift(positions: ArrayLike<number>): number {
  return Math.min(20, Math.max(0.05, Math.abs(positions[3]! - positions[0]!) * 0.05));
}

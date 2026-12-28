/** 🌘️ Cast shadows of a grid tile's relief: which vertices a ray towards the sun leaves freely, computed in slices of rows. Heights are taken true, as for the hillshade. */
import type { TerrainSun } from "../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🎨️display/🟦️.ts";

export const TERRAIN_SHADOW_FACTOR = 0.45;

const CLEARANCE_METRES = 1e-3;

export type TerrainShadowTile = {
  readonly positions: ArrayLike<number>;
  readonly indices: ArrayLike<number>;
  readonly dimensions: readonly [columns: number, rows: number];
  readonly exaggeration: number;
  readonly sun: TerrainSun;
};

/** 🌤️ `lit` holds 1 or 0 per vertex, north row first; `step` marks whole rows until `expired` says to yield and answers whether all are done. */
export function createTerrainShadowSweep({ positions, indices, dimensions: [columns, rows], exaggeration, sun }: TerrainShadowTile) {
  const lit = new Uint8Array(columns * rows).fill(1);
  const present = new Uint8Array(columns * rows);
  for (let index = 0; index < indices.length; index += 1) present[indices[index]!] = 1;
  const heights = new Float64Array(columns * rows);
  let summit = -Infinity;
  for (let vertex = 0; vertex < heights.length; vertex += 1) {
    heights[vertex] = exaggeration > 0 ? positions[3 * vertex + 2]! / exaggeration : 0;
    if (present[vertex]) summit = Math.max(summit, heights[vertex]!);
  }
  const width = (positions[3 * (columns - 1)]! - positions[0]!) / (columns - 1);
  const depth = (positions[1]! - positions[3 * columns * (rows - 1) + 1]!) / (rows - 1);
  const azimuth = sun.azimuthDegrees * Math.PI / 180;
  const rise = Math.tan(Math.min(sun.altitudeDegrees, 89.999) * Math.PI / 180);
  const eastward = Math.sin(azimuth) / width;
  const southward = -Math.cos(azimuth) / depth;
  const step = (speed: number) => Math.abs(speed) < 1e-12 ? 0 : speed;
  const velocity = [step(eastward), step(southward), step(eastward + southward)] as const;

  const at = (column: number, row: number): number | null => column < 0 || row < 0 || column >= columns || row >= rows || !present[row * columns + column] ? null : heights[row * columns + column]!;
  const between = (a: number | null, b: number | null, share: number): number | null => share < 1e-9 ? a : share > 1 - 1e-9 ? b : a === null || b === null ? null : a + (b - a) * share;

  const shaded = (column: number, row: number): boolean => {
    const start = [column, row, column + row] as const;
    const next = velocity.map((speed) => speed === 0 ? Infinity : 1 / Math.abs(speed));
    const from = heights[row * columns + column]!;
    for (;;) {
      const family = next[0]! <= next[1]! && next[0]! <= next[2]! ? 0 : next[1]! <= next[2]! ? 1 : 2;
      const along = next[family]!;
      const ray = from + along * rise;
      if (!Number.isFinite(along) || ray > summit) return false;
      next[family] = along + 1 / Math.abs(velocity[family]);
      const x = column + eastward * along;
      const y = row + southward * along;
      if (x < -1e-9 || y < -1e-9 || x > columns - 1 + 1e-9 || y > rows - 1 + 1e-9) return false;
      const line = start[family] + Math.round(velocity[family] * along);
      const west = Math.floor(x + 1e-9);
      const north = Math.floor(y + 1e-9);
      const ground = family === 0 ? between(at(line, north), at(line, north + 1), y - north)
        : family === 1 ? between(at(west, line), at(west + 1, line), x - west)
          : between(at(west, line - west), at(west + 1, line - west - 1), x - west);
      if (ground !== null && ground > ray + CLEARANCE_METRES) return true;
    }
  };

  let row = 0;
  return {
    lit,
    get done(): number {
      return row;
    },
    step(expired: () => boolean = () => false): boolean {
      while (row < rows) {
        for (let column = 0; column < columns; column += 1) if (present[row * columns + column] && shaded(column, row)) lit[row * columns + column] = 0;
        row += 1;
        if (expired()) break;
      }
      return row === rows;
    },
  };
}

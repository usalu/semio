/** 🎯️ Which overlay features a marquee covers, over every mounted tile: a feature cut by tile borders counts as one. */
type Point = readonly [number, number, number];
export type TerrainPickTileV1 = Readonly<{
  positions: readonly Readonly<{ id: string; point: Point }>[];
  routes: readonly Readonly<{ id: string; segments: readonly (readonly [Point, Point])[] }>[];
  regions: readonly Readonly<{ id: string; segments: readonly (readonly [Point, Point])[] }>[];
}>;

const STEPS = 8;
const between = ([ax, ay, az]: Point, [bx, by, bz]: Point): readonly Point[] => Array.from({ length: STEPS + 1 }, (_, step) => {
  const at = step / STEPS;
  return [ax + (bx - ax) * at, ay + (by - ay) * at, az + (bz - az) * at] as const;
});

/** 🗂️ The drawn features by tile; `covered` answers their ids in the order they were first drawn. */
export function createTerrainPicksV1() {
  const tiles = new Map<string, TerrainPickTileV1>();
  return {
    show(tile: string, features: TerrainPickTileV1): () => void {
      tiles.set(tile, features);
      return () => { if (tiles.get(tile) === features) tiles.delete(tile); };
    },
    covered(inside: (point: Point) => boolean, coverage: "full" | "partial"): readonly string[] {
      const hits = new Set<string>(), missed = new Set<string>();
      const judge = (id: string, points: readonly Point[]): void => {
        for (const point of points) (inside(point) ? hits : missed).add(id);
      };
      for (const { positions, routes, regions } of tiles.values()) {
        for (const { id, point } of positions) judge(id, [point]);
        for (const { id, segments } of [...routes, ...regions]) for (const [from, to] of segments) judge(id, between(from, to));
      }
      return [...hits].filter((id) => coverage === "partial" || !missed.has(id));
    },
  };
}

export type TerrainPicksV1 = ReturnType<typeof createTerrainPicksV1>;

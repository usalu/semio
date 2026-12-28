/** 🧭️ The measurement drawn on the terrain: a disc per point, the line draped between them, the closing edge of an outline and, while the line is open, a live line to the pointer. */
import { Line, type BufferGeometry } from "@semio-tech/ui-react";
import { useMemo, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { TerrainBadge } from "../../🗺️overlays/🪧️badge/🟦️.tsx";
import { terrainElevationAt, terrainLocalPoint, terrainMeasureLine, type TerrainMeasureGrid, type TerrainMeasurePoint } from "../🟦️.ts";
import type { TerrainMeasureStore } from "../🗂️store/🟦️.ts";
import { terrainPointName } from "../🛤️path/🟦️.ts";

const CASING = "#ffffff";
const CORE = "#e0007a";
const DISC_HEIGHT = 0.036;
const ignoreRaycast = (): void => {};

export function TerrainMeasureScene({ store, grid, geometry, exaggeration }: { readonly store: TerrainMeasureStore; readonly grid: TerrainMeasureGrid; readonly geometry: BufferGeometry; readonly exaggeration: number }) {
  const { points, pointer, closed, finished } = useSyncExternalStore(store.subscribe, store.get, store.get);
  const positions = geometry.getAttribute("position").array;
  const drawn = useMemo(() => {
    const stops = closed && points.length > 2 ? [...points, points[0]!] : points;
    return stops.slice(1).flatMap((to, index) => terrainMeasureLine(grid, positions, exaggeration, stops[index]!, to));
  }, [grid, positions, exaggeration, points, closed]);
  const last = points.at(-1);
  const live = useMemo(() => !finished && last && pointer ? terrainMeasureLine(grid, positions, exaggeration, last, pointer) : [], [grid, positions, exaggeration, finished, last, pointer]);
  const place = (point: TerrainMeasurePoint): [number, number, number] | undefined => {
    const elevation = terrainElevationAt(grid, point);
    return elevation === null ? undefined : [...terrainLocalPoint(grid, positions, point), elevation * exaggeration];
  };
  return (
    <group>
      {([["drawn", drawn, 1], ["live", live, 0.8]] as const).flatMap(([part, line, opacity]) => line.length ? [[CASING, 9, 20], [CORE, 5, 21]].map(([color, width, order]) => (
        <Line key={`${part}-${order}`} points={line} segments color={color as string} lineWidth={width as number} transparent opacity={opacity} depthTest={false} depthWrite={false} renderOrder={order as number} raycast={ignoreRaycast} />
      )) : [])}
      {points.map((point, index) => {
        const position = place(point);
        const name = terrainPointName(index);
        return position ? <TerrainBadge key={name} name={`terrain-measure-${name}`} look={{ kind: "disc", fill: "#ffd21f", text: name }} position={position} screenHeight={DISC_HEIGHT} order={40} /> : null;
      })}
    </group>
  );
}

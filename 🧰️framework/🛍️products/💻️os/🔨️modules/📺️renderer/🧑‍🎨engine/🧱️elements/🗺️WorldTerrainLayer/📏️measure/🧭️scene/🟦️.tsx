/** 🧭️ The measurement drawn on the terrain: discs A and B, the line draped between them and, before the second click, a live line to the pointer. */
import { Line, type BufferGeometry } from "@semio-tech/ui-react";
import { useMemo, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { TerrainBadge } from "../../🗺️overlays/🪧️badge/🟦️.tsx";
import { terrainElevationAt, terrainLocalPoint, terrainMeasureLine, type TerrainMeasureGrid, type TerrainMeasurePoint, type TerrainMeasureStore } from "../🟦️.ts";

const CASING = "#ffffff";
const CORE = "#e0007a";
const DISC_HEIGHT = 0.036;
const ignoreRaycast = (): void => {};

export function TerrainMeasureScene({ store, grid, geometry, exaggeration }: { readonly store: TerrainMeasureStore; readonly grid: TerrainMeasureGrid; readonly geometry: BufferGeometry; readonly exaggeration: number }) {
  const { from, to, pointer } = useSyncExternalStore(store.subscribe, store.get, store.get);
  const positions = geometry.getAttribute("position").array;
  const end = to ?? pointer;
  const line = useMemo(() => from && end ? terrainMeasureLine(grid, positions, exaggeration, from, end) : [], [grid, positions, exaggeration, from, end]);
  const place = (point: TerrainMeasurePoint): [number, number, number] | undefined => {
    const elevation = terrainElevationAt(grid, point);
    return elevation === null ? undefined : [...terrainLocalPoint(grid, positions, point), elevation * exaggeration];
  };
  return (
    <group>
      {line.length ? [[CASING, 9, 20], [CORE, 5, 21]].map(([color, width, order]) => (
        <Line key={order} points={line} segments color={color as string} lineWidth={width as number} transparent opacity={to ? 1 : 0.8} depthTest={false} depthWrite={false} renderOrder={order as number} raycast={ignoreRaycast} />
      )) : null}
      {([["A", from], ["B", to]] as const).map(([name, point]) => {
        const position = point && place(point);
        return position ? <TerrainBadge key={name} name={`terrain-measure-${name}`} look={{ kind: "disc", fill: "#ffd21f", text: name }} position={position} screenHeight={DISC_HEIGHT} order={40} /> : null;
      })}
    </group>
  );
}

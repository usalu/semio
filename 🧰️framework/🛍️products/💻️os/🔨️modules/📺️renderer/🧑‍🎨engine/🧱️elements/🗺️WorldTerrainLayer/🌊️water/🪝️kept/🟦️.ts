/** 💾️ The water level of one window of one document, kept on this device with the window's other view settings. */
import { useCallback, useState } from "../../../⚛️react-port/🟦️.ts";
import { useKeptViewV1 } from "../../../💾️kept-view/🟦️.ts";
import { isTerrainWater, TERRAIN_NO_WATER, type TerrainWater } from "../🟦️.ts";

export function useTerrainWaterV1(windowId: string | null): readonly [TerrainWater, (water: TerrainWater) => void] {
  const [water, setWater] = useState(TERRAIN_NO_WATER);
  const remember = useKeptViewV1(windowId === null ? null : `${windowId}#terrain-water`, isTerrainWater, setWater);
  const choose = useCallback((next: TerrainWater) => {
    setWater(next);
    remember(next, true);
  }, [remember]);
  return [water, choose];
}

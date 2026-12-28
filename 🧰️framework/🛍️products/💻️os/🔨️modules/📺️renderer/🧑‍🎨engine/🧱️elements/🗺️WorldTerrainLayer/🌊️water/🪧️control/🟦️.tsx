/** 🌊️ The water level in the legend: switch, height and what it floods. */
import { useId, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { parseTerrainMeasureGrid } from "../../📏️measure/🟦️.ts";
import { terrainFlood, terrainWaterRange, terrainWaterWords, type TerrainWater } from "../🟦️.ts";

export function WorldTerrainWaterControl({ terrainJson, water, onWater, locale }: { readonly terrainJson: string | undefined; readonly water: TerrainWater; readonly onWater: (water: TerrainWater) => void; readonly locale: string }) {
  const grid = useMemo(() => parseTerrainMeasureGrid(terrainJson), [terrainJson]);
  const range = useMemo(() => grid && terrainWaterRange(grid), [grid]);
  const words = useMemo(() => terrainWaterWords(locale), [locale]);
  const { level } = water;
  const flood = useMemo(() => grid && level !== null ? terrainFlood(grid, level) : null, [grid, level]);
  const id = useId();
  if (!range) return null;
  return (
    <div data-slot="terrain-water-control" className="pointer-events-auto flex flex-col">
      <label className="flex min-h-6 items-center gap-2 pointer-coarse:min-h-11">
        <input type="checkbox" checked={water.level !== null} onChange={(event) => onWater({ level: event.target.checked ? range.initial : null })} />
        {words.text("water")}
      </label>
      {water.level === null ? null : <>
        <input id={id} type="range" aria-label={words.text("level")} className="w-full pointer-coarse:min-h-11" min={range.minimum} max={range.maximum} step="any" value={water.level} aria-valuetext={`${Math.round(water.level * 10) / 10} m`} onChange={(event) => onWater({ level: Math.round(Number(event.target.value) * 10) / 10 })} />
        <input type="number" aria-label={words.text("level")} className="w-full min-w-0 bg-background focus-visible:outline focus-visible:outline-2 pointer-coarse:min-h-11" step="0.1" value={water.level} onChange={(event) => { if (Number.isFinite(event.target.valueAsNumber)) onWater({ level: event.target.valueAsNumber }); }} />
        {flood ? <dl className="m-0">
          <div className="flex justify-between gap-2"><dt>{words.text("area")}</dt><dd className="m-0 tabular-nums">{words.area(flood.area)}</dd></div>
          <div className="flex justify-between gap-2"><dt>{words.text("volume")}</dt><dd className="m-0 tabular-nums">{words.volume(flood.volume)}</dd></div>
        </dl> : null}
      </>}
    </div>
  );
}

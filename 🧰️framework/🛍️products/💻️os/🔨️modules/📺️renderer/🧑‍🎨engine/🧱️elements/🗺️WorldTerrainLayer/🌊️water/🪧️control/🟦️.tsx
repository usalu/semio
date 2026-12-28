/** 🌊️ The water level in the legend: switch, height and what it floods. */
import { SharedBorderRow } from "@semio-tech/ui-react";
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
    <SharedBorderRow orientation="vertical" edges={["top"]} data-slot="terrain-water-control" className="pointer-events-auto w-full">
      <label data-shared-border-cell="" className="flex min-h-6 cursor-pointer items-center px-single py-1 pointer-coarse:min-h-11">
        <input type="checkbox" checked={water.level !== null} onChange={(event) => onWater({ level: event.target.checked ? range.initial : null })} />
        <span className="min-w-0 ps-single">{words.text("water")}</span>
      </label>
      {water.level === null ? null : <>
        <input data-shared-border-cell="" id={id} type="range" aria-label={words.text("level")} className="min-h-6 w-full min-w-0 pointer-coarse:min-h-11" min={range.minimum} max={range.maximum} step="any" value={water.level} aria-valuetext={`${Math.round(water.level * 10) / 10} m`} onChange={(event) => onWater({ level: Math.round(Number(event.target.value) * 10) / 10 })} />
        <input data-shared-border-cell="" type="number" aria-label={words.text("level")} className="min-h-6 w-full min-w-0 px-single py-1 pointer-coarse:min-h-11" step="0.1" value={water.level} onChange={(event) => { if (Number.isFinite(event.target.valueAsNumber)) onWater({ level: event.target.valueAsNumber }); }} />
        {flood ? <SharedBorderRow as="dl" orientation="vertical" framed={false} className="m-0">
          {(["area", "volume"] as const).map(key => (
            <SharedBorderRow key={key} framed={false} wrap>
              <dt data-shared-border-cell="" className="min-w-0 px-single py-1">{words.text(key)}</dt>
              <dd data-shared-border-cell="" className="m-0 min-w-0 px-single py-1 text-end tabular-nums">{words[key](flood[key])}</dd>
            </SharedBorderRow>
          ))}
        </SharedBorderRow> : null}
      </>}
    </SharedBorderRow>
  );
}

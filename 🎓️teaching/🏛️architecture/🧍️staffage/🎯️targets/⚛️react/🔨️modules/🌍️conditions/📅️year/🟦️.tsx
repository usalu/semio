import { weatherDay } from "../../../../../🔨️modules/🌍️climate/🟦️.ts";
/** 📅️ The year as one strip: the day slider with its date, the plant's stages as named segments, daylight and temperature of the place behind them, the planting windows, and play through the year.
 *
 * Arrow keys move a day, Page keys a month; every stage and window is also a button or a line of text, so nothing is only drawn.
 */
import type { WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { useEffect, useMemo, useState, type KeyboardEvent, type ReactElement } from "react";
import { formatNumber, type Asset } from "@teaching/staffage";
import type { Season } from "../../../../../🧬️schema/🍂️season/🟦️.ts";
import type { Habitat } from "../../../../../🧬️schema/🌱️habitat/🟦️.ts";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Button, Cell, SharedBorderRow, SharedBorderRowCell, cn } from "../../🪟️chrome/🟦️.tsx";
import { MONTH_STARTS, dateText, shiftMonth, wrapDay, type Conditions } from "../🟦️.ts";
import type { Engine } from "../🪝️season/🟦️.ts";

/** ⏱️ Milliseconds between two days of the playing year and the days one step covers. */
export const PLAY = { everyMs: 120, days: 2 } as const;

const HEIGHT = 50;

const x = (day: number): number => day - 1;

function line(values: readonly number[], low: number, high: number): string {
  return values.map((value, index) => `${index === 0 ? "M" : "L"}${index} ${(HEIGHT - 2 - ((value - low) / Math.max(1e-6, high - low)) * (HEIGHT - 6)).toFixed(1)}`).join("");
}

const spans = (from: number, to: number): readonly (readonly [number, number])[] => (from <= to ? [[from, to]] : [[from, 365], [1, to]]);

/** 📅️ The strip. */
export function YearStrip(props: { readonly conditions: Conditions; readonly engine: Engine | null; readonly normals?: WeatherNormals; readonly asset?: Asset; readonly habitat?: Habitat; readonly onDay: (day: number) => void; readonly onPause: () => void }): ReactElement {
  const { conditions, engine, habitat, normals, onDay } = props;
  const { t, language } = useArchive();
  const [playing, setPlaying] = useState(false);
  const [season, setSeason] = useState<Season | null>(null);
  const [pointed, setPointed] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    setSeason(null);
    if (props.asset !== undefined && habitat !== undefined) void engine?.loadSeason(props.asset.id).then((loaded) => live && setSeason(loaded), () => undefined);
    return () => {
      live = false;
    };
  }, [engine, props.asset?.id, habitat]);
  const tint = (stage: string): string | undefined => (engine === null || season === null || props.asset === undefined ? undefined : engine.stageTint(props.asset, season, stage)?.colour);
  const { day, place, weather } = conditions;
  const site = useMemo(() => (engine === null || (normals === undefined && engine.stations().length === 0) ? null : engine.siteClimate(place, weather, normals, day)), [engine, place, normals, JSON.stringify(weather), weatherDay(weather, day)]);
  const year = useMemo(() => (site === null || habitat === undefined || engine === null ? null : engine.yearFor(habitat, site, place.latitude)), [site, habitat]);
  const windows = useMemo(() => (site === null || habitat === undefined || engine === null ? [] : engine.verdictFor(habitat, place, weather).plantingDays), [site, habitat]);
  useEffect(() => {
    if (!playing) return;
    const timer = setTimeout(() => onDay(wrapDay(day + PLAY.days)), PLAY.everyMs);
    return () => clearTimeout(timer);
  }, [playing, day]);
  const curves = useMemo(() => {
    if (site === null || engine === null) return null;
    const light = site.days.map((_, index) => engine.dayLengthHours(place.latitude, index + 1));
    const mean = site.days.map((entry) => entry.meanC);
    return { light: line(light, 0, 24), mean: line(mean, Math.min(...mean), Math.max(...mean)) };
  }, [site]);
  const title = (id: string): string => habitat?.calendar.find((stage) => stage.id === id)?.title[language] ?? id;
  const now = year?.stageAt(day);
  const stageText = now === undefined ? "" : t("season.stage", { stage: title(now.stage), progress: Math.round(now.progress * 100) });
  const date = dateText(day, language);
  const keys = (event: KeyboardEvent): void => {
    const step = event.key === "PageUp" ? 1 : event.key === "PageDown" ? -1 : 0;
    if (step === 0) return;
    event.preventDefault();
    onDay(shiftMonth(day, step));
  };
  return (
    <SharedBorderRow orientation="vertical" data-season-year="">
      <SharedBorderRow>
        <Button grouped icon={playing ? "pause" : "play"} aria-pressed={playing} aria-label={t(playing ? "season.pause" : "season.play")} title={t(playing ? "season.pause" : "season.play")} onClick={() => { setPlaying(!playing); if (playing) props.onPause(); }} />
        <SharedBorderRowCell className="min-w-0 flex-1 flex-wrap items-baseline justify-between gap-double px-double py-single">
          <output className="font-mono text-sm" data-season-date="">{date}</output>
          <span className="text-xs text-muted-foreground" data-season-stage={now?.stage}>{stageText}</span>
        </SharedBorderRowCell>
      </SharedBorderRow>
      <SharedBorderRowCell className="flex-col items-stretch gap-0 p-0">
        {year === null || year === undefined ? null : (
          <div role="group" aria-label={t("season.stages")} className="relative h-4 w-full">
            {year.stages.flatMap((stage, index) => spans(stage.from, stage.to).map(([from, to], part) => (
              <button
                key={`${stage.id}-${from}`}
                type="button"
                {...(part === 0 ? {} : { tabIndex: -1, "aria-hidden": true })}
                data-stage-span={stage.id}
                data-tint={tint(stage.id)}
                title={`${title(stage.id)}: ${dateText(stage.from, language)} – ${dateText(stage.to, language)}`}
                aria-label={`${title(stage.id)}: ${dateText(stage.from, language)} – ${dateText(stage.to, language)}`}
                onPointerEnter={() => setPointed(stage.id)}
                onPointerLeave={() => setPointed(null)}
                onFocus={() => setPointed(stage.id)}
                onBlur={() => setPointed(null)}
                onClick={() => onDay(stage.from)}
                className="absolute inset-y-0 border-0 border-r border-border p-0 focus-visible:z-10 focus-visible:outline-2"
                style={{ left: `${(x(from) / 365) * 100}%`, width: `${((to - from + 1) / 365) * 100}%`, background: tint(stage.id) ?? `color-mix(in srgb, currentColor ${index % 2 === 0 ? 28 : 12}%, transparent)` }}
              />
            )))}
            {pointed === null ? null : <span aria-hidden="true" data-stage-name="" className="pointer-events-none absolute left-1 top-full z-10 whitespace-nowrap border border-border bg-background px-single text-[0.65rem] text-foreground">{title(pointed)}</span>}
          </div>
        )}
        <svg viewBox={`0 0 365 ${HEIGHT}`} preserveAspectRatio="none" aria-hidden="true" focusable="false" className="block h-12 w-full">
          {MONTH_STARTS.map((start) => <line key={start} x1={x(start)} x2={x(start)} y1="0" y2={HEIGHT} stroke="currentColor" strokeOpacity="0.2" vectorEffect="non-scaling-stroke" />)}
          {curves === null ? null : (
            <>
              <path d={curves.light} fill="none" stroke="#FA9500" strokeWidth="1.5" vectorEffect="non-scaling-stroke" strokeDasharray="4 2" />
              <path d={curves.mean} fill="none" stroke="#FF344F" strokeWidth="1.5" vectorEffect="non-scaling-stroke" />
            </>
          )}
          {windows.flatMap((window) => spans(window.from, window.to).map(([from, to]) => <rect key={`${window.planting}-${from}`} data-planting={window.planting} x={x(from)} y={HEIGHT - 4} width={to - from + 1} height="4" fill="#00A69D" />))}
          <line data-day-marker="" x1={x(day) + 0.5} x2={x(day) + 0.5} y1="0" y2={HEIGHT} stroke="currentColor" strokeWidth="2" vectorEffect="non-scaling-stroke" />
        </svg>
        <input
          type="range"
          min={1}
          max={365}
          step={1}
          value={day}
          aria-label={t("season.day")}
          aria-valuetext={stageText === "" ? date : `${date}. ${stageText}`}
          title={t("season.dayKeys")}
          onKeyDown={keys}
          onChange={(event) => onDay(Number(event.target.value))}
          onPointerUp={() => props.onPause()}
          className="min-h-11 w-full accent-[var(--accent)] sm:min-h-6"
        />
        <ol aria-label={t("season.months")} className="m-0 grid list-none grid-cols-12 p-0 text-center font-mono text-[0.6rem] text-muted-foreground">
          {MONTH_STARTS.map((start) => <li key={start} aria-label={dateText(start, language).replace(/^1\.?\s*/u, "")}>{dateText(start, language).replace(/^1\.?\s*/u, "").slice(0, 1)}</li>)}
        </ol>
      </SharedBorderRowCell>
      {year === null || year === undefined ? null : (
        <SharedBorderRow wrap role="group" aria-label={t("season.stages")}>
          {year.stages.map((stage) => (
            <button key={stage.id} type="button" data-shared-border-cell="" aria-pressed={now?.stage === stage.id} onClick={() => onDay(stage.from)} className={cn("inline-flex min-h-11 grow flex-col items-start border-0 px-double py-single text-xs sm:min-h-6", now?.stage === stage.id ? "bg-active-base text-active-foreground" : "bg-transparent")}>
              <span>{title(stage.id)}</span>
              <span className="font-mono text-[0.6rem] opacity-70">{dateText(stage.from, language, "short")}</span>
            </button>
          ))}
        </SharedBorderRow>
      )}
      {year?.stuck === undefined ? null : <Cell><p className="m-0 text-xs">{t("season.stuck")}</p></Cell>}
      <Cell className="gap-double text-[0.65rem] text-muted-foreground">
        <span><span aria-hidden="true" className="mr-1 inline-block w-4 border-t-2 border-[#FF344F] align-middle" />{t("season.temperature")}{site === null ? "" : ` ${formatNumber(site.days[day - 1]!.meanC, 1, language)} °C`}</span>
        <span><span aria-hidden="true" className="mr-1 inline-block w-4 border-t-2 border-dashed border-[#FA9500] align-middle" />{t("season.daylight")}{engine === null ? "" : ` ${formatNumber(engine.dayLengthHours(place.latitude, day), 1, language)} h`}</span>
        {windows.length === 0 ? null : <span><span aria-hidden="true" className="mr-1 inline-block h-1 w-4 bg-[#00A69D] align-middle" />{t("season.planting")}</span>}
      </Cell>
    </SharedBorderRow>
  );
}

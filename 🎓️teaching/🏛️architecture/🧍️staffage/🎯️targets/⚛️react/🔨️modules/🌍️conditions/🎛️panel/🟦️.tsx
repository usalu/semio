/** 🎛️ "Season and place": the one panel of the detail viewer, the overview, the comparison and the playgrounds — the switch back to the plants as drawn, the place on a map, in a station list or as numbers, the year, the weather and, on a plant's page, the verdict.
 *
 * Closed until the reader opens it or has set conditions, so a page that only draws never loads the season engines.
 *
 * @see ../🗺️map/🟦️.tsx — the map
 * @see ../📅️year/🟦️.tsx — the year strip
 * @see ../🌦️weather/🟦️.tsx — the weather
 * @see ../📋️verdict/🟦️.tsx — the verdict
 */
import { useState, type ReactElement } from "react";
import { formatNumber, type Asset } from "@teaching/staffage";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { useBreakpoint } from "../../🥞️levels/📏️breakpoint/🟦️.ts";
import { Bar, Button, Cell, Column, NumberField, Note, Notice, ScrollPane, SharedBorderRow, TextField } from "../../🪟️chrome/🟦️.tsx";
import { Fold } from "../../🎛️viewer/🌬️air/🟦️.tsx";
import { LIMITS, NORMAL_WEATHER, dateText, dayOfDate, houseSeasonLabel, placeAt, placeOfStation, shiftMonth, startingConditions, stationOf, type Conditions, type Place } from "../🟦️.ts";
import { liveConditions, useConditions } from "../📡️live/🟦️.ts";
import { useEngine } from "../🪝️season/🟦️.ts";
import { WorldMap } from "../🗺️map/🟦️.tsx";
import { YearStrip } from "../📅️year/🟦️.tsx";
import { WeatherControls } from "../🌦️weather/🟦️.tsx";
import { houseExteriorWeather } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🟦️.ts";
import { houseWeatherNormals } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { getHouseSite } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { VerdictCard } from "../📋️verdict/🟦️.tsx";

const LISTED = 8;

/** 📚️ The sections of the panel. */
export const SEASON_SECTIONS = ["place", "year", "weather", "verdict"] as const;

/** 📚️ One of {@link SEASON_SECTIONS}. */
export type SeasonSection = (typeof SEASON_SECTIONS)[number];

/** 📍️ A place in words: its station, else its coordinates. */
export function usePlaceName(): (place: Place) => string {
  const { t, language } = useArchive();
  return (place) => stationOf(place.station)?.title[language] ?? t("season.placeName", { latitude: formatNumber(place.latitude, 2, language), longitude: formatNumber(place.longitude, 2, language), elevation: formatNumber(place.elevationM, 0, language) });
}

function StationList({ place, onPlace }: { readonly place: Place; readonly onPlace: (place: Place) => void }): ReactElement {
  const { t, language } = useArchive();
  const engine = useEngine(true);
  const [query, setQuery] = useState("");
  const all = engine?.stations() ?? [];
  const needle = query.trim().toLocaleLowerCase(language);
  const found = (needle === "" ? all : all.filter((station) => `${station.title.en} ${station.title.de} ${station.country[language]}`.toLocaleLowerCase(language).includes(needle))).slice(0, LISTED);
  return (
    <>
      <Bar>
        <TextField type="search" label={t("season.station")} value={query} onChange={setQuery} />
      </Bar>
      <SharedBorderRow wrap role="group" aria-label={t("season.stations")}>
        {found.map((station) => (
          <Button key={station.id} grouped aria-pressed={place.station === station.id} data-station={station.id} className="min-h-11 grow sm:min-h-6" onClick={() => onPlace(placeOfStation(station))}>
            {station.title[language]}
          </Button>
        ))}
      </SharedBorderRow>
      {found.length === 0 && engine !== null ? <Note>{t("season.noStation")}</Note> : null}
    </>
  );
}

/** 🎛️ The body of the panel: every section, for one plant (with its verdict) or for the whole site. */
export function SeasonControls({ asset, open: opened, wide }: { readonly asset?: Asset; readonly open?: Partial<Record<SeasonSection, boolean>>; readonly wide?: boolean }): ReactElement {
  const { t, language, store } = useArchive();
  const [conditions, set] = useConditions();
  const [today] = useState(() => dayOfDate(new Date()));
  const engine = useEngine(true);
  const placeName = usePlaceName();
  const breakpoint = useBreakpoint();
  const beside = breakpoint === "desktop" && wide === true;
  const [open, setOpen] = useState<Readonly<Record<SeasonSection, boolean>>>({ place: true, year: true, weather: breakpoint !== "mobile", verdict: true, ...opened });
  const toggle = (section: SeasonSection) => (next: boolean): void => setOpen((before) => ({ ...before, [section]: next }));
  const shown: Conditions = conditions ?? startingConditions(today, engine?.stations().find((station) => station.id === "zurich") ?? engine?.stations()[0]);
  const habitat = asset?.category === "vegetation" ? engine?.habitatOf(asset.id) : undefined;
  const site = asset === undefined ? undefined : getHouseSite(asset.id);
  const normals = asset === undefined ? undefined : houseWeatherNormals(asset.id);
  const weatherAt = site === undefined ? shown : { ...shown, place: { latitude: site.latitude, longitude: site.longitude, elevationM: site.elevationM }, weather: houseExteriorWeather(shown.weather) };
  const change = (patch: Partial<Conditions>): void => set({ ...shown, ...patch });
  const setPlace = (place: Place): void => change({ place });
  const coordinate = (key: "latitude" | "longitude" | "elevationM", value: number | null): void => {
    if (value === null) return;
    const next = { ...shown.place, [key]: value };
    setPlace(placeAt(next.latitude, next.longitude, next.elevationM));
  };
  const weather = shown.weather;
  const changedWeather = [weather.anomalyK !== 0, weather.rainShare !== 1, weather.rainMm !== undefined, weather.cloud !== undefined, weather.windMS !== undefined, weather.snowM !== undefined, weather.irrigated, site === undefined && weather.shelter !== "open"].filter(Boolean).length;
  const label = site && shown.calendar ? houseSeasonLabel(shown.calendar, site).text[language]
    : t("season.active", { place: site?.region[language] ?? placeName(shown.place), date: dateText(shown.day, language) });
  const reset = (): void => {
    if (site === undefined) set(null);
    else change({ weather: { ...NORMAL_WEATHER, shelter: shown.weather.shelter } });
    liveConditions(store).settle();
  };
  return (
    <Column data-season-controls="">
      <Bar below="never">
        <Button grouped icon="rotate-ccw" aria-pressed={site === undefined ? conditions === null : changedWeather === 0} className="min-h-11 sm:min-h-6" onClick={reset}>{t(site === undefined ? "season.asDrawn" : "season.resetWeather")}</Button>
        <Cell className="min-w-0 flex-1 text-xs">
          <span role="status">{conditions === null && site === undefined ? "" : label}</span>
        </Cell>
      </Bar>
      {conditions === null && site === undefined ? <Note className="text-[0.65rem]">{t("season.asDrawnHelp")}</Note> : null}
      {engine === null ? <Notice kind="loading" compact title={t("season.loading")} /> : null}
      <SharedBorderRow orientation={beside ? "horizontal" : "vertical"} className="items-stretch">
        {site === undefined ? (
          <Column className="min-w-0 flex-1">
            <Fold name="season-place" title={t("season.place")} count={0} open={open.place} onToggle={toggle("place")} t={t}>
              <WorldMap place={shown.place} label={placeName(shown.place)} onPlace={setPlace} engine={engine} {...(habitat === undefined ? {} : { habitat })} weather={weather} />
              <Note className="text-[0.65rem]">{t("season.mapHelp")}</Note>
              <StationList place={shown.place} onPlace={setPlace} />
              <Bar>
                <NumberField label={t("season.latitude")} value={shown.place.latitude} unit="°" min={LIMITS.latitude[0]} max={LIMITS.latitude[1]} onChange={(value) => coordinate("latitude", value)} />
                <NumberField label={t("season.longitude")} value={shown.place.longitude} unit="°" min={LIMITS.longitude[0]} max={LIMITS.longitude[1]} onChange={(value) => coordinate("longitude", value)} />
              </Bar>
              <Bar>
                <NumberField label={t("season.elevation")} value={shown.place.elevationM} unit="m" min={LIMITS.elevationM[0]} max={LIMITS.elevationM[1]} onChange={(value) => coordinate("elevationM", value)} />
              </Bar>
            </Fold>
          </Column>
        ) : null}
        <Column className="min-w-0 flex-1">
          <Fold name="season-year" title={t("season.year")} count={0} open={open.year} onToggle={toggle("year")} t={t}>
            <YearStrip conditions={weatherAt} engine={engine} normals={normals} {...(habitat === undefined ? {} : { asset: asset!, habitat })} onDay={(day) => change({ day })} onPause={() => liveConditions(store).settle()} />
          </Fold>
          <Fold name="season-weather" title={t("season.weather")} count={changedWeather} open={open.weather} onToggle={toggle("weather")} t={t}>
            <WeatherControls conditions={weatherAt} engine={engine} normals={normals} house={site !== undefined} onWeather={(next) => change({ weather: site === undefined ? next : { ...next, shelter: shown.weather.shelter } })} />
          </Fold>
          {asset?.category !== "vegetation" || engine === null ? null : (
            <Fold name="season-verdict" title={t("season.verdict")} count={0} open={open.verdict} onToggle={toggle("verdict")} t={t}>
              {habitat === undefined ? <Note>{t("season.unavailable")}</Note> : <VerdictCard conditions={shown} engine={engine} habitat={habitat} />}
            </Fold>
          )}
        </Column>
      </SharedBorderRow>
    </Column>
  );
}

/** 🗜️ The set conditions in one row: the place, the year under one slider, the climate of the day and the way back to the plants as drawn. */
function CompactSeason({ conditions }: { readonly conditions: Conditions }): ReactElement {
  const { t, language, store } = useArchive();
  const [, set] = useConditions();
  const engine = useEngine(true);
  const placeName = usePlaceName();
  const { place, day, weather } = conditions;
  const date = dateText(day, language);
  const climate = engine === null || engine.stations().length === 0 ? null : engine.siteClimate(place, weather, undefined, day).days[day - 1]!;
  const onDay = (next: number): void => set({ ...conditions, day: next });
  return (
    <Bar data-season-compact="">
      <Cell className="min-w-0 text-xs"><span className="truncate">{placeName(place)}</span></Cell>
      <Cell className="min-w-48 flex-1 flex-nowrap py-single">
        <output className="w-28 shrink-0 font-mono text-xs">{date}</output>
        <input type="range" min={1} max={365} step={1} value={day} aria-label={t("season.day")} aria-valuetext={date} title={t("season.dayKeys")} onKeyDown={(event) => { const step = event.key === "PageUp" ? 1 : event.key === "PageDown" ? -1 : 0; if (step === 0) return; event.preventDefault(); onDay(shiftMonth(day, step)); }} onChange={(event) => onDay(Number(event.target.value))} onPointerUp={() => liveConditions(store).settle()} className="min-h-11 w-full min-w-0 accent-[var(--accent)] sm:min-h-6" />
      </Cell>
      <Cell className="text-xs text-muted-foreground">
        <span data-season-summary="">{climate === null || engine === null ? t("season.loading") : `${t("season.temperature")} ${formatNumber(climate.meanC, 1, language)} °C · ${t("season.daylight")} ${formatNumber(engine.dayLengthHours(place.latitude, day), 1, language)} h`}</span>
      </Cell>
      <Button grouped icon="rotate-ccw" className="min-h-11 sm:min-h-6" onClick={() => { set(null); liveConditions(store).settle(); }}>{t("season.asDrawn")}</Button>
    </Bar>
  );
}

/** 🎛️ The panel behind its one disclosure button. `dense` keeps the page below it in sight: one row while closed, the full controls in a bounded pane once the reader opens them. */
export function SeasonPanel({ asset, open: initially, wide, dense, className }: { readonly asset?: Asset; readonly open?: boolean; readonly wide?: boolean; readonly dense?: boolean; readonly className?: string }): ReactElement {
  const { t } = useArchive();
  const [conditions] = useConditions();
  const [chosen, setChosen] = useState<boolean | null>(initially ?? null);
  const open = chosen ?? (dense !== true && conditions !== null);
  const controls = <SeasonControls {...(asset === undefined ? {} : { asset })} wide={wide === true} />;
  if (dense === true)
    return (
      <Column data-season-dense="" {...(className === undefined ? {} : { className })}>
        <Fold name="season" title={t("season.title")} count={0} open={open} onToggle={setChosen} t={t}>
          <ScrollPane className="max-h-[45dvh] overflow-y-auto">{controls}</ScrollPane>
        </Fold>
        {open || conditions === null ? null : <CompactSeason conditions={conditions} />}
      </Column>
    );
  return (
    <Fold name="season" title={t("season.title")} count={0} open={open} onToggle={setChosen} t={t} {...(className === undefined ? {} : { className })}>
      {controls}
    </Fold>
  );
}

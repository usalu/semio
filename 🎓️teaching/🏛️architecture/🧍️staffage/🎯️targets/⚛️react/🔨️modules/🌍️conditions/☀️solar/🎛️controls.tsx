/** 🏡️ Site calendar and weather for a house. */
import { Disclosure } from "../../🪟️chrome/🟦️.tsx";
import { useEffect, useId, useMemo, useState, useSyncExternalStore, type ReactElement } from "react";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { houseWeatherDataset } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import type { CivilCalendar, WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { climateOrdinal, localCivilCalendar } from "../../../../../🔨️modules/🌍️climate/📅️calendar/🟦️.ts";
import { CONDITION_PARAMS, NORMAL_WEATHER, placeAt, writeConditions } from "../🟦️.ts";
import { liveConditions, useConditions } from "../📡️live/🟦️.ts";
import { navigate, useAddress } from "../../🗺️routing/🟦️.ts";
import { civilInstants, houseLighting, houseSun, type HouseLighting } from "../../../../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { loadEngine, loadedEngine, subscribeEngine } from "../🍂️engine/🚪️gate/🟦️.ts";

type Text = { readonly en: string; readonly de: string };
type Site = { readonly latitude: number; readonly longitude: number; readonly timeZone: string; readonly elevationM: number; readonly northAzimuth: number; readonly region: Text; readonly view: Text; readonly siting: Text; readonly garden: { readonly scheme: Text; readonly plants: Readonly<Record<string, { readonly name: Text; readonly scientificName: string }>> } };
type CalendarSelection = CivilCalendar;
type CalendarSite = { readonly latitude: number; readonly longitude: number; readonly elevationM: number; readonly timeZone: string };

/** 🗓️ The site calendar shares the persisted conditions and address with the weather. */
export function useHouseCalendar(site: CalendarSite | undefined): readonly [CalendarSelection | undefined, (next: CalendarSelection) => void] {
  const { store } = useArchive();
  const [conditions] = useConditions();
  const { route, params } = useAddress();
  if (site === undefined) return [undefined, () => undefined];
  let calendar = conditions?.calendar;
  if (calendar === undefined) {
    const local = localCivilCalendar(site.timeZone);
    const date = conditions === null ? undefined : new Date(Date.UTC(2001, 0, conditions.day));
    calendar = { year: local.year!, month: date === undefined ? local.month! : date.getUTCMonth() + 1, day: date === undefined ? local.day! : date.getUTCDate(), hour: 12 };
  }
  const set = (next: CalendarSelection): void => {
    const day = climateOrdinal(next);
    const current = conditions ?? { place: placeAt(site.latitude, site.longitude, site.elevationM), day, weather: NORMAL_WEATHER };
    const updated = { ...current, day, calendar: next };
    const live = liveConditions(store);
    live.set(updated);
    live.settle();
    const address = new URLSearchParams(params);
    for (const name of CONDITION_PARAMS) address.delete(name);
    writeConditions(updated, (name, value) => address.set(name, value));
    navigate(route, address);
  };
  return [calendar, set];
}

function CalendarField({ label, value, min, max, change }: { readonly label: string; readonly value: number; readonly min: number; readonly max: number; readonly change: (value: number) => void }): ReactElement {
  const [draft, setDraft] = useState(String(value));
  useEffect(() => setDraft(String(value)), [value]);
  return <label>{label} <input aria-label={label} type="number" min={min} max={max} value={draft} onChange={(event) => { const raw = event.currentTarget.value; setDraft(raw); const n = Number(raw); if (raw !== "" && Number.isInteger(n) && n >= min && n <= max) change(n); }} onBlur={() => setDraft(String(value))} /></label>;
}

/** 🎛️ A local calendar in the site time zone, independent of the animation clock. */
export function HouseConditions({ site, normals, onLight }: { readonly site: Site; readonly normals?: WeatherNormals; readonly onLight: (light: HouseLighting | undefined) => void }): ReactElement {
  const { language } = useArchive();
  const occurrenceName = useId();
  const de = language === "de";
  const [conditions, setConditions] = useConditions();
  const engine = useSyncExternalStore(subscribeEngine, loadedEngine, () => null);
  useEffect(() => { if (loadedEngine() === null) void loadEngine().catch(() => undefined); }, []);
  const [calendar, setCalendar] = useHouseCalendar(site);
  const { year, month, day, hour } = calendar!;
  const days = new Date(Date.UTC(year, month, 0)).getUTCDate();
  const actualDay = Math.min(day, days);
  const latitude = site.latitude;
  const longitude = site.longitude;
  const sun = useMemo(() => houseSun(site, { year, month, day: actualDay, hour, occurrence: calendar!.occurrence }), [site, year, month, actualDay, hour, calendar!.occurrence]);
  const ambiguous = useMemo(() => civilInstants({ year, month, day: actualDay, hour, minute: 0 }, site.timeZone).length > 1, [site.timeZone, year, month, actualDay, hour]);
  const normalCloud = conditions !== null && engine !== null && (normals !== undefined || engine.stations().length > 0) ? engine.siteClimate({ latitude, longitude, elevationM: site.elevationM }, { ...conditions.weather, shelter: "open" }, normals).days[conditions.day - 1]?.cloud : undefined;
  const cloud = conditions?.weather.cloud ?? normalCloud ?? 0;
  useEffect(() => {
    onLight(houseLighting(sun, cloud));
  }, [sun, cloud, onLight]);
  useEffect(() => {
    if (conditions?.calendar !== undefined) return;
    const current = conditions ?? { place: placeAt(site.latitude, site.longitude, site.elevationM), day: climateOrdinal({ month, day: actualDay }), weather: NORMAL_WEATHER };
    setConditions({ ...current, calendar: { year, month, day: actualDay, hour } });
  }, [site.latitude, site.longitude]);
  const changeDate = (y: number, m: number, d: number): void => {
    const safeDay = Math.min(d, new Date(Date.UTC(y, m, 0)).getUTCDate());
    setCalendar({ year: y, month: m, day: safeDay, hour });
  };
  const labels = de ? { title: "Ort und Sonnenstand", year: "Jahr", month: "Monat", day: "Tag", hour: "Stunde", cloud: "Bewölkung", invalid: "Diese Ortszeit existiert wegen der Zeitumstellung nicht.", elevation: "Sonnenhöhe", azimuth: "Azimut" } : { title: "Location and sun", year: "Year", month: "Month", day: "Day", hour: "Hour", cloud: "Cloud cover", invalid: "This local time does not exist because of the clock change.", elevation: "Solar elevation", azimuth: "Azimuth" };
  const field = (label: string, value: number, min: number, max: number, change: (value: number) => void): ReactElement => <CalendarField label={label} value={value} min={min} max={max} change={change} />;
  return <fieldset data-house-conditions="" className="p-2"><legend>{labels.title}</legend><p>{site.region[language]} · {latitude.toFixed(2)}°, {longitude.toFixed(2)}° · {site.timeZone}</p>
    <Disclosure grouped={false} label={de ? "Ort und Garten" : "Site and garden"}><p>{site.siting[language]}</p><p>{site.view[language]}</p><p>{site.garden.scheme[language]}</p>{normals && <p><a className="underline" href={houseWeatherDataset.references[0]}>{de ? "Klimareferenz" : "Climate reference"} · NASA POWER</a> · MERRA-2 {houseWeatherDataset.meteorologyPeriod.join("–")} · CERES {houseWeatherDataset.cloudPeriod.join("–")}</p>}<ul>{Object.values(site.garden.plants).map((plant) => <li key={plant.scientificName}>{plant.name[language]} <i>{plant.scientificName}</i></li>)}</ul></Disclosure>
    {field(labels.year, year, 1900, 2100, (v) => changeDate(v, month, actualDay))}
    {field(labels.month, month, 1, 12, (v) => changeDate(year, v, actualDay))}
    {field(labels.day, actualDay, 1, days, (v) => changeDate(year, month, v))}
    {field(labels.hour, hour, 0, 23, (value) => setCalendar({ year, month, day: actualDay, hour: value }))}
    {ambiguous && <fieldset><legend>{de ? "Wiederholte Stunde" : "Repeated hour"}</legend>{(["earlier", "later"] as const).map((occurrence) => <label key={occurrence}><input type="radio" name={occurrenceName} value={occurrence} checked={(calendar!.occurrence ?? "earlier") === occurrence} onChange={() => setCalendar({ year, month, day: actualDay, hour, occurrence })} /> {de ? occurrence === "earlier" ? "Erstes Vorkommen" : "Zweites Vorkommen" : occurrence === "earlier" ? "Earlier occurrence" : "Later occurrence"}</label>)}</fieldset>}
    <label>{labels.cloud} <input aria-label={labels.cloud} type="range" min="0" max="100" value={Math.round(cloud * 100)} onChange={(event) => { if (conditions !== null) setConditions({ ...conditions, weather: { ...conditions.weather, cloud: Number(event.currentTarget.value) / 100 } }); }} /> {Math.round(cloud * 100)}%</label>
    {sun === null ? <p role="status">{labels.invalid}</p> : <output aria-live="polite">{labels.elevation}: {sun.elevation.toFixed(1)}° · {labels.azimuth}: {sun.azimuth.toFixed(1)}°</output>}
  </fieldset>;
}

/** 🌍️ The reader's conditions — where, when and what weather — as one value of the whole archive: `null` shows every plant as authored.
 *
 * The value travels in the address of every page (`at day dt rain rainmm cl ws snow irr shel`, and `wx` for the thermal view following the weather), only with what differs from a normal day, is kept as a preference of the reader and is read by the custom element (`season-*` attributes) and the command line (flags of the same names).
 *
 * @see ./📡️live/🟦️.ts — the live value and its address
 * @see ../../../../🧬️schema/🌍️climate/🟦️.ts — `Conditions`
 */
import { SHELTERS, type CivilCalendar, type ClimateDocument, type Conditions, type Place, type Shelter, type Station, type Weather } from "../../../../🧬️schema/🌍️climate/🟦️.ts";
import { civilFileTag, climateOrdinal, validCalendar } from "../../../../🔨️modules/🌍️climate/📅️calendar/🟦️.ts";
import type { Language, Slug, Text } from "@teaching/staffage";

export { SHELTERS, type Conditions, type Place, type Shelter, type Station, type Weather };

let stations: readonly Station[] = [];
let loading: Promise<readonly Station[]> | null = null;

/** 📝️ Makes stations known by their ids. */
export function registerStations(list: readonly Station[]): void {
  stations = list;
}

/** 📥️ Loads the reference stations once; the page that draws plants as authored never does. */
export function loadStations(): Promise<readonly Station[]> {
  if (stations.length > 0) return Promise.resolve(stations);
  loading ??= import("../../../../🗂️catalog/🌍️climate/🔣️.json").then(({ default: document }) => {
    registerStations((document as unknown as ClimateDocument).stations);
    return stations;
  }, (error: unknown) => {
    loading = null;
    throw error;
  });
  return loading;
}

/** 🔎️ A known station by id. */
export const stationOf = (id: Slug | undefined): Station | undefined => (id === undefined ? undefined : stations.find((station) => station.id === id));

/** 🔎️ The station a written place names: its id, or the beginning of exactly one id (`frankfurt`). */
export function stationNamed(at: string): Station | undefined {
  const begun = stations.filter((station) => station.id.startsWith(`${at}-`));
  return stationOf(at as Slug) ?? (begun.length === 1 ? begun[0] : undefined);
}

/** ❓️ Whether a written place names a station rather than coordinates, so the stations must be loaded to read it. */
export const namesStation = (at: string | null | undefined): boolean => typeof at === "string" && /^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(at.trim()) && /[a-z]/u.test(at);

/** 🌤️ A normal day in the open: nothing set against the normals. */
export const NORMAL_WEATHER: Weather = { anomalyK: 0, rainShare: 1, irrigated: false, shelter: "open" };

/** 📏️ The bounds of every number a reader sets. */
export const LIMITS = { latitude: [-90, 90], longitude: [-180, 180], elevationM: [-430, 6000], day: [1, 365], anomalyK: [-10, 10], rainShare: [0, 3], rainMm: [0, 500], cloud: [0, 1], windMS: [0, 30], snowM: [0, 2] } as const satisfies Readonly<Record<string, readonly [number, number]>>;

const within = (value: number, [low, high]: readonly [number, number]): number => Math.min(Math.max(value, low), high);
const round = (value: number, places: number): number => Number(value.toFixed(places));
const finite = (value: unknown): value is number => typeof value === "number" && Number.isFinite(value);
const isShelter = (value: unknown): value is Shelter => (SHELTERS as readonly unknown[]).includes(value);

const MONTH_DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] as const;

/** 🗓️ The first day of year of every month, January first. */
export const MONTH_STARTS: readonly number[] = MONTH_DAYS.map((_, month) => MONTH_DAYS.slice(0, month).reduce((sum, days) => sum + days, 1));

/** 📅️ The month (0..11) a day of the year lies in. */
export const monthOfDay = (day: number): number => MONTH_STARTS.findLastIndex((start) => start <= day);

/** 📅️ The day of the year of a calendar date, the leap day counting as 28 February. */
export function dayOfDate(date: Date): number {
  return climateOrdinal({ month: date.getMonth() + 1, day: date.getDate() });
}

/** 🔄️ Aligns a calendar with the weather ordinal, preserving its year and hour. */
export function calendarAtDay(calendar: CivilCalendar, ordinal: number): CivilCalendar {
  if (climateOrdinal(calendar) === ordinal) return calendar;
  const date = new Date(Date.UTC(2001, 0, ordinal));
  return { ...calendar, month: date.getUTCMonth() + 1, day: date.getUTCDate() };
}

/** 🗓️ A day of the year in words: "14 May", "14. Mai". */
export function dateText(day: number, language: Language, month: "long" | "short" = "long"): string {
  const index = monthOfDay(day);
  return new Intl.DateTimeFormat(language === "de" ? "de-CH" : "en-GB", { day: "numeric", month, timeZone: "UTC" }).format(Date.UTC(2001, index, day - MONTH_STARTS[index]! + 1));
}

/** ⏭️ The same day of a neighbouring month, wrapping over the new year. */
export function shiftMonth(day: number, step: number): number {
  const month = monthOfDay(day);
  const target = (((month + step) % 12) + 12) % 12;
  return MONTH_STARTS[target]! + Math.min(day - MONTH_STARTS[month]!, MONTH_DAYS[target]! - 1);
}

/** 🔁️ A day wrapped into 1..365. */
export const wrapDay = (day: number): number => ((((day - 1) % 365) + 365) % 365) + 1;

/** 📍️ The place of a station. */
export const placeOfStation = (station: Station): Place => ({ latitude: station.at[1], longitude: station.at[0], elevationM: station.elevationM, station: station.id });

/** 📍️ A place inside its bounds. */
export const placeAt = (latitude: number, longitude: number, elevationM: number): Place => ({ latitude: round(within(latitude, LIMITS.latitude), 3), longitude: round(within(((((longitude + 180) % 360) + 360) % 360) - 180, LIMITS.longitude), 3), elevationM: Math.round(within(elevationM, LIMITS.elevationM)) });

/** 🌱️ The conditions a reader starts from: the first station, or the equator's prime meridian while there is none, on a day. */
export const startingConditions = (day: number, station: Station | undefined = stationOf("zurich" as Slug) ?? stations[0]): Conditions => ({ place: station === undefined ? placeAt(47.4, 8.5, 400) : placeOfStation(station), day, weather: NORMAL_WEATHER });

/** 🧼️ Reads conditions defensively; anything without a place and a day is `null`. */
export function sanitizeConditions(value: unknown): Conditions | null {
  if (typeof value !== "object" || value === null) return null;
  const { place, day, weather, calendar } = value as { readonly place?: Partial<Place>; readonly day?: unknown; readonly weather?: Partial<Weather>; readonly calendar?: unknown };
  if (place === undefined || !finite(place.latitude) || !finite(place.longitude) || !finite(day)) return null;
  const station = stationOf(place.station);
  const set = weather ?? {};
  const optional = (key: "rainMm" | "cloud" | "windMS" | "snowM"): Partial<Weather> => (finite(set[key]) ? { [key]: round(within(set[key]!, LIMITS[key]), 2) } : {});
  return {
    place: station === undefined ? { ...placeAt(place.latitude, place.longitude, finite(place.elevationM) ? place.elevationM : 0), ...(namesStation(place.station) ? { station: place.station! } : {}) } : placeOfStation(station),
    day: wrapDay(Math.round(day)),
    ...(validCalendar(calendar) ? { calendar: calendarAtDay(calendar, wrapDay(Math.round(day))) } : {}),
    weather: {
      anomalyK: round(within(finite(set.anomalyK) ? set.anomalyK : 0, LIMITS.anomalyK), 1),
      rainShare: round(within(finite(set.rainShare) ? set.rainShare : 1, LIMITS.rainShare), 2),
      ...optional("rainMm"),
      ...optional("cloud"),
      ...optional("windMS"),
      ...optional("snowM"),
      irrigated: set.irrigated === true,
      shelter: isShelter(set.shelter) ? set.shelter : "open",
    },
  };
}

/** 🔤️ The address parameters of conditions, in the order they are written. */
export const CONDITION_PARAMS = ["at", "day", "date", "hour", "occurrence", "dt", "rain", "rainmm", "cl", "ws", "snow", "irr", "shel"] as const;

/** 🏷️ One of {@link CONDITION_PARAMS}. */
export type ConditionParam = (typeof CONDITION_PARAMS)[number];

/** 📥️ The conditions of named values (address parameters, attributes, flags): `null` without a readable place. The place is a station id or `latitude,longitude,elevation`. */
export function readConditions(get: (name: ConditionParam) => string | null | undefined, today = 1): Conditions | null {
  const at = get("at");
  if (at === null || at === undefined || at.trim() === "") return null;
  const number = (name: ConditionParam): number | undefined => {
    const text = get(name);
    const value = text === null || text === undefined || text.trim() === "" ? Number.NaN : Number(text);
    return Number.isFinite(value) ? value : undefined;
  };
  const station = stationNamed(at);
  const match = /^(\d{4})-(\d{2})-(\d{2})$/u.exec(get("date") ?? "");
  const hourText = get("hour");
  const hour = number("hour");
  const occurrence = get("occurrence");
  const candidate = match === null || (hourText !== null && hourText !== undefined && hour === undefined) ? undefined : { year: Number(match[1]), month: Number(match[2]), day: Number(match[3]), hour: hour ?? 12, ...(occurrence === "earlier" || occurrence === "later" ? { occurrence } : {}) };
  const calendar = validCalendar(candidate) ? candidate : undefined;
  const [latitude, longitude, elevationM] = at.split(",").map(Number);
  if (station === undefined && !(finite(latitude) && finite(longitude))) return null;
  return sanitizeConditions({
    place: station === undefined ? { latitude, longitude, elevationM } : placeOfStation(station),
    day: number("day") ?? (calendar === undefined ? today : climateOrdinal(calendar)),
    calendar,
    weather: { anomalyK: number("dt"), rainShare: number("rain"), rainMm: number("rainmm"), cloud: number("cl") === undefined ? undefined : number("cl")! / 100, windMS: number("ws"), snowM: number("snow") === undefined ? undefined : number("snow")! / 100, irrigated: get("irr") === "1", shelter: get("shel") ?? "open" },
  });
}

/** 📤️ Writes conditions as named values, only what differs from a normal day: cloud in per cent, snow in centimetres. */
export function writeConditions(conditions: Conditions | null, set: (name: ConditionParam, value: string) => void): void {
  if (conditions === null) return;
  const { place, day, weather, calendar } = conditions;
  set("at", place.station ?? `${place.latitude},${place.longitude},${place.elevationM}`);
  set("day", String(day));
  if (calendar !== undefined) {
    set("date", `${calendar.year}-${String(calendar.month).padStart(2, "0")}-${String(calendar.day).padStart(2, "0")}`);
    set("hour", String(calendar.hour));
    if (calendar.occurrence !== undefined) set("occurrence", calendar.occurrence);
  }
  if (weather.anomalyK !== 0) set("dt", String(weather.anomalyK));
  if (weather.rainShare !== 1) set("rain", String(weather.rainShare));
  if (weather.rainMm !== undefined) set("rainmm", String(weather.rainMm));
  if (weather.cloud !== undefined) set("cl", String(Math.round(weather.cloud * 100)));
  if (weather.windMS !== undefined) set("ws", String(weather.windMS));
  if (weather.snowM !== undefined) set("snow", String(Math.round(weather.snowM * 100)));
  if (weather.irrigated) set("irr", "1");
  if (weather.shelter !== "open") set("shel", weather.shelter);
}

/** 🔑️ Equal conditions have equal keys; `""` is the plants as authored. */
export function conditionsKey(conditions: Conditions | null): string {
  const params = new URLSearchParams();
  writeConditions(conditions, (name, value) => params.set(name, value));
  return params.toString();
}

/** 🏷️ The season a file was made in: `tag` for its name, `text` for its metadata. */
export type SeasonLabel = { readonly tag: string; readonly text: Text };

/** 🏷️ Names conditions and the stage of a plant: `zurich-d135-bloom` and "Full bloom, 15 May, Zurich". */
export function seasonLabel(conditions: Conditions, stage?: { readonly id: string; readonly title: Text }): SeasonLabel {
  const { place, day } = conditions;
  const station = stationOf(place.station);
  const where = (language: Language): string => station?.title[language] ?? `${place.latitude}°, ${place.longitude}°`;
  const text = (language: Language): string => [stage?.title[language], dateText(day, language), where(language)].filter(Boolean).join(", ");
  return { tag: [place.station ?? `${place.latitude}_${place.longitude}`, `d${day}`, stage?.id].filter(Boolean).join("-"), text: { en: text("en"), de: text("de") } };
}

/** 🏘️ Name the local model hour in a browser house export. */
export function houseSeasonLabel(calendar: CivilCalendar, site: { readonly region: Text }): SeasonLabel {
  const civil = new Date(Date.UTC(calendar.year, calendar.month - 1, calendar.day, calendar.hour));
  const text = (language: Language): string => {
    const clock = new Intl.DateTimeFormat(language === "de" ? "de-CH" : "en-GB", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC", hourCycle: "h23" });
    return `${clock.format(civil)}${calendar.occurrence === "later" ? language === "de" ? " (zweites Vorkommen)" : " (later occurrence)" : ""} · ${site.region[language]}`;
  };
  return { tag: `site-${civilFileTag(calendar)}`, text: { en: text("en"), de: text("de") } };
}

/** 🍂️ A file name with the tag of the season before its extension. */
export const seasonedName = (filename: string, season: SeasonLabel | undefined): string => (season === undefined ? filename : filename.replace(/(?:\.(?:pose|clip))?\.[a-z0-9]+$/u, (extension) => `_${season.tag.replace(/[^A-Za-z0-9.-]+/gu, "-")}${extension}`));

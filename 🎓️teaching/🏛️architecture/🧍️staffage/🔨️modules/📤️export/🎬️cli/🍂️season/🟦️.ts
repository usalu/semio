/** 🍂️ The season flags of the command line: `--season-place <station | latitude,longitude,elevation> --season-day <1..365>` and `--season-anomaly <K> --season-rain <share> --season-rain-mm <mm> --season-occurrence <earlier|later> --season-cloud <%> --season-wind <m/s> --season-snow <cm> --season-watered <yes|no> --season-shelter <open|greenhouse|room>`, the names of the web address and the element. Plants and catalog houses are exported in season. Use `--season-place site` for a house's authored location.
 *
 * @see ../../../🌸️phenology/🟦️.ts — the calendar
 * @see ../../../🍂️season/🟦️.ts — the transform
 */
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { SHELTERS, type CivilCalendar, type ClimateDocument, type Conditions, type Place, type Shelter } from "../../../../🧬️schema/🌍️climate/🟦️.ts";
import type { HabitatDocument } from "../../../../🧬️schema/🌱️habitat/🟦️.ts";
import type { SeasonDocument } from "../../../../🧬️schema/🍂️season/🟦️.ts";
import type { Rendition } from "../../../../🧬️schema/🎭️style/🟦️.ts";
import type { Asset, Environment } from "../../../../🧬️schema/🟦️.ts";
import { getHouseSite } from "../../../🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseFinish, houseGardenSeason, outdoorActivity, withHouseContext } from "../../../🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { houseWeatherNormals } from "../../../🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { houseExteriorWeather, houseWeather } from "../../../🗂️catalog/🏠️house/🌦️weather/🟦️.ts";
import { climateAt, dailyClimate, environmentOf } from "../../../🌍️climate/🟦️.ts";
import { civilFileTag, climateOrdinal, validCalendar } from "../../../🌍️climate/📅️calendar/🟦️.ts";
import { houseSun } from "../../../🌍️climate/☀️solar/🟦️.ts";
import { yearOf } from "../../../🌸️phenology/🟦️.ts";
import { seasonedAsset, seasonedRendition } from "../../../🍂️season/🟦️.ts";
import { dayStateOf } from "../../../🍂️season/🗓️day/🟦️.ts";
import type { LoadedAsset } from "../../../🗂️catalog/📥️files/🟦️.ts";

/** 🚩️ The names of the season flags without their dashes. */
export const SEASON_FLAGS = ["place", "day", "date", "hour", "occurrence", "anomaly", "rain", "rain-mm", "cloud", "wind", "snow", "watered", "shelter"].map((name) => `season-${name}`);

/** 🧾️ The season a command asks for, the place still as written. */
export type SeasonRequest = { readonly place: string; readonly day: number; readonly calendar?: CivilCalendar; readonly anomalyK: number; readonly rainShare: number; readonly rainMm?: number; readonly cloud?: number; readonly windMS?: number; readonly snowM?: number; readonly irrigated: boolean; readonly shelter: Shelter };

const bad = (flag: string, value: string): Error => new Error(`--${flag} cannot be ${value}\n--${flag} kann nicht ${value} sein`);

/** 🔪️ Splits the season flags from the rest of a command line. */
export function splitSeasonFlags(argv: readonly string[]): { readonly rest: readonly string[]; readonly season?: SeasonRequest } {
  const rest: string[] = [];
  const values = new Map<string, string>();
  for (let index = 0; index < argv.length; index += 2) {
    const key = argv[index]!;
    if (key.startsWith("--") && SEASON_FLAGS.includes(key.slice(2)) && argv[index + 1] !== undefined) values.set(key.slice(9), argv[index + 1]!);
    else rest.push(...argv.slice(index, index + 2));
  }
  if (values.size === 0) return { rest };
  const number = (name: string, low: number, high: number): number | undefined => {
    const text = values.get(name);
    if (text === undefined) return undefined;
    const value = Number(text);
    if (text.trim() === "" || !(value >= low && value <= high)) throw bad(`season-${name}`, text);
    return value;
  };
  const place = values.get("place");
  const ordinal = number("day", 1, 365);
  const writtenDate = values.get("date");
  const hour = number("hour", 0, 23);
  if (place === undefined || (ordinal === undefined) === (writtenDate === undefined)) {
    throw new Error("a season needs --season-place and one of --season-day or --season-date\neine Jahreszeit braucht --season-place und genau eines von --season-day oder --season-date");
  }
  if (hour !== undefined && writtenDate === undefined) throw bad("season-hour", String(hour));
  const occurrence = values.get("occurrence");
  if (occurrence !== undefined && (writtenDate === undefined || (occurrence !== "earlier" && occurrence !== "later"))) throw bad("season-occurrence", occurrence);
  let calendar: CivilCalendar | undefined;
  if (writtenDate !== undefined) {
    const [year, month, day] = writtenDate.split("-").map(Number);
    const candidate = { year, month, day, hour: hour ?? 12, ...(occurrence === "earlier" || occurrence === "later" ? { occurrence } : {}) };
    if (!/^\d{4}-\d{2}-\d{2}$/.test(writtenDate) || !validCalendar(candidate)) throw bad("season-date", writtenDate);
    calendar = candidate;
  }
  const day = calendar === undefined ? Math.round(ordinal!) : climateOrdinal(calendar);
  const shelter = values.get("shelter") ?? "open";
  if (!(SHELTERS as readonly string[]).includes(shelter)) throw bad("season-shelter", shelter);
  const rainMm = number("rain-mm", 0, 500);
  const cloud = number("cloud", 0, 100);
  const windMS = number("wind", 0, 30);
  const snow = number("snow", 0, 200);
  return { rest, season: { place, day, ...(calendar && { calendar }), anomalyK: number("anomaly", -10, 10) ?? 0, rainShare: number("rain", 0, 3) ?? 1, ...(rainMm === undefined ? {} : { rainMm }), ...(cloud === undefined ? {} : { cloud: cloud / 100 }), ...(windMS === undefined ? {} : { windMS }), ...(snow === undefined ? {} : { snowM: snow / 100 }), irrigated: values.get("watered") === "yes", shelter: shelter as Shelter } };
}

const readJson = async <T>(path: string): Promise<T | null> => {
  try {
    return JSON.parse(await readFile(path, "utf8")) as T;
  } catch (error) {
    if ((error as { readonly code?: string }).code === "ENOENT") return null;
    throw error;
  }
};

/** 🍂️ What a season makes of a loaded asset: the asset and rendition to export, the air of the day and the tag of the file names. */
export type Seasoned = { readonly asset: Asset; readonly rendition?: Rendition; readonly environment: Environment; readonly tag: string };

/** 🍂️ Puts a loaded asset (and its rendition) into the season a command asks for, reading the stations, the habitat and the season file of the catalog at `root`. */
export async function seasonOf(root: string, loaded: LoadedAsset, request: SeasonRequest, rendition?: Rendition): Promise<Seasoned> {
  const climate = await readJson<ClimateDocument>(join(root, "🌍️climate", "🔣️.json"));
  if (climate === null) throw new Error(`the catalog ${root} has no climate stations\nder Katalog ${root} hat keine Klimastationen`);
  const site = loaded.asset.category === "houses" ? getHouseSite(loaded.asset.id) : undefined;
  const station = climate.stations.find((candidate) => candidate.id === request.place);
  const [latitude, longitude, elevationM = 0] = request.place.split(",").map(Number);
  const authoredPlace = request.place === "site" && site !== undefined ? { latitude: site.latitude, longitude: site.longitude, elevationM: site.elevationM } : undefined;
  if (authoredPlace === undefined && station === undefined && !(Number.isFinite(latitude) && Number.isFinite(longitude))) throw bad("season-place", request.place);
  const place: Place = authoredPlace ?? (station === undefined ? { latitude: latitude!, longitude: longitude!, elevationM } : { latitude: station.at[1], longitude: station.at[0], elevationM: station.elevationM, station: station.id });
  const { place: _written, day, calendar, ...weather } = request;
  if (calendar !== undefined && site === undefined) throw new Error("--season-date needs a house with an authored time zone\n--season-date braucht ein Haus mit zugewiesener Zeitzone");
  const conditions: Conditions = { place, day, weather: site === undefined ? weather : houseExteriorWeather(weather), ...(calendar && { calendar }) };
  const local = houseWeatherNormals(loaded.asset.id);
  const normals = (authoredPlace && local) || climateAt(climate.stations, place.longitude, place.latitude, place.elevationM);
  const zone = site?.timeZone;
  const exposure = calendar !== undefined && zone !== undefined ? { hour: calendar.hour, elevation: houseSun({ ...place, timeZone: zone }, calendar)?.elevation ?? -90 } : undefined;
  const environment = environmentOf(conditions, normals, exposure);
  const period = calendar === undefined ? `d${day}` : civilFileTag(calendar);
  const where = `${authoredPlace ? "site" : place.station ?? `${place.latitude}_${place.longitude}`}-${period}`;
  if (site !== undefined) {
    const month = calendar?.month ?? new Date(Date.UTC(2001, 0, day)).getUTCMonth() + 1;
    const siteNormals = local ?? (authoredPlace ? normals : climateAt(climate.stations, site.longitude, site.latitude, site.elevationM));
    const actual = dailyClimate(siteNormals, houseExteriorWeather(weather), day);
    const outside = houseWeather(weather, actual[day - 1]);
    const garden = houseGardenSeason(site, day, { normal: dailyClimate(siteNormals), actual });
    const daylight = calendar === undefined || (houseSun(site, calendar)?.elevation ?? -90) > 0;
    const finish = houseFinish(outside);
    const asset = withHouseContext(loaded.asset, month, outdoorActivity(month, calendar?.hour ?? 12, outside, daylight), finish, garden, outside.snowM);
    return { asset, ...(rendition && { rendition }), environment, tag: `${where}-${finish}` };
  }
  const folder = join(loaded.path, "..");
  const habitat = (await readJson<HabitatDocument>(join(folder, "🌱️habitat", "🔣️.json")))?.habitat;
  const season = (await readJson<SeasonDocument>(join(folder, "🍂️season", "🔣️.json")))?.season;
  if (habitat === undefined || season === undefined) return { asset: loaded.asset, ...(rendition && { rendition }), environment, tag: where };
  const days = dailyClimate(normals, weather, day);
  const state = dayStateOf(habitat, yearOf(habitat, days, place.latitude), days, day);
  return { asset: seasonedAsset(loaded.asset, season, state), ...(rendition && { rendition: seasonedRendition(rendition, loaded.asset, season, state) }), environment, tag: `${where}-${state.stage}` };
}

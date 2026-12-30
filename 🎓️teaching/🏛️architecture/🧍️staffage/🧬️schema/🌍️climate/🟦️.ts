/** 🌍️ Typed twin of `🧬️schema/🌍️climate/🔣️.json` (`semio.staffage-climate/v1`): the reference stations, the land outline and the reader's place, day and weather.
 *
 * Schema-first: the JSON file is the source of truth; this module restates every `$defs` entry under the same name with `readonly` fields and no runtime dependency.
 *
 * @see ./🔣️.json — the normative contract
 * @see https://community.wmo.int/en/activity-areas/climate-services/climate-products-and-initiatives/wmo-climatological-normals — monthly normals
 */
import type { ParameterSource, Reference, Slug, Text } from "../🟦️.ts";

/** 🔖️ The document version of the climate files. */
export const CLIMATE_SCHEMA_VERSION = "semio.staffage-climate/v1" as const;

/** 🗓️ Twelve monthly values, January first. */
export type Monthly = readonly [number, number, number, number, number, number, number, number, number, number, number, number];

/** 🧭️ A point `[longitude, latitude]` in degrees, east and north positive. */
export type LonLat = readonly [number, number];

/** 📈️ Monthly weather normals for daily climate and the thermal environment. */
export type WeatherNormals = {
  readonly minC: Monthly;
  readonly maxC: Monthly;
  readonly precipitationMm: Monthly;
  readonly relativeHumidity: Monthly;
  readonly windMS: Monthly;
  readonly cloud: Monthly;
};

/** 🌡️ Station normals include the annual extreme minimum used for hardiness. */
export type Normals = WeatherNormals & { readonly extremeMinC: number };

/** 📡️ A reference station: a named place with its normals. */
export type Station = { readonly id: Slug; readonly title: Text; readonly country: Text; readonly at: LonLat; readonly elevationM: number; readonly normals: Normals; readonly source: ParameterSource; readonly reference: Slug };

/** 📄️ The station file `🗂️catalog/🌍️climate/🔣️.json`. */
export type ClimateDocument = { readonly $schema: string; readonly version: typeof CLIMATE_SCHEMA_VERSION; readonly stations: readonly Station[]; readonly references: readonly Reference[] };

/** 🗺️ The land outline `🗂️catalog/🗺️world/🔣️.json`: closed rings of land and of the lakes cut out of it, without the repeated first point, and the mean ground elevation of land cells of `cellDeg` degrees, row 0 at 90° north, column 0 at 180° west, `null` over water. */
export type WorldDocument = { readonly $schema: string; readonly version: typeof CLIMATE_SCHEMA_VERSION; readonly land: readonly (readonly LonLat[])[]; readonly lakes: readonly (readonly LonLat[])[]; readonly elevation: { readonly cellDeg: number; readonly rows: readonly (readonly (number | null)[])[] }; readonly references: readonly Reference[] };

/** 📍️ Where a plant stands: a point with its ground elevation in metres and, when chosen from the list, the station. */
export type Place = { readonly latitude: number; readonly longitude: number; readonly elevationM: number; readonly station?: Slug };

/** 🏡️ The protection of a plant: `open` ground, a `greenhouse` kept free of frost, or a heated `room`. */
export const SHELTERS = ["open", "greenhouse", "room"] as const;

/** 🏡️ One of {@link SHELTERS}. */
export type Shelter = (typeof SHELTERS)[number];

/** 🌦️ What a reader sets against the normals: `anomalyK` shifts every temperature of the year, `rainShare` scales the precipitation of the year (1 normal), and `rainMm`, `cloud`, `windMS` and `snowM` (lying snow) replace the normal of the day when present. */
export type Weather = { readonly anomalyK: number; readonly rainShare: number; readonly rainMm?: number; readonly cloud?: number; readonly windMS?: number; readonly snowM?: number; readonly irrigated: boolean; readonly shelter: Shelter };

/** 🗓️ The conditions a season is evaluated for: a place, a day of the year 1..365 and the weather. */
export type CivilCalendar = { readonly year: number; readonly month: number; readonly day: number; readonly hour: number; readonly occurrence?: "earlier" | "later" };
export type Conditions = { readonly place: Place; readonly day: number; readonly weather: Weather; readonly calendar?: CivilCalendar };

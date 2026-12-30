/// <reference types="vite/client" />
/** 🍂️ The one door to the season engines, loaded only when the reader sets conditions or opens their panel: the climate of a place, the year of a plant, its state on a day, its verdict and the season files, each memoised by what it depends on.
 *
 * @see ../../../../../🔨️modules/🌍️climate/🟦️.ts — climate, daily weather, environment
 * @see ../../../../../🔨️modules/🌸️phenology/🟦️.ts — calendar and suitability
 * @see ../../../../../🔨️modules/🍂️season/🟦️.ts — the transform
 */
import type { Asset, Environment, Slug } from "@teaching/staffage";
import { getHouseSite } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseExteriorWeather } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🟦️.ts";
import { houseWeatherNormals } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { houseSun } from "../../../../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import type { Habitat, HabitatDocument } from "../../../../../🧬️schema/🌱️habitat/🟦️.ts";
import type { ClimateDocument, Normals, Place, Weather, WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import type { Rendition } from "../../../../../🧬️schema/🎭️style/🟦️.ts";
import type { Season, SeasonDocument } from "../../../../../🧬️schema/🍂️season/🟦️.ts";
import { climateAt, dailyClimate, dayLengthHours, weatherDay, environmentOf as environmentAt, type DayClimate } from "../../../../../🔨️modules/🌍️climate/🟦️.ts";
import { yearOf, type PlantYear } from "../../../../../🔨️modules/🌸️phenology/🟦️.ts";
import { suitabilityOf, type HabitatSuitability } from "../../../../../🔨️modules/🌸️phenology/🌍️suitability/🟦️.ts";
import { courseAt } from "../../../../../🔨️modules/🍂️season/🎚️state/🟦️.ts";
import { dayStateOf } from "../../../../../🔨️modules/🍂️season/🗓️day/🟦️.ts";
import { seasonedAsset, seasonedRendition, type SeasonState } from "../../../../../🔨️modules/🍂️season/🟦️.ts";
import { unpackDocument, type PackedDocument } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { registerStations, type Conditions, type Station } from "../🟦️.ts";
import { rememberOrigin } from "../🧬️origin/🟦️.ts";

export { dayLengthHours, seasonedRendition, type DayClimate, type PlantYear, type SeasonState, type HabitatSuitability };

const assetOfPath = (path: string): Slug => path.replaceAll("️", "").split("/").at(-3)!.replace(/^[^a-z]+/u, "") as Slug;

const habitatDocuments = import.meta.glob<HabitatDocument>("../../../../../🗂️catalog/*/*/🌱️habitat/🔣️.json", { eager: true, import: "default" });
const habitats = new Map<Slug, Habitat>(Object.entries(habitatDocuments).map(([path, document]) => [assetOfPath(path), document.habitat]));

const seasonModules = import.meta.glob<PackedDocument>("../../../../../🗂️catalog/*/*/🍂️season/🔣️.json", { query: "?staffage-season", import: "default" });
const seasonLoaders = new Map<Slug, () => Promise<Season>>(Object.entries(seasonModules).map(([path, load]) => [assetOfPath(path), () => load().then((packed) => unpackDocument<SeasonDocument>(packed)).then((document) => document.season)]));
const seasons = new Map<Slug, Promise<Season | null>>();

const extraHabitats = new Map<Slug, Habitat>();
const stationDocuments = import.meta.glob<ClimateDocument>("../../../../../🗂️catalog/🌍️climate/🔣️.json", { eager: true, import: "default" });
let stationList: readonly Station[] = Object.values(stationDocuments)[0]?.stations ?? [];
registerStations(stationList);

/** 🧪️ Replaces the catalog's stations, habitats and seasons (tests and hosts with their own catalog). */
export function provideSeasonCatalog(catalog: { readonly stations?: readonly Station[]; readonly habitats?: readonly Habitat[]; readonly seasons?: readonly Season[] }): void {
  if (catalog.stations !== undefined) registerStations((stationList = catalog.stations));
  for (const habitat of catalog.habitats ?? []) extraHabitats.set(habitat.asset, habitat);
  for (const season of catalog.seasons ?? []) seasons.set(season.asset, Promise.resolve(season));
  places.clear();
}

/** 📡️ The stations climate is interpolated from. */
export const stations = (): readonly Station[] => stationList;

/** 🌱️ The habitat of a plant, `undefined` for everything else. */
export const habitatOf = (asset: Slug): Habitat | undefined => extraHabitats.get(asset) ?? habitats.get(asset);

/** 📥️ The season file of a plant, `null` while it has none. A failed read is forgotten. */
export function loadSeason(asset: Slug): Promise<Season | null> {
  let season = seasons.get(asset);
  if (season === undefined) {
    season = seasonLoaders.get(asset)?.() ?? Promise.resolve(null);
    seasons.set(asset, season);
    void season.catch(() => seasons.delete(asset));
  }
  return season;
}

/** 🌍️ The climate of a place under a weather: its normals and the 365 days. */
export type SiteClimate<N extends WeatherNormals = Normals> = { readonly normals: N; readonly days: readonly DayClimate[] };

const places = new Map<string, SiteClimate<WeatherNormals>>();
const PLACES_KEPT = 64;

/** 🌍️ The climate of a place, memoised by place and weather. */
export function siteClimate(place: Place, weather: Weather): SiteClimate;
export function siteClimate(place: Place, weather: Weather, local: WeatherNormals | undefined, selectedDay?: number): SiteClimate<WeatherNormals>;
export function siteClimate(place: Place, weather: Weather, local?: WeatherNormals, selectedDay?: number): SiteClimate<WeatherNormals> {
  const key = JSON.stringify([place.latitude, place.longitude, place.elevationM, weather, local, weatherDay(weather, selectedDay)]);
  let site = places.get(key);
  if (site === undefined) {
    const normals = local ?? climateAt(stationList, place.longitude, place.latitude, place.elevationM);
    places.set(key, (site = { normals, days: dailyClimate(normals, weather, selectedDay) }));
    if (places.size > PLACES_KEPT) places.delete(places.keys().next().value!);
  }
  return site;
}

/** 🌡️ The air of the thermal view at the measured solar angle or the standard noon reference. */
export const conditionsEnvironment = (conditions: Conditions, exposure?: Parameters<typeof environmentAt>[2], local?: WeatherNormals): Environment => environmentAt(conditions, siteClimate(conditions.place, conditions.weather, local).normals, exposure);

/** 🏘️ The place of a building of the catalog, which keeps its own whatever the reader set. */
export type AirSite = { readonly latitude: number; readonly longitude: number; readonly elevationM: number; readonly timeZone: string };

/** 🌬️ The air a figure's thermal view is solved in under the conditions: a building at its own place under the sun of the calendar hour, everything else at the reader's place; `undefined` while no climate is known. */
export function airOf(conditions: Conditions, site?: AirSite, local?: WeatherNormals): Environment | undefined {
  if (!local && stationList.length === 0) return undefined;
  if (site === undefined) return conditionsEnvironment(conditions);
  const calendar = conditions.calendar;
  const exposure = calendar === undefined ? undefined : { hour: calendar.hour, elevation: houseSun(site, calendar)?.elevation ?? -90 };
  const { latitude, longitude, elevationM } = site;
  return conditionsEnvironment({ ...conditions, place: { latitude, longitude, elevationM }, weather: houseExteriorWeather(conditions.weather) }, exposure, local);
}

/** 🌬️ {@link airOf} for an asset of the catalog by its id. */
export const assetAir = (asset: Slug, conditions: Conditions): Environment | undefined => airOf(conditions, getHouseSite(asset), houseWeatherNormals(asset));

const years = new WeakMap<readonly DayClimate[], WeakMap<Habitat, PlantYear>>();

/** 🗓️ The year of a plant under a climate, memoised. */
export function yearFor(habitat: Habitat, site: SiteClimate<WeatherNormals>, latitude: number): PlantYear {
  let byHabitat = years.get(site.days);
  if (byHabitat === undefined) years.set(site.days, (byHabitat = new WeakMap()));
  let year = byHabitat.get(habitat);
  if (year === undefined) byHabitat.set(habitat, (year = yearOf(habitat, site.days, latitude)));
  return year;
}

/** 🎚️ The state of a plant on the day of the conditions. */
export function seasonStateOf(habitat: Habitat, conditions: Conditions): SeasonState {
  const site = siteClimate(conditions.place, conditions.weather, undefined, conditions.day);
  return dayStateOf(habitat, yearFor(habitat, site, conditions.place.latitude), site.days, conditions.day);
}

/** ⚖️ The verdict of a place for a plant under a weather. */
export function verdictFor(habitat: Habitat, place: Place, weather: Weather): HabitatSuitability {
  const site = siteClimate(place, weather);
  return suitabilityOf(habitat, site.normals, site.days, weather, place);
}

/** 🗺️ The verdict at one cell of a map, computed without keeping the climate of the cell. */
export function verdictAt(habitat: Habitat, place: Place, weather: Weather): HabitatSuitability["verdict"] {
  const normals = climateAt(stationList, place.longitude, place.latitude, place.elevationM);
  return suitabilityOf(habitat, normals, dailyClimate(normals, weather), weather, place).verdict;
}

/** 🍂️ The plant in a state, remembered with its origin so workers and keys can name it. */
export function seasonedPlant(asset: Asset, season: Season, state: SeasonState): Asset {
  const seasoned = seasonedAsset(asset, season, state);
  rememberOrigin(seasoned, { base: asset, season, state });
  return seasoned;
}

/** 🎭️ A rendition in a state. */
export const seasonedStyle = (rendition: Rendition, asset: Asset, season: Season, state: SeasonState): Rendition => seasonedRendition(rendition, asset, season, state);

/** 🎨️ What a stage of the year shows most, and the colour the season file dresses it in. */
export type StageTint = { readonly kind: "flower" | "fruit" | "leaf" | "bare"; readonly colour: string };

const KINDS: readonly { readonly kind: StageTint["kind"]; readonly names: RegExp; readonly atLeast: number }[] = [
  { kind: "flower", names: /flower|blossom|catkin|bloom|petal|panicle|raceme|corymb|spike|plume|tassel/u, atLeast: 0.2 },
  { kind: "fruit", names: /fruit|seed|cone|berr|drupe|pod|acorn|key|capsule|windfall/u, atLeast: 0.25 },
  { kind: "leaf", names: /leaf|leaves|needle|blade|frond|foliage|tuft|rosette|flush|shoot|spray|tussock|candle|culm|stem|cane/u, atLeast: 0.15 },
  { kind: "bare", names: /bark|wood|twig|bud|limb|stick|whip|spur|leader|stalk|stub/u, atLeast: 0 },
];
const NOT_SHOWN = /snow|litter|compost|fallen/u;

const tints = new WeakMap<Season, Map<string, StageTint | undefined>>();

/** 🎨️ The tint of a stage: flowers before fruit before leaves before bare wood, each in its own colour; `undefined` when the season names none. */
export function stageTint(asset: Asset, season: Season, stage: string): StageTint | undefined {
  let byStage = tints.get(season);
  if (byStage === undefined) tints.set(season, (byStage = new Map()));
  if (byStage.has(stage)) return byStage.get(stage);
  const body = season.stages.find((entry) => entry.stage === stage);
  const colourOf = (material: Slug | undefined): string | undefined => (material === undefined ? undefined : (season.materials.find((entry) => entry.id === material)?.colour ?? season.colours[material] ?? asset.materials.find((entry) => entry.id === material)?.colour));
  const shown = body === undefined ? [] : [
    ...season.tissues.map((tissue) => ({ id: tissue.id, look: body.tissues[tissue.id], own: tissue.materials[0] })),
    ...season.parts.map((part) => ({ id: part.id, look: body.parts[part.id], own: part.scales["100"].body[0]?.material ?? part.scales["50"].body[0]?.material })),
  ].flatMap(({ id, look, own }) => {
    if (look === undefined || NOT_SHOWN.test(id)) return [];
    const material = typeof look.material === "string" ? look.material : (look.material?.[0] ?? own);
    const colour = colourOf(material);
    return colour === undefined ? [] : [{ id, colour, weight: courseAt(look.share, 0.5) * courseAt(look.size, 0.5) }];
  });
  let tint: StageTint | undefined;
  for (const { kind, names, atLeast } of KINDS) {
    const best = shown.filter((entry) => names.test(entry.id) && entry.weight >= atLeast && entry.weight > 0).sort((a, b) => b.weight - a.weight)[0];
    if (best === undefined) continue;
    tint = { kind, colour: best.colour };
    break;
  }
  byStage.set(stage, tint);
  return tint;
}

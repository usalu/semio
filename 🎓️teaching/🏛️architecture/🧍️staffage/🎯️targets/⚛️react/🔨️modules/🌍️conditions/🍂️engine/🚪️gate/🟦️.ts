/** 🚪️ The lazy entry of the season engine, shared by the React hooks and the custom element: the engine is loaded once, and only when somebody has conditions.
 *
 * @see ../🟦️.ts — the engine
 */
import { authoredScales, type Asset, type Environment, type Slug } from "@teaching/staffage";
import { derivedAsset, ensureAssetVolumes, isIndexedAsset } from "../../../📚️catalog/🧩️parts/🧱️asset.ts";
import { NORMAL_WEATHER, type Conditions } from "../../🟦️.ts";
import { getHouseSite } from "../../../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseExteriorWeather } from "../../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🟦️.ts";
import { houseWeatherNormals } from "../../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { houseCalendar, houseScene } from "../../../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { dailyClimate, environmentOf } from "../../../../../../🔨️modules/🌍️climate/🟦️.ts";
import { climateOrdinal } from "../../../../../../🔨️modules/🌍️climate/📅️calendar/🟦️.ts";
import { houseSun } from "../../../../../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";

/** 🚪️ The lazily loaded engine module. */
export type Engine = typeof import("../🟦️.ts");

let engine: Engine | null = null;
let loading: Promise<Engine> | null = null;
const listeners = new Set<() => void>();

/** 🔎️ The engine if it is loaded. */
export const loadedEngine = (): Engine | null => engine;

/** 👂️ Hears when the engine arrives. */
export const subscribeEngine = (listener: () => void): (() => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

/** 📥️ Loads the engine once; a failed load is tried again next time. */
export function loadEngine(): Promise<Engine> {
  loading ??= import("../🟦️.ts").then((module) => {
    engine = module;
    for (const listener of [...listeners]) listener();
    return module;
  }, (error: unknown) => {
    loading = null;
    throw error;
  });
  return loading;
}

/** 🌬️ The air of the conditions for an asset, the engine loaded on the way. */
export async function seasonAirFigure(asset: Slug, conditions: Conditions): Promise<Environment | undefined> {
  const site = getHouseSite(asset), normals = houseWeatherNormals(asset);
  if (site === undefined || normals === undefined) return (await loadEngine()).assetAir(asset, conditions);
  const calendar = conditions.calendar;
  const exposure = calendar === undefined ? undefined : { hour: calendar.hour, elevation: houseSun(site, calendar)?.elevation ?? -90 };
  return environmentOf({ ...conditions, place: site, weather: houseExteriorWeather(conditions.weather) }, normals, exposure);
}

/** 🍂️ A plant in the conditions, everything it needs loaded on the way; anything without a habitat or a season file is returned unchanged. */
export async function seasonFigure(asset: Asset, conditions: Conditions): Promise<Asset> {
  const site = asset.category === "houses" ? getHouseSite(asset.id) : undefined;
  if (site !== undefined) {
    const normals = houseWeatherNormals(asset.id);
    const calendar = houseCalendar(conditions.day, conditions.calendar);
    const weather = houseExteriorWeather(conditions.weather);
    const day = climateOrdinal(calendar);
    const engine = normals === undefined ? await loadEngine() : null;
    const climate = normals !== undefined ? { normal: dailyClimate(normals, NORMAL_WEATHER), actual: dailyClimate(normals, weather, day) } : engine && engine.stations().length > 0 ? { normal: engine.siteClimate(site, NORMAL_WEATHER).days, actual: engine.siteClimate(site, weather, undefined, day).days } : undefined;
    return derivedAsset(asset, houseScene(asset, site, calendar, weather, climate));
  }
  if (asset.category !== "vegetation") return asset;
  const loaded = await loadEngine();
  const habitat = loaded.habitatOf(asset.id);
  const season = habitat === undefined ? null : await loaded.loadSeason(asset.id);
  if (habitat === undefined || season === null || loaded.stations().length === 0) return asset;
  if (isIndexedAsset(asset)) await ensureAssetVolumes(asset, authoredScales(asset.volumes));
  return loaded.seasonedPlant(asset, season, loaded.seasonStateOf(habitat, conditions));
}

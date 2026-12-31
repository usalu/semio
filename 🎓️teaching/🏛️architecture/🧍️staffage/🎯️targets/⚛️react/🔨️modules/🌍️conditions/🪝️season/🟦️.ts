import { weatherDay } from "../../../../../🔨️modules/🌍️climate/🟦️.ts";
/** 🪝️ What a figure needs from the conditions: the engine once it is loaded, the seasoned asset and styling of a plant, and the air of the thermal view. The old picture stays until the new one is there, and a fast change of the day is coalesced by React's deferred value.
 *
 * @see ../🍂️engine/🟦️.ts — the engine
 */
import { useDeferredValue, useEffect, useMemo, useState, useSyncExternalStore } from "react";
import type { Asset, Environment, Slug, Styling, Text } from "@teaching/staffage";
import { authoredScales } from "@teaching/staffage";
import type { Habitat } from "../../../../../🧬️schema/🌱️habitat/🟦️.ts";
import { derivedAsset, ensureAssetVolumes, isIndexedAsset } from "../../📚️catalog/🧩️parts/🧱️asset.ts";
import { houseGardenSeason, withHouseContext, withHouseStyle } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { getHouseSite } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseSceneAppearance } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { useHouseCalendar } from "../☀️solar/🎛️controls.tsx";
import { houseExteriorWeather } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🟦️.ts";
import { houseWeatherNormals } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { climateOrdinal } from "../../../../../🔨️modules/🌍️climate/📅️calendar/🟦️.ts";
import type { CivilCalendar, WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { conditionsKey, NORMAL_WEATHER, seasonLabel, type Conditions } from "../🟦️.ts";
import { useConditions, useSeasonAir } from "../📡️live/🟦️.ts";
import { captionedAsset, originOf } from "../🧬️origin/🟦️.ts";
import { loadEngine, loadedEngine, subscribeEngine, type Engine } from "../🍂️engine/🚪️gate/🟦️.ts";
import type { SeasonState } from "../🍂️engine/🟦️.ts";

export type { Engine };

/** 🪝️ The engine, `null` while it is not loaded; `wanted` starts loading it. */
export function useEngine(wanted: boolean): Engine | null {
  const loaded = useSyncExternalStore(subscribeEngine, loadedEngine, () => null);
  useEffect(() => {
    if (wanted && loadedEngine() === null) void loadEngine().catch(() => undefined);
  }, [wanted]);
  return loaded;
}

/** 🍂️ A figure in the conditions: the asset and styling to draw, the state of the plant and its stage, and whether a newer picture is still on its way. */
export type Seasoned = { readonly asset: Asset; readonly styling: Styling | undefined; readonly houseCalendar?: CivilCalendar; readonly habitat?: Habitat; readonly state?: SeasonState; readonly stage?: Text; readonly pending: boolean; readonly failure?: string };

/** 🪝️ The seasoned figure of an asset: unchanged without conditions, for anything but a plant and while its season file is missing. */
export function useSeasoned(asset: Asset, styling?: Styling, captions?: boolean): Seasoned;
export function useSeasoned(asset: Asset | undefined, styling?: Styling, captions?: boolean): Omit<Seasoned, "asset"> & { readonly asset: Asset | undefined };
export function useSeasoned(asset: Asset | undefined, styling?: Styling, captions = false): Omit<Seasoned, "asset"> & { readonly asset: Asset | undefined } {
  const [live] = useConditions();
  const conditions = useDeferredValue(live);
  const plant = asset?.category === "vegetation";
  const site = asset?.category === "houses" ? getHouseSite(asset.id) : undefined;
  const normals = asset?.id === undefined ? undefined : houseWeatherNormals(asset.id);
  const [selected] = useHouseCalendar(site);
  const date = useMemo(() => selected, [site, selected?.year, selected?.month, selected?.day, selected?.hour, selected?.occurrence]);
  const loaded = useEngine(site !== undefined || (plant && conditions !== null));
  const weather = useMemo(() => site === undefined ? conditions?.weather : houseExteriorWeather(conditions?.weather), [site, conditions?.weather]);
  const sceneDate = useDeferredValue(date);
  const ordinal = sceneDate && climateOrdinal(sceneDate);
  const climate = useMemo(() => {
    if (!site || !weather || !loaded || (!normals && loaded.stations().length === 0)) return undefined;
    const { latitude, longitude, elevationM } = site;
    const place = { latitude, longitude, elevationM };
    return {
      normal: loaded.siteClimate(place, NORMAL_WEATHER, normals).days,
      actual: loaded.siteClimate(place, weather, normals, ordinal).days,
    };
  }, [site, weather, loaded, normals, weather === undefined ? undefined : weatherDay(weather, ordinal)]);
  const garden = useMemo(() => site && ordinal ? houseGardenSeason(site, ordinal, climate) : undefined, [site, ordinal, climate]);
  const appearance = site && sceneDate ? houseSceneAppearance(site, sceneDate, weather, climate, garden, normals) : undefined;
  const house = useMemo(() => asset && appearance ? derivedAsset(asset, withHouseContext(asset, appearance.month, appearance.staffage, appearance.finish, appearance.garden, appearance.snowM)) : undefined, [asset, appearance?.month, appearance?.activity, appearance?.staffage.outfit, appearance?.staffage.umbrella, appearance?.staffage.covered, appearance?.finish, appearance?.snowM, appearance?.garden.key]);
  const [made, setMade] = useState<{ readonly base: Asset; readonly key: string; readonly seasoned: Seasoned } | null>(null);
  const habitat = plant ? loaded?.habitatOf(asset!.id) : undefined;
  const active = conditions !== null && habitat !== undefined;
  const wanted = useMemo((): { readonly key: string; readonly state?: SeasonState; readonly failure?: string } | null => {
    if (!active) return null;
    try {
      const state = loaded!.seasonStateOf(habitat!, conditions!);
      return { state, key: loaded!.stations().length === 0 ? "" : `${state.stage} ${state.progress} ${state.snow} ${state.drought} ${state.frost}` };
    } catch (error) {
      return { failure: error instanceof Error ? error.message : String(error), key: conditionsKey(conditions) };
    }
  }, [active, loaded, habitat, conditions === null ? "" : conditionsKey(conditions)]);
  const key = wanted === null ? "" : `${wanted.key} ${styling?.style.id ?? ""}`;
  useEffect(() => {
    if (wanted === null || asset === undefined) return;
    let current = true;
    const at = wanted.state?.stage;
    const stage = habitat!.calendar.find((entry) => entry.id === at)?.title;
    const done = (seasoned: Seasoned): void => void (current && setMade({ base: asset, key, seasoned }));
    if (wanted.state === undefined) {
      done({ asset, styling, habitat: habitat!, pending: false, failure: wanted.failure });
      return;
    }
    const state = wanted.state;
    void (async () => {
      const season = await loaded!.loadSeason(asset.id);
      if (season === null) return done({ asset, styling, habitat: habitat!, state, ...(stage && { stage }), pending: false });
      if (isIndexedAsset(asset)) await ensureAssetVolumes(asset, authoredScales(asset.volumes));
      if (!current) return;
      const seasoned = loaded!.seasonedPlant(asset, season, state);
      const styled = styling?.rendition === undefined ? styling : { style: styling.style, rendition: loaded!.seasonedStyle(styling.rendition, asset, season, state) };
      done({ asset: seasoned, styling: styled, habitat: habitat!, state, ...(stage && { stage }), pending: false });
    })().catch((error: unknown) => done({ asset, styling, habitat: habitat!, state, pending: false, failure: error instanceof Error ? error.message : String(error) }));
    return () => {
      current = false;
    };
  }, [asset, styling, key]);
  const drawn = useMemo(() => {
    const unchanged = { asset: house ?? asset, styling: house && styling ? withHouseStyle(house, styling) : styling, pending: site !== undefined && loaded === null, ...(house && sceneDate && { houseCalendar: sceneDate }) };
    if (!plant || conditions === null) return unchanged;
    if (loaded === null) return { ...unchanged, pending: true };
    if (wanted === null) return unchanged;
    if (made === null || made.base !== asset) return { ...unchanged, habitat: habitat!, pending: true };
    return made.key === key ? made.seasoned : { ...made.seasoned, pending: true };
  }, [asset, house, styling, sceneDate, plant, conditions === null, loaded, wanted === null, made, key]);
  const behind = plant && live !== conditions;
  return useMemo(() => {
    const seasoned: Omit<Seasoned, "asset"> & { readonly asset: Asset | undefined } = behind ? { ...drawn, pending: true } : drawn;
    if (!captions || conditions === null || seasoned.asset === undefined || seasoned.state === undefined) return seasoned;
    const label = seasonLabel(conditions, seasoned.stage === undefined ? undefined : { id: seasoned.state.stage, title: seasoned.stage });
    return { ...seasoned, asset: captionedAsset(seasoned.asset, label.text, seasoned.stage) };
  }, [drawn, behind, captions, conditions === null ? "" : conditionsKey(conditions)]);
}

/** ⏲️ `flag` once it has held for a while, so a quick answer shows no progress hint. */
export function useLate(flag: boolean, afterMs = 300): boolean {
  const [late, setLate] = useState(false);
  useEffect(() => {
    if (!flag) return setLate(false);
    const timer = setTimeout(() => setLate(true), afterMs);
    return () => clearTimeout(timer);
  }, [flag, afterMs]);
  return flag && late;
}

/** 🌬️ The air of the thermal view from the conditions when the reader asked for it, else nothing. */
export function useSeasonEnvironment(site?: { readonly latitude: number; readonly longitude: number; readonly elevationM: number; readonly timeZone: string }, normals?: WeatherNormals): Environment | undefined {
  const [conditions] = useConditions();
  const [follow] = useSeasonAir();
  const loaded = useEngine(follow && conditions !== null);
  return useMemo(() => {
    if (!follow || conditions === null || loaded === null) return undefined;
    return loaded.airOf(conditions, site, normals);
  }, [follow, loaded, site, normals, conditions === null ? "" : conditionsKey(conditions)]);
}

/** 🌿️ The verdicts under which a plant counts as able to grow at a place in the open. */
export const GROWING: readonly string[] = ["native", "thrives", "marginal"];

/** 🔎️ Whether a plant can grow at the reader's place; `undefined` without conditions or while the engine loads. */
export function useGrowsHere(wanted: boolean): ((asset: Slug) => boolean) | undefined {
  const [conditions] = useConditions();
  const loaded = useEngine(wanted && conditions !== null);
  return useMemo(() => {
    if (!wanted || conditions === null || loaded === null || loaded.stations().length === 0) return undefined;
    return (asset: Slug): boolean => {
      const habitat = loaded.habitatOf(asset);
      return habitat !== undefined && GROWING.includes(loaded.verdictFor(habitat, conditions.place, conditions.weather).verdict);
    };
  }, [wanted, loaded, conditions === null ? "" : conditionsKey(conditions)]);
}

/** 🌳️ Many figures at once, one plant after the other so the page stays responsive: every plant seasoned, everything else unchanged; `pending` while the figures are not yet those of the conditions. */
export function useSeasonedAssets<T extends Asset | undefined>(assets: ReadonlyMap<string, T>): { readonly assets: ReadonlyMap<string, T>; readonly pending: boolean } {
  const [live] = useConditions();
  const conditions = useDeferredValue(live);
  const plants = [...assets.values()].filter((asset): asset is T & Asset => asset?.category === "vegetation");
  const loaded = useEngine(plants.length > 0 && conditions !== null);
  const [made, setMade] = useState<{ readonly wanted: string; readonly assets: ReadonlyMap<Asset, Asset> }>(() => ({ wanted: "", assets: new Map() }));
  const key = conditions === null ? "" : conditionsKey(conditions);
  const wanted = `${key} ${plants.map((asset) => asset.id).join()}`;
  useEffect(() => {
    if (conditions === null || loaded === null) return;
    let current = true;
    const next = new Map<Asset, Asset>();
    void (async () => {
      for (const asset of loaded.stations().length === 0 ? [] : plants) {
        const habitat = loaded.habitatOf(asset.id);
        const season = habitat === undefined ? null : await loaded.loadSeason(asset.id).catch(() => null);
        if (season === null) continue;
        if (isIndexedAsset(asset)) await ensureAssetVolumes(asset, authoredScales(asset.volumes));
        if (!current) return;
        next.set(asset, loaded.seasonedPlant(asset, season, loaded.seasonStateOf(habitat!, conditions)));
      }
    })()
      .catch(() => undefined)
      .finally(() => current && setMade({ wanted, assets: next }));
    return () => {
      current = false;
    };
  }, [loaded, wanted]);
  const seasoned = useMemo(() => (conditions === null ? assets : new Map([...assets].map(([id, asset]) => [id, asset === undefined ? asset : ((made.assets.get(asset) ?? asset) as T)]))), [assets, made, key]);
  return { assets: seasoned, pending: live !== null && plants.length > 0 && (live !== conditions || made.wanted !== wanted) };
}

/** 🎭️ The stylings of seasoned figures: the rendition of a seasoned plant is put into the same stage and weather. */
export function seasonedStylings(assets: ReadonlyMap<string, Asset | undefined>, stylings: ReadonlyMap<string, Styling>): ReadonlyMap<string, Styling> {
  return new Map([...stylings].map(([id, styling]) => {
    const seasoned = assets.get(id);
    const origin = seasoned === undefined ? undefined : originOf(seasoned);
    return [id, origin === undefined || styling.rendition === undefined || loadedEngine() === null ? styling : { style: styling.style, rendition: loadedEngine()!.seasonedStyle(styling.rendition, origin.base, origin.season, origin.state) }];
  }));
}

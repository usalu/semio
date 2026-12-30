/** 🧬️ Where a seasoned asset came from: the authored asset, its season and the state. A worker that already holds the authored asset makes the seasoned one itself instead of receiving a copy, and every cache that names an asset by id also names its season.
 *
 * @see ../../🧮️pipeline/🏁️drawing/🟦️.ts — the worker that reads it
 */
import type { Asset, Text } from "@teaching/staffage";
import { houseContextTag } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import type { Season } from "../../../../../🧬️schema/🍂️season/🟦️.ts";
import type { SeasonState } from "../../../../../🔨️modules/🍂️season/🟦️.ts";

/** 🧬️ The parts a seasoned asset is made of. */
export type SeasonOrigin = { readonly base: Asset; readonly season: Season; readonly state: SeasonState };

const origins = new WeakMap<Asset, SeasonOrigin>();

/** 📝️ Remembers the origin of a seasoned asset. */
export const rememberOrigin = (seasoned: Asset, origin: SeasonOrigin): void => void (seasoned !== origin.base && origins.set(seasoned, origin));

/** 🔎️ The origin of a seasoned asset, `undefined` for an asset as authored. */
export const originOf = (asset: Asset): SeasonOrigin | undefined => origins.get(asset);

/** 🏷️ What the season adds to the name of an asset in a cache key or a file name: `<stage>-<progress>-<snow><drought><frost>`, `""` as authored. */
export function seasonTag(asset: Asset): string {
  if (asset.category === "houses") return houseContextTag(asset);
  const state = origins.get(asset)?.state;
  return state === undefined ? "" : `${state.stage}-${Math.round(state.progress * 8)}-${Math.round(state.snow * 8)}${Math.round(state.drought * 8)}${Math.round(state.frost * 8)}`;
}

const captioned = new WeakMap<Asset, Map<string, Asset>>();
const LABELS_KEPT = 8;

/** 🪧️ The asset whose poses and clips are named with the stage, date and place (`where`), so that every caption, file and description says which season it shows: "Seed filling, 28 August, Frankfurt · Wind sway". */
export function captionedAsset(asset: Asset, where: Text, stage: Text | undefined): Asset {
  let byWhere = captioned.get(asset);
  if (byWhere === undefined) captioned.set(asset, (byWhere = new Map()));
  const key = `${where.en}|${where.de}`;
  let made = byWhere.get(key);
  if (made !== undefined) return made;
  const named = (title: Text): Text => {
    const one = (language: "en" | "de"): string => {
      const own = title[language];
      const rest = stage !== undefined && own.startsWith(stage[language]) ? own.slice(stage[language].length).replace(/^[,\s]+/u, "") : own;
      return rest === "" ? where[language] : `${where[language]} · ${rest}`;
    };
    return { en: one("en"), de: one("de") };
  };
  made = { ...asset, poses: asset.poses.map((pose) => ({ ...pose, title: named(pose.title) })), clips: asset.clips.map((clip) => ({ ...clip, title: named(clip.title) })) };
  const origin = origins.get(asset);
  if (origin !== undefined) origins.set(made, origin);
  byWhere.set(key, made);
  if (byWhere.size > LABELS_KEPT) byWhere.delete(byWhere.keys().next().value!);
  return made;
}

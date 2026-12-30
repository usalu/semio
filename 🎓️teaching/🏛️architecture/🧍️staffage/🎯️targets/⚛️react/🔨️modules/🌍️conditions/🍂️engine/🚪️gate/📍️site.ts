/** 📍️ Read standalone element conditions with an authored house site. */
import type { Asset } from "@teaching/staffage";
import { localCivilCalendar } from "../../../../../../🔨️modules/🌍️climate/📅️calendar/🟦️.ts";
import { getHouseSite } from "../../../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { readConditions, type ConditionParam, type Conditions } from "../../🟦️.ts";

/** 🏡️ Interpret season-at=site for a catalog house, otherwise read ordinary conditions. */
export function readElementConditions(get: (name: ConditionParam) => string | null, asset: Asset, instant: Date = new Date()): Conditions | null {
  const at = get("at");
  if (at !== "site") return readConditions(get);
  const site = asset.category === "houses" ? getHouseSite(asset.id) : undefined;
  if (site === undefined) return null;
  const local = get("date") === null && get("day") === null ? localCivilCalendar(site.timeZone, instant) : undefined;
  const date = local === undefined ? undefined : `${local.year}-${String(local.month).padStart(2, "0")}-${String(local.day).padStart(2, "0")}`;
  return readConditions((name) => name === "at" ? [site.latitude, site.longitude, site.elevationM].join(",") : name === "date" && date !== undefined ? date : get(name));
}

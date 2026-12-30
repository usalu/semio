/** 🏡️ Prepare a house scene from its authored site, civil time and outdoor conditions. */
import type { Asset } from "../../../../../🧬️schema/🟦️.ts";
import type { CivilCalendar } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { climateOrdinal } from "../../../../🌍️climate/📅️calendar/🟦️.ts";
import { houseSun } from "../../../../🌍️climate/☀️solar/🟦️.ts";
import type { DayClimate } from "../../../../🌍️climate/🟦️.ts";
import type { HousePhenologyClimate, HouseSite } from "../../🌍️context/🟦️.ts";
import { houseWeather, type HouseWeather } from "../../🌦️weather/🟦️.ts";
import { houseFinish, houseGardenSeason, outdoorActivity, withHouseContext } from "../🟦️.ts";

/** 📅️ Resolve a civil date for an ordinal day when no date was supplied. */
export function houseCalendar(day: number, calendar?: CivilCalendar): CivilCalendar {
  if (calendar !== undefined) return calendar;
  const date = new Date(Date.UTC(2001, 0, day));
  return { year: 2001, month: date.getUTCMonth() + 1, day: date.getUTCDate(), hour: 12 };
}

/** 🌤️ Resolve the visible weather, activity and garden bands of a house scene. */
export function houseSceneAppearance(site: HouseSite, calendar: CivilCalendar, weather?: HouseWeather, climate?: HousePhenologyClimate & { readonly actual: readonly DayClimate[] }, garden?: ReturnType<typeof houseGardenSeason>) {
  const day = climateOrdinal(calendar);
  const outside = houseWeather(weather, climate?.actual[day - 1]);
  const daylight = (houseSun(site, calendar)?.elevation ?? -90) > 0;
  return { month: calendar.month, activity: outdoorActivity(calendar.month, calendar.hour, outside, daylight), finish: houseFinish(outside), garden: garden ?? houseGardenSeason(site, day, climate) };
}

/** 🌳️ Apply local planting, outdoor activity and weathered materials to a house. */
export function houseScene(asset: Asset, site: HouseSite, calendar: CivilCalendar, weather?: HouseWeather, climate?: HousePhenologyClimate & { readonly actual: readonly DayClimate[] }): Asset {
  const appearance = houseSceneAppearance(site, calendar, weather, climate);
  return withHouseContext(asset, appearance.month, appearance.activity, appearance.finish, appearance.garden);
}

/** 🏡️ Prepare a house scene from its authored site, civil time and outdoor conditions. */
import type { Asset } from "../../../../../🧬️schema/🟦️.ts";
import type { CivilCalendar, WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { climateOrdinal } from "../../../../🌍️climate/📅️calendar/🟦️.ts";
import { houseSun } from "../../../../🌍️climate/☀️solar/🟦️.ts";
import { dayTemperatureAtHour, type DayClimate } from "../../../../🌍️climate/🟦️.ts";
import { houseSiteId, type HousePhenologyClimate, type HouseSite } from "../../🌍️context/🟦️.ts";
import { houseWeather, type HouseWeather } from "../../🌦️weather/🟦️.ts";
import { houseWeatherNormals } from "../../🌦️weather/🌍️normals/🟦️.ts";
import { houseFinish, houseGardenSeason, withHouseContext } from "../🟦️.ts";
import { houseStaffageAt } from "../👥️staffage/🟦️.ts";

/** 📅️ Resolve a civil date for an ordinal day when no date was supplied. */
export function houseCalendar(day: number, calendar?: CivilCalendar): CivilCalendar {
  if (calendar !== undefined) return calendar;
  const date = new Date(Date.UTC(2001, 0, day));
  return { year: 2001, month: date.getUTCMonth() + 1, day: date.getUTCDate(), hour: 12 };
}

/** 🌤️ Resolve the visible weather, activity and garden bands of a house scene. */
export function houseSceneAppearance(site: HouseSite, calendar: CivilCalendar, weather?: HouseWeather, climate?: HousePhenologyClimate & { readonly actual: readonly DayClimate[] }, garden?: ReturnType<typeof houseGardenSeason>, normals?: WeatherNormals) {
  const day = climateOrdinal(calendar);
  const actual = climate?.actual[day - 1];
  const outside = houseWeather(weather, actual);
  const minC = normals?.minC[calendar.month - 1], maxC = normals?.maxC[calendar.month - 1];
  const temperature = actual ?? (minC === undefined || maxC === undefined ? undefined : { minC, maxC, meanC: (minC + maxC) / 2 + (weather?.anomalyK ?? 0) });
  const elevation = houseSun(site, calendar)?.elevation ?? -90;
  const finish = houseFinish(outside);
  const staffage = houseStaffageAt(calendar.month, calendar.hour, {
    weather: outside, houseId: houseSiteId(site), daylight: elevation > 0, twilight: elevation >= -6 && elevation <= 0,
    temperatureC: temperature === undefined ? undefined : dayTemperatureAtHour(temperature, calendar.hour),
  });
  return { month: calendar.month, activity: staffage.activity, staffage, finish, snowM: finish === "snow" ? outside.snowM : 0, garden: garden ?? houseGardenSeason(site, day, climate) };
}

/** 🌳️ Apply local planting, outdoor activity and weathered materials to a house. */
export function houseScene(asset: Asset, site: HouseSite, calendar: CivilCalendar, weather?: HouseWeather, climate?: HousePhenologyClimate & { readonly actual: readonly DayClimate[] }): Asset {
  const appearance = houseSceneAppearance(site, calendar, weather, climate, undefined, houseWeatherNormals(asset.id));
  return withHouseContext(asset, appearance.month, appearance.staffage, appearance.finish, appearance.garden, appearance.snowM);
}

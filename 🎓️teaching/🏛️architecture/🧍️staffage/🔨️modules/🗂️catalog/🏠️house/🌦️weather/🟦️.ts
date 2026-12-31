/** 🌦️ The weather inputs shared by a house scene and its headless export. */
import type { Weather } from "../../../../🧬️schema/🌍️climate/🟦️.ts";
import { NORMAL_WEATHER, type DayClimate } from "../../../🌍️climate/🟦️.ts";

/** 🌤️ The outdoor weather of a house, using normals without a selection and independent of plant shelter. */
export const houseExteriorWeather = (weather: Weather = NORMAL_WEATHER): Weather => weather.shelter === "open" ? weather : { ...weather, shelter: "open" };

export type HouseWeather = Pick<Weather, "rainShare" | "rainMm" | "windMS" | "snowM"> & Partial<Pick<Weather, "anomalyK">>;
type LocalDay = Pick<DayClimate, "windMS" | "snowM"> & Partial<Pick<DayClimate, "rainMm">>;

/** 🧤 Resolve outdoor weather, preserving explicit overrides including zero. */
export function houseWeather(overrides?: HouseWeather, day?: LocalDay): HouseWeather {
  return {
    rainShare: overrides?.rainShare ?? 1,
    windMS: overrides?.windMS ?? day?.windMS,
    snowM: overrides?.snowM ?? day?.snowM,
    rainMm: overrides?.rainMm ?? day?.rainMm,
  };
}

/** 🗓️ The state of a plant on a day of a simulated year: its stage and progress from the calendar, and how strong snow, drought and frost are that day.
 *
 * Lying snow of 15 cm counts in full, drought is the share of half a month's need of rain that the last 30 days miss, and frost damage is how far the coldest night of the last week lies below the limit of the plant, full at 3 K.
 *
 * @see ../../🌸️phenology/🟦️.ts — the calendar
 */
import type { Habitat } from "../../../🧬️schema/🌱️habitat/🟦️.ts";
import type { DayClimate } from "../../🌍️climate/🟦️.ts";
import type { PlantYear } from "../../🌸️phenology/🟦️.ts";
import { quantised, type SeasonState } from "../🎚️state/🟦️.ts";

/** 🎚️ The snow depth that counts in full, the days of rain drought looks back, and the degrees below the limit and the nights frost looks at. */
export const DAY_STATE = { fullSnowM: 0.15, droughtDays: 30, frostK: 3, frostNights: 7 } as const;

const share = (value: number): number => Math.min(1, Math.max(0, value));

/** 🎚️ The quantised state of a plant on a day 1..365 of the year of its weather. */
export function dayStateOf(habitat: Pick<Habitat, "climate">, year: Pick<PlantYear, "stageAt">, days: readonly DayClimate[], day: number): SeasonState {
  const { stage, progress } = year.stageAt(day);
  const back = (offset: number): DayClimate => days[(((day - 1 - offset) % 365) + 365) % 365]!;
  const past = (length: number): readonly DayClimate[] => Array.from({ length }, (_, offset) => back(offset));
  const soilMm = past(DAY_STATE.droughtDays).reduce((sum, entry) => sum + entry.soilMm, 0);
  const coldest = Math.min(...past(DAY_STATE.frostNights).map((entry) => entry.minC));
  const need = habitat.climate.precipitationMm[0] / 24;
  return quantised({ stage, progress, snow: share(back(0).snowM / DAY_STATE.fullSnowM), drought: need > 0 ? share(1 - soilMm / need) : 0, frost: share((habitat.climate.limitC - coldest) / DAY_STATE.frostK) });
}

/** 🌍️ Individually authored European sites for the house catalog.
 *
 * @see ./🧬️schema/🔣️.json
 */
import profiles from "./🔣️.json";

type Text = Readonly<{ en: string; de: string }>;
type PlantHabit = "deciduous" | "evergreen" | "grass" | "forb";
export type HousePlantRole = "tree" | "shrub" | "grass" | "flower" | "groundcover" | "accent";

export type HousePlant = Readonly<{
  scientificName: string;
  name: Text;
  habit: PlantHabit;
  matureHeight: number;
  matureSpread: number;
  summerColor: string;
  autumnColor: string;
  winterColor: string;
  flowerColor: string;
  bloomMonths: readonly number[];
  foliageCycle?: "spring-bulb";
}>;

export type HouseSite = Readonly<{
  region: Text;
  country: string;
  latitude: number;
  longitude: number;
  elevationM: number;
  timeZone: string;
  northAzimuth: number;
  viewAzimuth: number;
  outlook: Readonly<{ eye: readonly [number, number, number]; depressionDeg: number; verticalFovDeg?: number; label: Text; support: string }>;
  view: Text;
  siting: Text;
  garden: Readonly<{ scheme: Text; plants: Readonly<Record<HousePlantRole, HousePlant>> }>;
  references: readonly string[];
}>;

const sites = profiles as unknown as Readonly<Record<string, HouseSite>>;
const siteIds = new Map(Object.entries(sites).map(([id, site]) => [site, id]));

/** 🗺️ Catalog identity for a site from the authored house profiles. */
export const houseSiteId = (site: HouseSite): string | undefined => siteIds.get(site);

/** 🧭️ Resolve a house site by its catalog identifier. */
export function getHouseSite(id: string): HouseSite | undefined {
  return Object.hasOwn(sites, id) ? sites[id] : undefined;
}

/** 👁️ Resolve the principal view as a unit vector in the house's XZ ground plane. */
export function houseViewVector(site: HouseSite): readonly [x: number, z: number] {
  const bearing = (site.viewAzimuth - site.northAzimuth) * Math.PI / 180;
  return [Math.sin(bearing), -Math.cos(bearing)];
}

/** 🌡️ A normal year and a selected-weather year at the site; the means follow non-leap ordinal days. */
export type HousePhenologyClimate = { readonly normal: readonly { readonly meanC: number }[]; readonly actual: readonly { readonly meanC: number }[] };

/** 🌱️ A bounded visual estimate for one taxon and day. */
export type HousePlantState = { readonly color: string; readonly foliage: number; readonly flowering: boolean; readonly flowerProgress: number };

const STARTS = [1, 32, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335] as const;
const MONTH_LENGTHS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] as const;
const clamp = (n: number, low: number, high: number): number => Math.max(low, Math.min(high, n));
const step = (n: number): number => Math.round(clamp(n, 0, 1) * 4) / 4;
const validClimate = (climate: HousePhenologyClimate | undefined): climate is HousePhenologyClimate =>
  climate !== undefined && climate.normal.length === 365 && climate.actual.length === 365 && climate.normal.every((day) => Number.isFinite(day.meanC)) && climate.actual.every((day) => Number.isFinite(day.meanC));

/** 🌡️ Finds the selected-weather day closest to the reference accumulated warmth, bounded to 28 days. */
export function housePhenologyShift(start: number, climate?: HousePhenologyClimate): number {
  if (!validClimate(climate) || !Number.isInteger(start) || start < 1 || start > 365) return 0;
  let target = 0;
  for (let d = 0; d < start; d++) target += Math.max(0, climate.normal[d]!.meanC - 5);
  if (target <= 0) return 0;
  let total = 0, best = start, difference = Infinity;
  for (let d = 1; d <= Math.min(365, start + 28); d++) {
    total += Math.max(0, climate.actual[d - 1]!.meanC - 5);
    if (d < Math.max(1, start - 28)) continue;
    const distance = Math.abs(total - target);
    if (distance < difference || (distance === difference && Math.abs(d - start) < Math.abs(best - start))) {
      best = d;
      difference = distance;
    }
  }
  return best - start;
}

type Timing = { readonly start: number; readonly end: number; readonly autumn: number };
const timings = new WeakMap<HousePhenologyClimate, WeakMap<HousePlant, Timing>>();

function timing(plant: HousePlant, climate?: HousePhenologyClimate): Timing {
  const prior = climate === undefined ? undefined : timings.get(climate)?.get(plant);
  if (prior !== undefined) return prior;
  const months = plant.bloomMonths;
  const first = months.length === 0 ? 4 : Math.min(...months);
  const last = months.length === 0 ? 5 : Math.max(...months);
  const reference = STARTS[first - 1]!;
  const shift = housePhenologyShift(reference, climate);
  let autumn = 280;
  if (validClimate(climate)) {
    autumn = 305;
    for (let day = 244; day <= 305; day++) {
      let total = 0;
      for (let i = day - 7; i < day; i++) total += climate.actual[i]!.meanC;
      if (total / 7 < 10) { autumn = day; break; }
    }
  }
  const value = { start: reference + shift, end: STARTS[last - 1]! + MONTH_LENGTHS[last - 1]! - 1 + shift, autumn };
  if (climate !== undefined) {
    let byPlant = timings.get(climate);
    if (byPlant === undefined) { byPlant = new WeakMap(); timings.set(climate, byPlant); }
    byPlant.set(plant, value);
  }
  return value;
}

function blend(from: string, to: string, amount: number): string {
  const a = Number.parseInt(from.slice(1), 16), b = Number.parseInt(to.slice(1), 16);
  const channel = (offset: number): number => Math.round(((a >> offset) & 255) * (1 - amount) + ((b >> offset) & 255) * amount);
  return `#${[16, 8, 0].map((offset) => channel(offset).toString(16).padStart(2, "0")).join("")}`;
}

/** 🌱️ Estimates taxon-specific flowering and seasonal foliage at a non-leap day, optionally shifted by site weather.
 *
 * @see ./🧬️schema/🔣️phenology.schema.json
 * @see https://www.usanpn.org/news/article/testing-predictive-power-accumulated-heat-spring-phenology
 */
export function housePlantSeasonAtDay(_site: HouseSite, plant: HousePlant, day: number, climate?: HousePhenologyClimate): HousePlantState {
  const current = Number.isFinite(day) ? ((Math.round(day) - 1) % 365 + 365) % 365 + 1 : 1;
  const { start, end, autumn } = timing(plant, climate);
  const relative = start - 45 < 1 && current > 320 ? current - 365 : current;
  const rise = step((relative - (start - 45)) / 30);
  const fallStart = plant.foliageCycle === "spring-bulb" ? end + 42 : autumn;
  const fade = step((relative - fallStart) / (plant.foliageCycle === "spring-bulb" ? 28 : 42));
  const leaf = step(rise * (1 - fade));
  const foliage = plant.habit === "evergreen" ? 1 : plant.habit === "grass" || (plant.habit === "forb" && plant.foliageCycle !== "spring-bulb") ? step(0.25 + 0.75 * leaf) : leaf;
  const flowerProgress = plant.bloomMonths.length === 0 || current < start || current > end ? 0 : step(Math.min((current - start + 1) / 14, (end - current + 1) / 14));
  const color = plant.habit === "evergreen" ? plant.summerColor : blend(blend(blend(plant.winterColor, plant.summerColor, rise), plant.autumnColor, step(fade * 2)), plant.winterColor, step((fade - 0.5) * 2));
  return { color, foliage, flowering: flowerProgress > 0, flowerProgress };
}


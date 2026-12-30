/** 🌍️ Suitability of a place for a plant: the climate envelope of its habitat against a year of weather, its native regions, its hardiness zone and the days it can be planted.
 *
 * @see ../../../🧬️schema/🌱️habitat/🟦️.ts — the envelope
 * @see https://planthardiness.ars.usda.gov/ — the hardiness zones of the annual extreme minimum
 */
import type { LonLat, Normals, Place, Weather } from "../../../🧬️schema/🌍️climate/🟦️.ts";
import type { Habitat, Region } from "../../../🧬️schema/🌱️habitat/🟦️.ts";
import type { Text } from "../../../🧬️schema/🟦️.ts";
import { CLIMATE_MODEL, MONTH_DAYS, type DayClimate } from "../../🌍️climate/🟦️.ts";
import { chillWeight, yearOf } from "../🟦️.ts";

/** 🎚️ How far beyond a limit a plant is still marginal, and the largest spacing of a plant that fits a greenhouse. */
export const MARGINS = { hardinessK: 3, summerK: 2, chillShare: 0.2, warmthShare: 0.15, rainShare: 0.25, winterK: 1, shelterSpacingM: 3 } as const;

/** 🏜️ How the rain a plant needs shrinks in a cool climate, where less water evaporates: the limit times (mean annual temperature + 10) / (`fullAtC` + 10), never above one nor below `floor`. The temperature term is that of de Martonne's aridity index P / (T + 10).
 *
 * @see https://rdrr.io/cran/ClimInd/man/mai.html — the index of de Martonne
 */
export const WATER_DEMAND = { fullAtC: 10, floor: 0.5 } as const;

/** ⚖️ The verdicts from best to worst. */
export const VERDICTS = ["native", "thrives", "marginal", "sheltered-only", "unsuitable"] as const;

/** ⚖️ One of {@link VERDICTS}. */
export type Verdict = (typeof VERDICTS)[number];

/** 🚩️ The limits a place can violate, in the order they are judged, each with the short name to list it by. */
export const REASON_TITLES = {
  hardiness: { en: "Winter too cold", de: "Winter zu kalt" },
  chill: { en: "Too little chill", de: "Zu wenig Kältereiz" },
  "winter-warm": { en: "Winter too warm", de: "Winter zu warm" },
  warmth: { en: "Too little warmth", de: "Zu wenig Wärme" },
  "summer-cool": { en: "Summer too cool", de: "Sommer zu kühl" },
  "summer-hot": { en: "Summer too hot", de: "Sommer zu heiß" },
  "rain-low": { en: "Too dry", de: "Zu trocken" },
  "rain-high": { en: "Too wet", de: "Zu nass" },
  indoor: { en: "Not a house plant", de: "Keine Zimmerpflanze" },
} as const satisfies Record<string, Text>;

/** 🚩️ One of {@link REASON_CODES}. */
export type ReasonCode = keyof typeof REASON_TITLES;

/** 🚩️ Every code a {@link Reason} can carry. */
export const REASON_CODES = Object.keys(REASON_TITLES) as readonly ReasonCode[];

/** 💬️ A violated limit with the value of the place and the limit of the plant. */
export type Reason = { readonly code: ReasonCode; readonly message: Text; readonly value: number; readonly limit: number };

/** 🌱️ A run of days on which a way of planting is allowed; `from` > `to` spans the new year. */
export type PlantingSpan = { readonly planting: string; readonly from: number; readonly to: number };

/** 🌍️ The judgement of a place for a plant; `plantingDays` is computed when first read. */
export type HabitatSuitability = { readonly verdict: Verdict; readonly reasons: readonly Reason[]; readonly hardinessZone: string; readonly plantingDays: readonly PlantingSpan[] };

/** 📍️ Whether a point lies in a closed ring of longitude and latitude (even-odd rule in the plane of the map). */
export function inRing(ring: readonly LonLat[], longitude: number, latitude: number): boolean {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const a = ring[i]!;
    const b = ring[j]!;
    if (a[1] > latitude !== b[1] > latitude && longitude < ((b[0] - a[0]) * (latitude - a[1])) / (b[1] - a[1]) + a[0]) inside = !inside;
  }
  return inside;
}

/** 🗺️ The kind of region a point lies in, native before naturalised before cultivated. */
export function regionKindAt(regions: readonly Region[], longitude: number, latitude: number): Region["kind"] | undefined {
  for (const kind of ["native", "naturalised", "cultivated"] as const) if (regions.some((region) => region.kind === kind && inRing(region.ring, longitude, latitude))) return kind;
  return undefined;
}

/** 🏷️ The USDA hardiness zone, `1a` to `13b`, of a mean annual extreme minimum in °C. */
export function hardinessZoneOf(extremeMinC: number): string {
  const half = Math.min(25, Math.max(0, Math.floor((extremeMinC * 1.8 + 32 + 60) / 5 + 1e-9)));
  return `${Math.floor(half / 2) + 1}${half % 2 === 0 ? "a" : "b"}`;
}

type Facts = { readonly chillDays: number; readonly warmthK: number; readonly warmestMonthC: number; readonly coldestMonthC: number; readonly meanC: number; readonly rainMm: number; readonly soilMm: number; readonly minC: number };

const prepared = new WeakMap<readonly DayClimate[], Facts>();

/** 🧮️ The yearly figures of 365 days, computed once per year of weather. */
export function factsOf(days: readonly DayClimate[]): Facts {
  let facts = prepared.get(days);
  if (facts) return facts;
  let chillDays = 0;
  let warmthK = 0;
  let rainMm = 0;
  let soilMm = 0;
  let minC = Infinity;
  let warmestMonthC = -Infinity;
  let coldestMonthC = Infinity;
  let meanSumC = 0;
  for (let day = 0, month = 0; month < 12; month++) {
    let sum = 0;
    for (let k = 0; k < MONTH_DAYS[month]!; k++, day++) {
      const now = days[day]!;
      sum += now.meanC;
      meanSumC += now.meanC;
      chillDays += chillWeight(now.meanC);
      warmthK += Math.max(0, now.meanC - 5);
      rainMm += now.rainMm;
      soilMm += now.soilMm;
      minC = Math.min(minC, now.minC);
    }
    warmestMonthC = Math.max(warmestMonthC, sum / MONTH_DAYS[month]!);
    coldestMonthC = Math.min(coldestMonthC, sum / MONTH_DAYS[month]!);
  }
  facts = { chillDays, warmthK, warmestMonthC, coldestMonthC, meanC: meanSumC / 365, rainMm, soilMm, minC };
  prepared.set(days, facts);
  return facts;
}

const TEXTS: Record<ReasonCode, (value: string, limit: string) => Text> = {
  hardiness: (v, l) => ({ en: `Winters reach ${v} °C; the plant survives down to ${l} °C.`, de: `Die Winter erreichen ${v} °C; die Pflanze übersteht bis ${l} °C.` }),
  chill: (v, l) => ({ en: `Only ${v} chill days a year; the plant needs ${l} to break dormancy.`, de: `Nur ${v} Kältetage im Jahr; die Pflanze braucht ${l}, um aus der Ruhe zu erwachen.` }),
  "winter-warm": (v, l) => ({ en: `The coldest month averages ${v} °C; the plant needs a winter rest with at most ${l} °C.`, de: `Der kälteste Monat erreicht im Mittel ${v} °C; die Pflanze braucht eine Winterruhe mit höchstens ${l} °C.` }),
  warmth: (v, l) => ({ en: `The warmth sum is ${v} K·d; the plant needs ${l} K·d.`, de: `Die Wärmesumme beträgt ${v} K·d; die Pflanze braucht ${l} K·d.` }),
  "summer-cool": (v, l) => ({ en: `The warmest month averages ${v} °C; the plant needs at least ${l} °C.`, de: `Der wärmste Monat erreicht im Mittel ${v} °C; die Pflanze braucht mindestens ${l} °C.` }),
  "summer-hot": (v, l) => ({ en: `The warmest month averages ${v} °C; the plant bears at most ${l} °C.`, de: `Der wärmste Monat erreicht im Mittel ${v} °C; die Pflanze verträgt höchstens ${l} °C.` }),
  "rain-low": (v, l) => ({ en: `${v} mm of rain a year; without watering the plant needs ${l} mm.`, de: `${v} mm Niederschlag im Jahr; ohne Gießen braucht die Pflanze ${l} mm.` }),
  "rain-high": (v, l) => ({ en: `${v} mm of rain a year; the plant bears at most ${l} mm.`, de: `${v} mm Niederschlag im Jahr; die Pflanze verträgt höchstens ${l} mm.` }),
  indoor: () => ({ en: "This plant does not live in a room.", de: "Diese Pflanze gedeiht nicht im Zimmer." }),
};

function plantingSpans(habitat: Habitat, days: readonly DayClimate[], latitude: number): PlantingSpan[] {
  const year = habitat.planting.some((way) => way.stages) ? yearOf(habitat, days, latitude) : undefined;
  return habitat.planting.flatMap((way) => {
    const spans: { planting: string; from: number; to: number }[] = [];
    for (let day = 1; day <= 365; day++) {
      const mean = days[day - 1]!.meanC;
      if (mean < way.meanC[0] || mean > way.meanC[1] || (way.stages && !way.stages.includes(year!.stageAt(day).stage))) continue;
      const last = spans[spans.length - 1];
      if (last?.to === day - 1) last.to = day;
      else spans.push({ planting: way.id, from: day, to: day });
    }
    if (spans.length > 1 && spans[0]!.from === 1 && spans[spans.length - 1]!.to === 365) spans[0]!.from = spans.pop()!.from;
    return spans;
  });
}

/** ⚖️ Judges a place for a plant: `normals` of the place, `days` = `dailyClimate(normals, weather)`. */
export function suitabilityOf(habitat: Habitat, normals: Normals, days: readonly DayClimate[], weather: Weather, place: Place): HabitatSuitability {
  const facts = factsOf(days);
  const { climate } = habitat;
  const open = weather.shelter === "open";
  const extremeC = weather.shelter === "room" ? facts.minC : weather.shelter === "greenhouse" ? Math.max(CLIMATE_MODEL.greenhouse.floorC, normals.extremeMinC + weather.anomalyK) : normals.extremeMinC + weather.anomalyK;
  const reasons: Reason[] = [];
  let beyond = false;
  let cold = true;
  const violate = (code: ReasonCode, value: number, limit: number, band: number, isCold: boolean, digits = 0): void => {
    reasons.push({ code, value, limit, message: TEXTS[code](value.toFixed(digits), limit.toFixed(digits)) });
    if (Math.abs(value - limit) <= band) return;
    beyond = true;
    cold &&= isCold;
  };
  if (extremeC < climate.hardinessC) violate("hardiness", extremeC, climate.hardinessC, MARGINS.hardinessK, true, 1);
  if (facts.chillDays < climate.chillDays) violate("chill", facts.chillDays, climate.chillDays, MARGINS.chillShare * climate.chillDays, false);
  if (facts.coldestMonthC > climate.coldestMonthC) violate("winter-warm", facts.coldestMonthC, climate.coldestMonthC, MARGINS.winterK, false, 1);
  if (facts.warmthK < climate.warmthK) violate("warmth", facts.warmthK, climate.warmthK, MARGINS.warmthShare * climate.warmthK, true);
  if (facts.warmestMonthC < climate.warmestMonthC[0]) violate("summer-cool", facts.warmestMonthC, climate.warmestMonthC[0], MARGINS.summerK, true, 1);
  if (facts.warmestMonthC > climate.warmestMonthC[1]) violate("summer-hot", facts.warmestMonthC, climate.warmestMonthC[1], MARGINS.summerK, false, 1);
  const [atTenC, wet] = climate.precipitationMm;
  const dry = atTenC * Math.min(1, Math.max(WATER_DEMAND.floor, (facts.meanC + 10) / (WATER_DEMAND.fullAtC + 10)));
  if (facts.soilMm < dry) violate("rain-low", facts.soilMm, dry, MARGINS.rainShare * dry, false);
  if (open && facts.rainMm > wet) violate("rain-high", facts.rainMm, wet, MARGINS.rainShare * wet, false);
  if (weather.shelter === "room" && !habitat.indoor) violate("indoor", 0, 1, 0, false);
  const shelterable = open && cold && (habitat.indoor || (habitat.site.spacingM <= MARGINS.shelterSpacingM && reasons.some((reason) => reason.code === "hardiness")));
  const verdict: Verdict =
    reasons.length === 0 ? (open && regionKindAt(habitat.regions, place.longitude, place.latitude) === "native" ? "native" : "thrives") : !beyond ? "marginal" : shelterable ? "sheltered-only" : "unsuitable";
  let spans: readonly PlantingSpan[] | undefined;
  return {
    verdict,
    reasons,
    hardinessZone: hardinessZoneOf(normals.extremeMinC + weather.anomalyK),
    get plantingDays() {
      return (spans ??= plantingSpans(habitat, days, place.latitude));
    },
  };
}

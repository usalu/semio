/** 🌸️ Phenology: runs the calendar of a habitat day by day through a year of weather, after two years of spin-up, and says which stage a plant is in.
 *
 * A calendar advances at most one stage every {@link STAGE_DAYS} days. It begins the next stage when every trigger of `all` holds or every trigger of `latest` holds. A `day-length` below a value means short and shortening days ({@link SHORTENING_DAYS}). Temperature and chill sums since a stage count from its last begin.
 *
 * The year shown is periodic: one picture per calendar day, and 31 December runs into 1 January. Where the weather gives no such year, biology decides:
 * - A calendar that waits for warmth that never suffices rests in its first stage, and so does one that waits or does not close where summers are too cold ({@link isSummerless}).
 * - A calendar that waits for a winter signal that never comes ({@link isWinterSignal}: chill, cold, short days, a cool week or a dry spell) shows its `steady` stage all year: the evergreen habit of plants in the wet tropics. One that waits for rain or long days stays where it is: the plant really waits there.
 * - A leaf-shedding woody or herbaceous plant in a place without the winter it needs ({@link isWinterless}) shows `steady` whenever its calendar does not close or would rest for more than half the year: chill-needing trees break bud weakly and irregularly there and stay leafed.
 * - Every other calendar that does not close within the year (tropical plants that grow continuously or flush several times, crops sown again) shows whole cycles of its own, stretched or squeezed to fill the year: the nearest whole number of cycles, at least one.
 *
 * Whatever the calendar says, a plant that sheds its leaves shows its first stage on days of hard frost ({@link LEAF_KILL_C}).
 *
 * @see ../../🧬️schema/🌱️habitat/🟦️.ts — the triggers and `steady`
 * @see https://doi.org/10.1016/j.scienta.2011.07.011 — temperate fruit trees in warm winter climates
 */
import type { CalendarStage, Habitat, Trigger } from "../../🧬️schema/🌱️habitat/🟦️.ts";
import { MONTH_DAYS, dayLengthHours, dayTemperatureAtHour, type DayClimate } from "../🌍️climate/🟦️.ts";

/** ⏳️ A stage of the simulated year from day `from` to day `to` (1..365, inclusive; `from` > `to` spans the new year). */
export type StageSpan = { readonly id: string; readonly from: number; readonly to: number };

/** 🚧️ A calendar that does not advance: it waits in `stage` because `trigger` of the following stage holds too rarely. The year of {@link PlantYear} shows what is seen then, which is `steady` when the trigger is a winter signal. */
export type Stuck = { readonly stage: string; readonly trigger: Trigger };

/** 🗓️ The simulated year of a plant. */
export type PlantYear = { readonly stages: readonly StageSpan[]; readonly stageAt: (day: number) => { readonly stage: string; readonly progress: number }; readonly stuck?: Stuck };

const YEARS = 3;

/** ⏳️ The fewest days a stage lasts: no plant changes its look faster. */
export const STAGE_DAYS = 5;

/** 🌇️ A day is shorter `below` a length only while the days shorten: no longer than this many days before. Short days of spring are no sign of autumn. */
export const SHORTENING_DAYS = 30;

/** 🪞️ The most days by which two years after the spin-up may differ for the calendar to count as closed. */
export const CLOSING_DAYS = 15;

/** 🌞️ The share of its warmth sum below which a place gives a plant no growing season. */
export const SUMMER_SHARE = 0.85;

/** 🧊️ A day with a mean below this, in °C, shows no leaves, flowers or fruit on a plant that sheds them: frost has taken them. */
export const LEAF_KILL_C = 0;

/** ❄️ Whether a trigger waits for a sign of winter or of a dry season. */
export function isWinterSignal(trigger: Trigger): boolean {
  if (trigger.kind === "chill" || trigger.kind === "cold" || trigger.kind === "drought") return true;
  return (trigger.kind === "day-length" || trigger.kind === "mean") && trigger.when === "below";
}

/** 🏝️ Whether 365 days give a plant no winter rest: the mean of the coldest month is above its `coldestMonthC`, or the year holds fewer than its `chillDays`. */
export function isWinterless(climate: Pick<Habitat["climate"], "coldestMonthC" | "chillDays">, days: readonly DayClimate[]): boolean {
  let coldest = Infinity;
  let chill = 0;
  for (let day = 0, month = 0; month < 12; month++) {
    let sum = 0;
    for (let k = 0; k < MONTH_DAYS[month]!; k++, day++) {
      sum += days[day]!.meanC;
      chill += chillOf(days[day]!);
    }
    coldest = Math.min(coldest, sum / MONTH_DAYS[month]!);
  }
  return coldest > climate.coldestMonthC || chill < climate.chillDays;
}

/** ❄️ How much an hour at a temperature counts as chill: the weights of the Utah model (Richardson et al. 1974) with its bands rounded, without its negative units. A band holds its lower bound and, for `toC` 9 and 12.5, its upper bound.
 *
 * @see https://search.r-project.org/CRAN/refmans/chillR/html/Utah_Model.html — Richardson, Seeley and Walker 1974, HortScience 9: 331-332
 */
export const CHILL_BANDS = [
  { fromC: -2, toC: 0, weight: 0.5 },
  { fromC: 0, toC: 9, weight: 1 },
  { fromC: 9, toC: 12.5, weight: 0.5 },
] as const;

/** ❄️ The weight of one hour at a temperature, after {@link CHILL_BANDS}. */
export function chillWeight(temperatureC: number): number {
  if (temperatureC < CHILL_BANDS[0].fromC || temperatureC > CHILL_BANDS[2].toC) return 0;
  return temperatureC >= CHILL_BANDS[1].fromC && temperatureC <= CHILL_BANDS[1].toC ? CHILL_BANDS[1].weight : CHILL_BANDS[0].weight;
}

/** 🌗️ The chill days one day adds: the mean {@link chillWeight} of its 24 hours on a sine curve from the daily minimum (3 h) to the daily maximum (15 h). Mild days with cold nights count, as the daily mean would hide them.
 *
 * @see https://cran.r-project.org/web/packages/chillR/vignettes/hourly_temperatures.html — hourly temperatures from daily extremes (after Linvill 1990, HortScience 25: 14-16, whose night follows a logarithm instead)
 */
export function chillOf(day: Pick<DayClimate, "minC" | "maxC">): number {
  const curve = { minC: day.minC, meanC: (day.minC + day.maxC) / 2, maxC: day.maxC };
  let sum = 0;
  for (let hour = 0; hour < 24; hour++) sum += chillWeight(dayTemperatureAtHour(curve, hour));
  return sum / 24;
}

function trailing(days: readonly DayClimate[], length: number, value: (day: DayClimate) => number): Float64Array {
  const out = new Float64Array(365);
  let sum = 0;
  for (let i = -length + 1; i < 365; i++) {
    sum += value(days[(i + 365) % 365]!);
    if (i >= 0) {
      out[i] = sum;
      sum -= value(days[(i - length + 1 + 365) % 365]!);
    }
  }
  return out;
}

/** 🥶️ Whether 365 days are too cold for a plant to run through a year: less than {@link SUMMER_SHARE} of its `warmthK`, the sum of daily means above 5 °C. */
export function isSummerless(climate: Pick<Habitat["climate"], "warmthK">, days: readonly DayClimate[]): boolean {
  let warmth = 0;
  for (let day = 0; day < 365; day++) warmth += Math.max(0, days[day]!.meanC - 5);
  return warmth < SUMMER_SHARE * climate.warmthK;
}

/** 🧊️ Turns the days of hard frost into the first stage, together with what would remain of a stage cut shorter than {@link STAGE_DAYS} by it. */
function takenByFrost(shown: Int16Array, progress: Float64Array, days: readonly DayClimate[]): void {
  const frozen = (d: number): boolean => days[d]!.meanC < LEAF_KILL_C;
  const rest = (d: number): void => {
    shown[d] = 0;
    progress[d] = 0.5;
  };
  for (let d = 0; d < 365; d++) if (frozen(d)) rest(d);
  for (let d = 0; d < 365; d++) {
    const stage = shown[d]!;
    if (stage === 0 || shown[(d + 364) % 365] === stage) continue;
    let length = 1;
    while (length < STAGE_DAYS && shown[(d + length) % 365] === stage) length++;
    if (length < STAGE_DAYS && (frozen((d + 364) % 365) || frozen((d + length) % 365))) for (let k = 0; k < length; k++) rest((d + k) % 365);
  }
}

/** 🌸️ Simulates the year of a habitat under 365 days of weather at a latitude. The `rain` and `drought` triggers read the soil water `soilMm` of the days, so a watered or sheltered plant always meets `rain` and never `drought`. */
export function yearOf(habitat: Pick<Habitat, "calendar" | "steady" | "climate" | "habit">, days: readonly DayClimate[], latitude: number): PlantYear {
  const calendar = habitat.calendar;
  const count = calendar.length;
  const horizon = (YEARS + 1) * 365;
  const index = new Map(calendar.map((stage, i) => [stage.id, i]));
  const entered = new Array<number>(count).fill(0);

  let rain: Float64Array | undefined;
  let week: Float64Array | undefined;
  let light: Float64Array | undefined;
  const sums = new Map<string, Float64Array>();
  const sumOf = (key: string, value: (day: DayClimate) => number): Float64Array => {
    let out = sums.get(key);
    if (!out) {
      const daily = Float64Array.from({ length: 365 }, (_, day) => value(days[day]!));
      out = new Float64Array(horizon + 1);
      for (let i = 0; i < horizon; i++) out[i + 1] = out[i]! + daily[i % 365]!;
      sums.set(key, out);
    }
    return out;
  };

  const test = (trigger: Trigger): ((i: number) => boolean) => {
    switch (trigger.kind) {
      case "warmth":
      case "cold": {
        const { kind, baseC, sumK } = trigger;
        const sum = sumOf(`${kind}:${baseC}`, (day) => Math.max(0, kind === "warmth" ? day.meanC - baseC : baseC - day.meanC));
        const since = index.get(trigger.since) ?? 0;
        return (i) => sum[i + 1]! - sum[entered[since]!]! >= sumK;
      }
      case "chill": {
        const sum = sumOf("chill", chillOf);
        const since = index.get(trigger.since) ?? 0;
        return (i) => sum[i + 1]! - sum[entered[since]!]! >= trigger.days;
      }
      case "after": {
        const since = index.get(trigger.since) ?? 0;
        return (i) => i - entered[since]! >= trigger.days;
      }
      case "day-length": {
        const hours = (light ??= Float64Array.from({ length: 365 }, (_, d) => dayLengthHours(latitude, d + 1)));
        return trigger.when === "below" ? (i) => hours[i % 365]! < trigger.hours && hours[i % 365]! <= hours[(i + 365 - SHORTENING_DAYS) % 365]! : (i) => hours[i % 365]! > trigger.hours;
      }
      case "rain":
      case "drought": {
        const month = (rain ??= trailing(days, 30, (day) => day.soilMm));
        return trigger.kind === "rain" ? (i) => month[i % 365]! >= trigger.mm : (i) => month[i % 365]! < trigger.mm;
      }
      case "mean": {
        const mean = (week ??= trailing(days, 7, (day) => day.meanC).map((sum) => sum / 7));
        return trigger.when === "below" ? (i) => mean[i % 365]! < trigger.valueC : (i) => mean[i % 365]! > trigger.valueC;
      }
    }
  };

  const gates = calendar.map((stage: CalendarStage) => ({ all: stage.all.map(test), latest: stage.latest?.map(test) }));
  const starts: number[] = [0];
  const order: number[] = [0];
  let current = 0;
  for (let i = 0; i < horizon && count > 1; i++) {
    if (i - entered[current]! < STAGE_DAYS) continue;
    const next = (current + 1) % count;
    const gate = gates[next]!;
    let open = true;
    for (let k = 0; k < gate.all.length && open; k++) open = gate.all[k]!(i);
    if (!open && gate.latest) {
      open = gate.latest.length > 0;
      for (let k = 0; k < gate.latest.length && open; k++) open = gate.latest[k]!(i);
    }
    if (!open) continue;
    current = next;
    entered[current] = i;
    starts.push(i);
    order.push(current);
  }

  const first = (YEARS - 1) * 365;
  const at = (i: number): number => {
    let k = starts.length - 1;
    while (k > 0 && starts[k]! > i) k--;
    return k;
  };
  const shown = new Int16Array(365);
  const progress = new Float64Array(365);
  const show = (simulated: (day: number) => number): void => {
    for (let d = 0; d < 365; d++) {
      const i = simulated(d);
      const k = at(i);
      const end = starts[k + 1];
      shown[d] = order[k]!;
      progress[d] = end === undefined ? 0 : (i - starts[k]!) / Math.max(1, end - starts[k]! - 1);
    }
  };
  const fill = (stage: number): void => {
    shown.fill(stage);
    progress.fill(0.5);
  };
  const steady = (): void => fill(index.get(habitat.steady) ?? 0);

  const sheds = habitat.habit === "deciduous" || habitat.habit === "semi-evergreen" || habitat.habit === "herbaceous";
  const last = at(first + 364);
  let stuck: Stuck | undefined;
  if (count > 1 && first + 364 - starts[last]! >= 365) {
    const next = (order[last]! + 1) % count;
    const holds = gates[next]!.all.map((open) => {
      let held = 0;
      for (let i = first; i < first + 365; i++) if (open(i)) held++;
      return held;
    });
    stuck = { stage: calendar[order[last]!]!.id, trigger: calendar[next]!.all[holds.indexOf(Math.min(...holds))]! };
    const summerless = isSummerless(habitat.climate, days);
    if (isWinterSignal(stuck.trigger) && !summerless) steady();
    else if (summerless || stuck.trigger.kind === "warmth") fill(0);
    else show((d) => first + d);
  } else {
    let differing = 0;
    let resting = 0;
    for (let d = 0; d < 365; d++) {
      const stage = order[at(first + d)]!;
      if (stage !== order[at(first + 365 + d)]) differing++;
      if (stage === 0) resting++;
    }
    const closed = differing <= CLOSING_DAYS && (order[at(first)]! - order[last]! + count) % count <= 1;
    const summerless = count > 1 && !closed && isSummerless(habitat.climate, days);
    const stays = count > 1 && sheds && (!closed || resting > 182) && isWinterless(habitat.climate, days);
    const begins = starts.filter((_, k) => k > 0 && order[k] === 0);
    if (count === 1 || (closed && !stays)) show((d) => first + d);
    else if (summerless) fill(0);
    else if (stays || begins.length < 2) steady();
    else {
      const from = begins[begins.length - 2]!;
      const length = begins[begins.length - 1]! - from;
      const cycles = Math.max(1, Math.round(365 / length));
      const anchor = (begins.find((start) => start >= first) ?? first) - first;
      show((d) => from + Math.floor(((((((d - anchor) * cycles) % 365) + 365) % 365) * length) / 365));
    }
  }
  if (count > 1 && sheds) takenByFrost(shown, progress, days);

  const stageAt = (day: number): { stage: string; progress: number } => {
    const d = (((day - 1) % 365) + 365) % 365;
    return { stage: calendar[shown[d]!]!.id, progress: progress[d]! };
  };

  const stages: { id: string; from: number; to: number }[] = [];
  for (let day = 1; day <= 365; day++) {
    const id = calendar[shown[day - 1]!]!.id;
    const span = stages[stages.length - 1];
    if (span?.id === id) span.to = day;
    else stages.push({ id, from: day, to: day });
  }
  if (stages.length > 1 && stages[0]!.id === stages[stages.length - 1]!.id) stages[0]!.from = stages.pop()!.from;
  return { stages, stageAt, ...(stuck && { stuck }) };
}

/** 🧭️ The first day a stage begins in the simulated year, `undefined` when it never does. */
export function beginOf(year: PlantYear, stage: string): number | undefined {
  return year.stages.find((span) => span.id === stage)?.from;
}

/** 🎯️ Whether a day lies in the window `from`..`to` of the year, which spans the new year when `from` > `to`. */
export function inWindow(day: number, from: number, to: number): boolean {
  return from <= to ? day >= from && day <= to : day >= from || day <= to;
}

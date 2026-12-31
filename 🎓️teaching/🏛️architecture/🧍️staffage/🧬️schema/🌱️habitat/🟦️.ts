/** 🌱️ Typed twin of `🧬️schema/🌱️habitat/🔣️.json` (`semio.staffage-habitat/v1`): where on earth a plant can stand, when it is planted, and what moves it through its year.
 *
 * Schema-first: the JSON file is the source of truth; this module restates every `$defs` entry under the same name with `readonly` fields and no runtime dependency.
 *
 * @see ./🔣️.json — the normative contract
 * @see ../../🔨️modules/🌸️phenology/🟦️.ts — the engine that runs the calendar
 */
import type { ParameterSource, Reference, Slug, Text } from "../🟦️.ts";
import type { LonLat } from "../🌍️climate/🟦️.ts";

/** 🔖️ The document version of every habitat file. */
export const HABITAT_SCHEMA_VERSION = "semio.staffage-habitat/v1" as const;

/** 🍃️ How a plant keeps its leaves over the year. */
export const LEAF_HABITS = ["deciduous", "semi-evergreen", "evergreen", "herbaceous", "annual", "succulent"] as const;

/** 🍃️ One of {@link LEAF_HABITS}. */
export type LeafHabit = (typeof LEAF_HABITS)[number];

/** ☀️ The light a plant needs. */
export const LIGHTS = ["full-sun", "sun-to-half-shade", "half-shade", "shade"] as const;

/** 💧️ The soil moisture a plant needs. */
export const MOISTURES = ["dry", "dry-to-fresh", "fresh", "fresh-to-moist", "moist", "wet"] as const;

/** 🗺️ A region of the world: a closed ring without the repeated first point, never across the 180° meridian (split it there). */
export type Region = { readonly id: Slug; readonly title: Text; readonly kind: "native" | "naturalised" | "cultivated"; readonly ring: readonly LonLat[] };

/** 🌡️ The climate a plant survives and thrives in. `hardinessC` is the lowest mean annual extreme minimum it survives in the open; `chillDays` the chill days (24 chill units) its least demanding cultivar grown needs to break dormancy, every hour counting 1 at 0 to 9 °C and 0.5 from 9 to 12.5 °C and from -2 to 0 °C on a sine curve between the daily minimum and maximum; `warmthK` the yearly sum of daily means above 5 °C it needs; `coldestMonthC` the highest mean of the coldest month under which the plant still gets its winter rest (30 for plants that need none); `warmestMonthC` the range of the mean temperature of the warmest month; `precipitationMm` the yearly rain it lives on without watering, the lower bound at a mean annual temperature of 10 °C or more (cooler places need less); `limitC` the daily minimum that damages its open leaves or flowers. */
export type Climate = { readonly hardinessC: number; readonly chillDays: number; readonly coldestMonthC: number; readonly warmthK: number; readonly warmestMonthC: readonly [number, number]; readonly precipitationMm: readonly [number, number]; readonly limitC: number };

/** 🪴️ The site a plant wants. */
export type Site = { readonly light: (typeof LIGHTS)[number]; readonly moisture: (typeof MOISTURES)[number]; readonly soil: Text; readonly ph: readonly [number, number]; readonly elevationM: readonly [number, number]; readonly spacingM: number; readonly notes: Text };

/** 🧑‍🌾️ A way to plant: allowed on days whose mean temperature lies in `meanC`, only in the listed stages when `stages` is present. */
export type Planting = { readonly id: Slug; readonly title: Text; readonly meanC: readonly [number, number]; readonly stages?: readonly Slug[]; readonly depthM: number };

/** ⏰️ What starts a stage. `warmth`: the sum of daily means above `baseC` since the stage `since` began reaches `sumK`. `cold`: the sum of daily means below `baseC` since the stage `since` began reaches `sumK`. `chill`: the chill days (weighted as for `chillDays`) since `since` began reach `days`. `day-length`: the day is shorter than `hours` while the days shorten (`below`), or longer than `hours` (`above`), on both hemispheres. `after`: `days` have passed since `since` began. `rain`: the rain of the last 30 days reaches `mm`; `drought`: it stays under `mm`. `mean`: the seven-day mean lies `above` or `below` `valueC`. */
export type Trigger =
  | { readonly kind: "warmth" | "cold"; readonly since: Slug; readonly baseC: number; readonly sumK: number }
  | { readonly kind: "chill" | "after"; readonly since: Slug; readonly days: number }
  | { readonly kind: "day-length"; readonly when: "below" | "above"; readonly hours: number }
  | { readonly kind: "rain" | "drought"; readonly mm: number }
  | { readonly kind: "mean"; readonly when: "below" | "above"; readonly valueC: number };

/** 🌸️ One stage of the year in the order of the cycle; the first follows the last. It begins when every trigger of `all` holds or, whatever they say, when every trigger of `latest` holds. */
export type CalendarStage = { readonly id: Slug; readonly title: Text; readonly description: Text; readonly all: readonly Trigger[]; readonly latest?: readonly Trigger[] };

/** 🗓️ A check of the calendar against observation: at `station` with normal weather the stage begins between day `from` and day `to` (1..365, `from` > `to` spans the new year). */
export type Observation = { readonly station: Slug; readonly stage: Slug; readonly from: number; readonly to: number; readonly reference: Slug };

/** 🌱️ The habitat of one plant. `authored` names the stage the drawings and bodies of the asset file show. `steady` names the stage seen where the year gives the calendar no sign to turn: the leafed, growing look of the plant in a climate without winter or dry season. `estimates` are the paths of the values nobody read in a source (`climate.warmthK`, `regions.great-britain`, `calendar`); `source` describes all other values. */
export type Habitat = {
  readonly asset: Slug;
  readonly species: string;
  readonly family: string;
  readonly habit: LeafHabit;
  readonly origin: Text;
  readonly climate: Climate;
  readonly site: Site;
  readonly regions: readonly Region[];
  readonly indoor: boolean;
  readonly planting: readonly Planting[];
  readonly calendar: readonly CalendarStage[];
  readonly authored: Slug;
  readonly steady: Slug;
  readonly observations: readonly Observation[];
  readonly source: ParameterSource;
  readonly estimates: readonly string[];
  readonly references: readonly Reference[];
};

/** 📄️ A habitat file: `🗂️catalog/🌳️vegetation/<asset>/🌱️habitat/🔣️.json`. */
export type HabitatDocument = { readonly $schema: string; readonly version: typeof HABITAT_SCHEMA_VERSION; readonly habitat: Habitat };

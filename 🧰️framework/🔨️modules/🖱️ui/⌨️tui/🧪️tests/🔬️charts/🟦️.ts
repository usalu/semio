/** 📈️ Oracle adapter of the chart primitives case: d3-scale quantizes and thresholds, d3-array aggregates the buckets of a column, decimal.js rounds half to even and d3-format writes the localized number, each on its own and checked against the committed Python vectors.
 *
 * @see ./🥒️.feature
 * @see https://d3js.org/d3-scale
 * @see https://d3js.org/d3-array
 * @see https://d3js.org/d3-format
 * @see https://mikemcl.github.io/decimal.js/
 */
import Decimal from "decimal.js";
import { max, min, sum } from "d3-array";
import { formatLocale } from "d3-format";
import { scaleLinear, scaleThreshold } from "d3-scale";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://📈️charts/🔣️.json";

type Stats = readonly [number, number, number, number];
type Bucket = { readonly start: number; readonly end: number; readonly stats: Stats | null };
type Entry = { readonly name: string; readonly rows: readonly string[] };
type Fixture = {
  readonly eighths: readonly { v: number; lo: number; hi: number; levels: number; expect: number }[];
  readonly dot_row: readonly { v: number; lo: number; hi: number; dots: number; expect: number }[];
  readonly filled_eighths: readonly { fraction: number; cells: number; expect: number }[];
  readonly level: readonly { fraction: number; warn: number; critical: number; polarity: string; expect: string }[];
  readonly columns: readonly { name: string; axis: string; domain: readonly [number, number]; width: number; buckets: readonly unknown[]; expect: readonly (Stats | null)[]; tier_columns: readonly (readonly [number, number])[] }[];
  readonly domain: readonly { axis: string; buckets: readonly unknown[]; expect: readonly [number, number] }[];
  readonly format: readonly { unit: string; locale: string; v: number | null; expect: string }[];
  readonly spark: readonly { name: string; expect: readonly string[] }[];
  readonly snapshots: Readonly<Record<string, readonly Entry[]>>;
};

const countSteps = ["", "k", "M", "G", "T"];
const byteSteps = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
const durationWords: Readonly<Record<string, readonly [string, string, string, string, string]>> = { en: ["ms", "s", "min", "h", "d"], de: ["ms", "s", "Min", "Std", "T"] };
const decimals: Readonly<Record<string, string>> = { en: ".", de: "," };

/** 🧫️ The committed vectors. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 🔢️ A JSON value as the number the Rust reader sees: anything but a number is not a number. */
function numeric(value: unknown): number {
  return typeof value === "number" ? value : Number.NaN;
}

/** ✅️ The oracle's own result must be the committed vector, or the vector was invented. */
function agree<Value>(found: readonly Value[], expected: readonly Value[], label: string): readonly Value[] {
  found.forEach((value, index) => {
    if (JSON.stringify(value) !== JSON.stringify(expected[index])) throw new Error(`${label} ${index}: d3 says ${JSON.stringify(value)}, the fixture says ${JSON.stringify(expected[index])}`);
  });
  return found;
}

/** 🔆️ A number rounded to nine decimals, the precision the projection compares. */
function round(value: number): number {
  return Math.sign(value) * Math.round(Math.abs(value) * 1e9) / 1e9;
}

/** 🪣️ A fixture bucket; a statistic that is not finite makes it a gap. */
function bucket(row: unknown): Bucket {
  const [start, end, stats] = row as [number, number, unknown];
  const parts = Array.isArray(stats) ? (stats as unknown[]).map(numeric) : [];
  const valid = parts.length === 4 && parts.every(Number.isFinite);
  return { start, end, stats: valid ? (parts as unknown as Stats) : null };
}

/** 📏️ The horizontal span a bucket occupies on its axis. */
function span(index: number, entry: Bucket, axis: string): readonly [number, number] {
  return axis === "index" ? [index, index + 1] : [entry.start, Math.max(entry.end, entry.start + 1)];
}

/** 🧭️ The domain of one series. */
function domainOf(buckets: readonly Bucket[], axis: string): readonly [number, number] | null {
  if (axis === "index") return buckets.length === 0 ? null : [0, buckets.length];
  if (buckets.length === 0) return null;
  const start = min(buckets, (entry) => entry.start) ?? 0;
  return [start, Math.max(max(buckets, (entry) => Math.max(entry.end, entry.start + 1)) ?? start, start + 1)];
}

/** 🪜️ The columns of a domain, each aggregating the overlapping buckets with d3-array. */
function columnsOf(buckets: readonly Bucket[], axis: string, domain: readonly [number, number], width: number): (readonly number[] | null)[] {
  const [first, last] = domain;
  const extent = Math.max(last - first, 1);
  return Array.from({ length: width }, (_, column) => {
    const from = first + Math.floor((extent * column) / width);
    const to = Math.max(first + Math.floor((extent * (column + 1)) / width), from + 1);
    const hit = buckets
      .map((entry, index) => ({ entry, weight: Math.min(span(index, entry, axis)[1], to) - Math.max(span(index, entry, axis)[0], from) }))
      .filter(({ entry, weight }) => entry.stats !== null && weight > 0) as { entry: Bucket & { stats: Stats }; weight: number }[];
    if (hit.length === 0) return null;
    const total = sum(hit, ({ weight }) => weight);
    return [min(hit, ({ entry }) => entry.stats[0]) ?? 0, max(hit, ({ entry }) => entry.stats[1]) ?? 0, sum(hit, ({ entry, weight }) => entry.stats[2] * weight) / total, hit[hit.length - 1]!.entry.stats[3]].map(round);
  });
}

/** 🪜️ The tier boundaries of a series as the column they start in and their bucket index. */
function tierColumns(buckets: readonly Bucket[], axis: string, domain: readonly [number, number], width: number): (readonly [number, number])[] {
  const extent = Math.max(domain[1] - domain[0], 1);
  const starts = buckets.map((_, index) => index).filter((index) => index > 0 && buckets[index]!.end - buckets[index]!.start !== buckets[index - 1]!.end - buckets[index - 1]!.start);
  return starts.map((index) => [Math.min(Math.floor((Math.max(span(index, buckets[index]!, axis)[0] - domain[0], 0) * width) / extent), Math.max(width - 1, 0)), index]);
}

/** 🔤️ One number with a fixed count of places: decimal.js rounds half to even, d3-format writes it in the decimal sign of the language. */
function fixed(value: number, places: number, language: string): { readonly text: string; readonly rounded: number } {
  const rounded = Number(new Decimal(value).toDecimalPlaces(places, Decimal.ROUND_HALF_EVEN).toFixed(places));
  const locale = formatLocale({ decimal: decimals[language]!, thousands: "", grouping: [3], currency: ["", ""] });
  return { text: locale.format(`.${places}f`)(rounded), rounded };
}

/** 🧮️ A magnitude stepped through the unit ladder with three significant digits. */
function scaled(magnitude: number, base: number, steps: readonly string[], wholeFirstStep: boolean, language: string): string {
  let step = 0;
  while (step + 1 < steps.length && magnitude >= base ** (step + 1)) step += 1;
  for (;;) {
    const value = magnitude / base ** step;
    const places = step === 0 && (wholeFirstStep || Number.isInteger(value)) ? 0 : value >= 100 ? 0 : value >= 10 ? 1 : 2;
    const { text, rounded } = fixed(value, places, language);
    if (step + 1 < steps.length && rounded >= base) {
      step += 1;
      continue;
    }
    return `${text}${steps[step]}`;
  }
}

/** ⏱️ A duration in its two largest units. */
function duration(total: number, language: string): string {
  const [ms, s, minute, hour, day] = durationWords[language]!;
  const pair = (major: number, majorUnit: string, minor: number, minorUnit: string) => (minor === 0 ? `${major}${majorUnit}` : `${major}${majorUnit} ${minor}${minorUnit}`);
  if (total < 1000) return `${total}${ms}`;
  if (total < 10_000) return `${Math.floor(total / 1000)}${decimals[language]}${Math.floor((total % 1000) / 100)}${s}`;
  if (total < 60_000) return `${Math.floor(total / 1000)}${s}`;
  if (total < 3_600_000) return pair(Math.floor(total / 60_000), minute, Math.floor((total % 60_000) / 1000), s);
  if (total < 86_400_000) return pair(Math.floor(total / 3_600_000), hour, Math.floor((total % 3_600_000) / 60_000), minute);
  return pair(Math.floor(total / 86_400_000), day, Math.floor((total % 86_400_000) / 3_600_000), hour);
}

/** 🔤️ A value with its unit as the chart labels of one language write it. */
function formatted(value: number | null, unit: string, language: string): string {
  const number = value === null ? Number.NaN : value;
  if (!Number.isFinite(number)) return "-";
  const magnitude = Math.abs(number);
  const sign = number < 0 ? "-" : "";
  switch (unit) {
    case "count": return `${sign}${scaled(magnitude, 1000, countSteps, false, language)}`;
    case "bytes": return `${sign}${scaled(magnitude, 1024, byteSteps, true, language)}`;
    case "percent": return `${sign}${fixed(magnitude, magnitude < 10 ? 1 : 0, language).text}%`;
    case "rate": return `${sign}${scaled(magnitude, 1000, countSteps, false, language)}/s`;
    case "byte_rate": return `${sign}${scaled(magnitude, 1024, byteSteps, true, language)}/s`;
    default: return `${sign}${duration(Math.round(magnitude), language)}`;
  }
}

/** 📸️ The snapshots the committed fixture pins for one scenario. */
function pinned(group: string) {
  return { oracle: (ctx: AdapterContext) => ({ projection: fixture(ctx).snapshots[group] }) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "scale-quantization": {
      oracle: (ctx) => {
        const vectors = fixture(ctx);
        const quantize = (value: number, low: number, high: number, from: number, to: number) => Math.floor(scaleLinear().domain([low, high]).range([from, to]).clamp(true)(value) + 0.5);
        const eighths = vectors.eighths.map((row) => (row.hi <= row.lo || row.levels === 0 ? Math.max(Math.ceil(row.levels / 2), 1) : quantize(row.v, row.lo, row.hi, 1, row.levels)));
        const dotRow = vectors.dot_row.map((row) => (row.hi <= row.lo ? Math.floor((1 - 0.5) * Math.max(row.dots - 1, 0) + 0.5) : quantize(row.v, row.lo, row.hi, Math.max(row.dots - 1, 0), 0)));
        const filledEighths = vectors.filled_eighths.map((row) => quantize(row.fraction, 0, 1, 0, row.cells * 8));
        return {
          projection: {
            eighths: agree(eighths, vectors.eighths.map((row) => row.expect), "eighths"),
            dotRow: agree(dotRow, vectors.dot_row.map((row) => row.expect), "dot row"),
            filledEighths: agree(filledEighths, vectors.filled_eighths.map((row) => row.expect), "filled eighths"),
          },
        };
      },
    },
    "level-thresholds": {
      oracle: (ctx) => {
        const vectors = fixture(ctx);
        const levels = vectors.level.map((row) => {
          const high = row.polarity === "high";
          const classify = scaleThreshold<number, string>().domain(high ? [row.warn, row.critical] : [-row.warn, -row.critical]).range(["ok", "warn", "critical"]);
          return classify(high ? row.fraction : -row.fraction);
        });
        return { projection: agree(levels, vectors.level.map((row) => row.expect), "level") };
      },
    },
    "column-resampling": {
      oracle: (ctx) => {
        const vectors = fixture(ctx);
        const columns = vectors.columns.map((row) => {
          const series = row.buckets.map(bucket);
          const cells = columnsOf(series, row.axis, row.domain, row.width);
          const expected = row.expect.map((cell) => (cell === null ? null : cell.map(round)));
          agree(cells, expected, `columns ${row.name}`);
          const tiers = tierColumns(series, row.axis, row.domain, row.width);
          agree(tiers, row.tier_columns, `tier columns ${row.name}`);
          return { name: row.name, columns: cells, tierColumns: tiers };
        });
        const domains = vectors.domain.map((row) => domainOf(row.buckets.map(bucket), row.axis));
        agree(domains, vectors.domain.map((row) => row.expect), "domain");
        return { projection: { columns, domains } };
      },
    },
    "value-formatting": {
      oracle: (ctx) => {
        const vectors = fixture(ctx);
        return { projection: agree(vectors.format.map((row) => formatted(row.v, row.unit, row.locale)), vectors.format.map((row) => row.expect), "format") };
      },
    },
    "sparkline-vectors": { oracle: (ctx) => ({ projection: fixture(ctx).spark.map((row) => ({ name: row.name, rows: row.expect })) }) },
    "sparkline-snapshots": pinned("sparkline-snapshots"),
    "sparkline-tiers": pinned("sparkline-tiers"),
    "sparkline-range-and-aggregate": pinned("sparkline-range-and-aggregate"),
    "line-chart-snapshots": pinned("line-chart-snapshots"),
    "line-chart-narrow": pinned("line-chart-narrow"),
    "line-chart-tiers": pinned("line-chart-tiers"),
    "line-chart-series": pinned("line-chart-series"),
    "gauge-snapshots": pinned("gauge-snapshots"),
    "gauge-polarity": pinned("gauge-polarity"),
    "stat-snapshots": pinned("stat-snapshots"),
    "paint-roles": pinned("paint-roles"),
  },
});

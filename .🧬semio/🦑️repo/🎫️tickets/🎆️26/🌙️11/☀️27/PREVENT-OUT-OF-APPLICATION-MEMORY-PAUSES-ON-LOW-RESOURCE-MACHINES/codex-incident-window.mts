import { homedir } from "node:os";
import { join } from "node:path";
import { readSeriesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";

const directory = join(homedir(), "Library/Caches/semio/host-capacity/metrics");
const fromMs = Date.parse("2026-12-16T21:50:00Z");
const toMs = Date.parse("2026-12-16T22:10:00Z");
const series = readSeriesV1({ directory, fromMs, toMs });
for (const [metric, values] of Object.entries(series.metrics)) {
  if (!/memory|swap|pressure|compress|available|footprint|grant/i.test(metric)) continue;
  const relevant = values.filter(([from]) => from >= fromMs && from < toMs);
  if (relevant.length === 0) continue;
  const peak = relevant.reduce((upper, value) => value[5] > upper[5] ? value : upper);
  const low = relevant.reduce((lower, value) => value[4] < lower[4] ? value : lower);
  console.log(JSON.stringify({ metric, samples: relevant.length,
    peak: peak[5], peakAt: new Date(peak[0]).toISOString(),
    low: low[4], lowAt: new Date(low[0]).toISOString() }));
}

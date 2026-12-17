import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { readSeriesV1 } from "../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";

type Series = ReadonlyMap<number, number>;
type Match = { worker: string; correlation: number; pairedMinutes: number };
type Assessment = { status: "candidate" | "ambiguous" | "weak" | "insufficient"; candidates: Match[]; sampledMinutes: number };
type Totals = Map<number, { sum: number; count: number }>;

const minuteMs = 60_000;
const windowMs = 2 * 60 * minuteMs;
const cpuMetric = "host.cpu.busy";
const minimumMinutes = 12;
const minimumCoverage = 0.6;
const correlationFloor = 0.65;
const minimumMargin = 0.12;

function correlate(watts: Series, cpu: Series, worker: string): Match | undefined {
  const paired: [number, number][] = [];
  let wattsTotal = 0;
  let cpuTotal = 0;
  for (const [minute, value] of watts) {
    const load = cpu.get(minute);
    if (load === undefined) continue;
    paired.push([value, load]);
    wattsTotal += value;
    cpuTotal += load;
  }
  const pairedMinutes = paired.length;
  if (pairedMinutes < minimumMinutes || pairedMinutes < minimumCoverage * watts.size) return undefined;
  const wattsMean = wattsTotal / pairedMinutes;
  const cpuMean = cpuTotal / pairedMinutes;
  let powerVariation = 0;
  let cpuVariation = 0;
  let covariance = 0;
  for (const [power, load] of paired) {
    const centeredPower = power - wattsMean;
    const centeredLoad = load - cpuMean;
    powerVariation += centeredPower ** 2;
    cpuVariation += centeredLoad ** 2;
    covariance += centeredPower * centeredLoad;
  }
  if (powerVariation < pairedMinutes * 0.5 ** 2 || cpuVariation < pairedMinutes * 3 ** 2) return undefined;
  const correlation = covariance / Math.sqrt(powerVariation * cpuVariation);
  if (!Number.isFinite(correlation)) return undefined;
  return { worker, correlation: Math.max(-1, Math.min(1, correlation)), pairedMinutes };
}

/** 📈️ Ranks aligned worker CPU series against one outlet's wattage using advisory Pearson correlation. */
export function assessOutlet(watts: Series, workers: ReadonlyMap<string, Series>): Assessment {
  const candidates: Match[] = [];
  for (const [worker, cpu] of workers) {
    const match = correlate(watts, cpu, worker);
    if (match) candidates.push(match);
  }
  candidates.sort((left, right) => right.correlation - left.correlation || right.pairedMinutes - left.pairedMinutes || left.worker.localeCompare(right.worker));
  const [first, second] = candidates;
  let status: Assessment["status"] = "insufficient";
  if (first) {
    if (first.correlation < correlationFloor) status = "weak";
    else if (second && first.correlation - second.correlation < minimumMargin) status = "ambiguous";
    else status = "candidate";
  }
  return { status, candidates: candidates.slice(0, 3), sampledMinutes: watts.size };
}

const minuteOf = (at: number) => Math.floor(at / minuteMs) * minuteMs;
const between = (value: unknown, from: number, to: number): value is number =>
  typeof value === "number" && Number.isFinite(value) && value >= from && value < to;

function append(totals: Totals, minute: number, sum: number, count: number): void {
  const total = totals.get(minute);
  if (total) {
    total.sum += sum;
    total.count += count;
  } else {
    totals.set(minute, { sum, count });
  }
}

function means(totals: Totals): Series {
  return new Map([...totals].map(([minute, { sum, count }]) => [minute, sum / count]));
}

function outletSeries(text: string, observer: string, fromMs: number, toMs: number): Map<string, Totals> {
  const outlets = new Map<string, Totals>();
  const last = new Map<string, number>();
  for (const line of text.split("\n")) {
    if (!line) continue;
    let row;
    try {
      row = JSON.parse(line);
    } catch {
      continue;
    }
    if (row?.observer !== observer || !between(row.at, fromMs, toMs) || !row.outlets || typeof row.outlets !== "object") continue;
    for (const [outlet, value] of Object.entries(row.outlets)) {
      if (!/^[a-z0-9][a-z0-9-]{0,95}\.\d{1,2}$/u.test(outlet)) continue;
      const reading = value as { at?: unknown; watts?: unknown; on?: unknown } | null;
      if (!reading || !between(reading.at, fromMs, toMs) || reading.at <= (last.get(outlet) ?? 0)) continue;
      last.set(outlet, reading.at);
      const totals = outlets.get(outlet) ?? new Map();
      outlets.set(outlet, totals);
      if (reading.on !== true || typeof reading.watts !== "number" || !Number.isFinite(reading.watts) || reading.watts < 0) continue;
      append(totals, minuteOf(reading.at), reading.watts, 1);
    }
  }
  return outlets;
}

function readWorker(directory: string, fromMs: number, toMs: number): Series {
  try {
    const points = readSeriesV1({ directory, fromMs, toMs, ids: [cpuMetric] }).metrics[cpuMetric] ?? [];
    const totals: Totals = new Map();
    for (const [at, width, , count, low, high, sum, , partial] of points) {
      const minute = minuteOf(at);
      if (between(at, fromMs, toMs) && at + width <= minute + minuteMs &&
        partial === 0 && count > 0 && low >= 0 && high <= 100 && Number.isFinite(sum)) append(totals, minute, sum, count);
    }
    return means(totals);
  } catch {
    return new Map();
  }
}

function missing(error: unknown): boolean {
  return (error as { code?: string } | null)?.code === "ENOENT";
}

/** 🔎️ Compares completed minute buckets from an observer's power log with its fleet group's worker CPU rings. */
export async function calibration(storeRoot: string, observer: string, now: number) {
  const group = /^(g\d+)-(?:server|m\d+)$/u.exec(observer)?.[1];
  if (!group || !Number.isSafeInteger(now) || now < minuteMs) throw Error("Invalid calibration observer or clock");
  const toMs = minuteOf(now);
  const fromMs = Math.max(0, toMs - windowMs);
  const store = join(storeRoot, "v1");
  const log = join(store, "fleet", "power", observer + ".jsonl");
  const origins = join(store, "origins");
  const readLog = (path: string) => readFile(path, "utf8").catch(error => {
    if (missing(error)) return "";
    throw error;
  });
  const [previous, current, files] = await Promise.all([
    readLog(log + ".1"),
    readLog(log),
    readdir(origins, { withFileTypes: true }).catch(error => {
      if (missing(error)) return [];
      throw error;
    }),
  ]);

  const workers = new Map<string, Series>();
  const workerName = new RegExp(`^${group}-(server|m[0-9]+)$`, "u");
  for (const file of files) {
    if (!file.isDirectory() || !workerName.test(file.name)) continue;
    const series = readWorker(join(origins, file.name, "metrics"), fromMs, toMs);
    if (series.size > 0) workers.set(file.name, series);
  }
  const outlets = [...outletSeries(previous + "\n" + current, observer, fromMs, toMs)]
    .map(([outlet, totals]) => ({ outlet, ...assessOutlet(means(totals), workers) }))
    .sort((left, right) => left.outlet.localeCompare(right.outlet));
  const contenders = new Map<string, number>();
  for (const { status, candidates } of outlets) {
    const worker = candidates[0]?.worker;
    if (status === "candidate" && worker) contenders.set(worker, (contenders.get(worker) ?? 0) + 1);
  }
  for (const row of outlets) {
    const worker = row.candidates[0]?.worker;
    if (row.status === "candidate" && worker && (contenders.get(worker) ?? 0) > 1) row.status = "ambiguous";
  }
  return { advisory: true as const, observer, fromMs, toMs, workerCount: workers.size, outlets };
}

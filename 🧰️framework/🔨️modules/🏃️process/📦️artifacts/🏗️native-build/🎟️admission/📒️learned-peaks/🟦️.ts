import { validateJsonSchemaSubset } from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { unitKeyPartsV1 } from "../🏔️ceiling/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📒️ The prediction window, quantile and headroom of learned peaks with the bounds and location of the unit ledger.
 * @see ./🧬️schema/🔣️.json (`LearnedPeaksPolicyV1`) */
export const LEARNED_PEAKS_POLICY_V1 = schema.definitions.LearnedPeaksPolicyV1.const;

/** 📒️ One recorded observation of a unit key (`ObservationV1`), the scheduling knowledge `units.jsonl` keeps. */
export type UnitObservationV1 = Readonly<{ v: 1; key: string; peakRssBytes: number; peakChargedBytes: number; pressured: boolean; outputBytes: number; wallMs: number; cpuMs: number; remainingMs: number; atMs: number; lines?: number }>;

/** 🛂️ Requires one ledger row to be a valid `ObservationV1`.
 * @see ./🧬️schema/🔣️.json (`ObservationV1`) */
export function admitObservationV1(value: unknown): UnitObservationV1 {
  const errors = validateJsonSchemaSubset(schema.definitions.ObservationV1, value, schema);
  if (errors.length) throw refuseNativeBuildV1("invalid","admission.invalid-observationv1",{errors:errors.join("; ")});
  return value as UnitObservationV1;
}

/** 🧷️ Whether a row is a complete row of the older shape: it satisfies `ObservationV1` as it was before the resident and charged peaks were recorded apart (`peakRssBytes` merged both and `peakChargedBytes` and `pressured` do not exist). Such a row measured another quantity, so the ledger reader drops it as a miss and compaction evicts it; any other row is judged by `ObservationV1`. */
export function olderObservationShapeV1(value: unknown): boolean {
  if (typeof value !== "object" || value === null) return false;
  const row = value as Record<string, unknown>, integer = (field: string): boolean => Number.isSafeInteger(row[field]) && (row[field] as number) >= 0;
  return row.v === 1 && typeof row.key === "string" && row.pressured === undefined && row.peakChargedBytes === undefined && ["peakRssBytes", "outputBytes", "wallMs", "cpuMs", "remainingMs", "atMs"].every(integer) && (row.lines === undefined || integer("lines"));
}

/** 🤝️ Whether a row may enter a forecast: a row recorded under memory pressure is untrusted and never raises a prediction. */
export const trustedObservationV1 = (row: Readonly<{ pressured?: boolean }>): boolean => row.pressured !== true;

/** 🌡️ Whether a unit ran under memory pressure: the host swapped out faster than the swap threshold while it ran (`swapped`), or the charged peak exceeds the resident peak by the policy factor and minimum (pages compressed or swapped without a visible swap rate).
 * @see ./🧪️tests/🌡️pressure/🟦️.ts */
export function unitPressuredV1(peak: Readonly<{ peakRssBytes: number; peakChargedBytes: number; swapped: boolean }>): boolean {
  const { pressureChargedFactor, pressureChargedMinimumBytes } = LEARNED_PEAKS_POLICY_V1;
  return peak.swapped || peak.peakChargedBytes - peak.peakRssBytes >= pressureChargedMinimumBytes && peak.peakChargedBytes > pressureChargedFactor * peak.peakRssBytes;
}

/** 🚦️ The estimate a unit is admitted with: its prediction, unless that exceeds what this host can ever carry (`capacityBytes`) while its trusted history fits, then the trusted estimate. A unit is never held for ever by an inflated forecast (a cancellation record, a link floor, a conservative fallback) that its own trusted measurements contradict.
 * @see ./🧪️tests/🚦️forward-progress/🟦️.ts */
export function forwardProgressBytesV1(input: Readonly<{ predictedBytes: number; trustedBytes: number | null; capacityBytes: number }>): number {
  return input.trustedBytes !== null && input.predictedBytes > input.capacityBytes && input.trustedBytes <= input.capacityBytes ? input.trustedBytes : input.predictedBytes;
}

/** 🧬️ The rows of a unit key's history that were recorded for a source of comparable size (`lines` within the policy tolerance of the current `lines`) and not under memory pressure (`trustedObservationV1`): the forecast follows the unit's inputs, so a crate that was split or grown is predicted from its size, not from a peak measured for other sources; rows without a recorded size are stale. */
export function forecastHistoryV1(history: readonly UnitObservationV1[], lines: number): UnitObservationV1[] {
  const bound = 1 + LEARNED_PEAKS_POLICY_V1.forecastSizeToleranceBasisPoints / 10000;
  return history.filter((row) => trustedObservationV1(row) && row.lines !== undefined && (lines === 0 || row.lines === 0 ? row.lines === lines : Math.max(row.lines, lines) <= bound * Math.min(row.lines, lines)));
}

/** 🧊️ The rows of the ledger that still describe the source: per unit key only rows that record the source size (`lines`) and lie within the policy tolerance of the latest such row, because a row without it, or one of a source that was split or has grown, measured another unit. */
export function freshUnitObservationsV1<T extends Pick<UnitObservationV1, "key" | "atMs" | "lines">>(observations: readonly T[]): T[] {
  const byKey = new Map<string, T[]>();
  for (const row of observations) if (row.lines !== undefined) byKey.set(row.key, [...byKey.get(row.key) ?? [], row]);
  return [...byKey.values()].flatMap((rows) => {
    const latest = rows.reduce((left, right) => right.atMs >= left.atMs ? right : left);
    return forecastHistoryV1(rows as unknown as UnitObservationV1[], latest.lines!) as unknown as T[];
  });
}

/** 📒️ The largest peak the unit ledger recorded for a crate and target in megabytes (fresh rows only, `freshUnitObservationsV1`), `undefined` for a unit the ledger never saw. */
export function unitLearnedPeakMegabytesV1(history: ReadonlyMap<string, readonly UnitObservationV1[]>, unit: Readonly<{ crate: string; target: string }>): number | undefined {
  const rows = [...history.values()].flat().filter((row) => { const parts = unitKeyPartsV1(row.key); return parts?.crate === unit.crate && parts.target === unit.target; });
  const peaks = freshUnitObservationsV1(rows).map((row) => Math.ceil(row.peakRssBytes / 1048576));
  return peaks.length ? Math.max(...peaks) : undefined;
}

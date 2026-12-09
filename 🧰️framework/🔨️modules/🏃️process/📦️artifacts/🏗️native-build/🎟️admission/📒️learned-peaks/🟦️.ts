import { validateJsonSchemaSubset } from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { unitKeyPartsV1 } from "../🏔️ceiling/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📒️ The prediction window, quantile and headroom of learned peaks with the bounds and location of the unit ledger.
 * @see ./🧬️schema/🔣️.json (`LearnedPeaksPolicyV1`) */
export const LEARNED_PEAKS_POLICY_V1 = schema.definitions.LearnedPeaksPolicyV1.const;

/** 📒️ One recorded observation of a unit key (`ObservationV1`), the scheduling knowledge `units.jsonl` keeps. */
export type UnitObservationV1 = Readonly<{ v: 1; key: string; peakRssBytes: number; outputBytes: number; wallMs: number; cpuMs: number; remainingMs: number; atMs: number; lines?: number }>;

/** 🛂️ Requires one ledger row to be a valid `ObservationV1`.
 * @see ./🧬️schema/🔣️.json (`ObservationV1`) */
export function admitObservationV1(value: unknown): UnitObservationV1 {
  const errors = validateJsonSchemaSubset(schema.definitions.ObservationV1, value, schema);
  if (errors.length) throw refuseNativeBuildV1("invalid","admission.invalid-observationv1",{errors:errors.join("; ")});
  return value as UnitObservationV1;
}

/** 🧬️ The rows of a unit key's history that were recorded for a source of comparable size (`lines` within the policy tolerance of the current `lines`): the forecast follows the unit's inputs, so a crate that was split or grown is predicted from its size, not from a peak measured for other sources; rows without a recorded size are stale. */
export function forecastHistoryV1(history: readonly UnitObservationV1[], lines: number): UnitObservationV1[] {
  const bound = 1 + LEARNED_PEAKS_POLICY_V1.forecastSizeToleranceBasisPoints / 10000;
  return history.filter((row) => row.lines !== undefined && (lines === 0 || row.lines === 0 ? row.lines === lines : Math.max(row.lines, lines) <= bound * Math.min(row.lines, lines)));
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

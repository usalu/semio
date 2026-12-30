/** 📏 Defines the measurements a receipt-pinned XLSX performance run must complete. */
import assert from "node:assert/strict";
import type { SpeedRow } from "./xlsx-feature-speed.ts";
import fixture from "./xlsx-release-speed.json";

export const performanceLocales = ["en", "de"] as const;
export const performanceRowCounts = fixture.rowCounts;

export function verifyCandidateMeasurements(rows: readonly SpeedRow[]): void {
  const keys = performanceLocales.flatMap(locale => performanceRowCounts.flatMap(count =>
    fixture.steps.map(step => [locale, count * 10, step])));
  assert.deepEqual(rows.map(({ locale, cells, step }) => [locale, cells, step]), keys);
  assert(rows.every(({ milliseconds }) => Number.isFinite(milliseconds) && milliseconds >= 0),
    "every candidate measurement must be finite and nonnegative");
}

/** 🛂 The exact XLSX verification lanes required for local Pages staging. */
import assert from "node:assert/strict";

export const locales = ["en", "de"] as const;
export const menuJourneys = ["find-goto", "file-menu", "freeze-menu", "worksheet-lifecycle", "structure-protection", "cell-protection", "viewer-hidden", "editor-hidden", "viewer-rich", "profile-smoke"] as const;
export const workbookJourneys = ["localized"] as const;
export const lifecycleLanes = [false, true].flatMap(touch => locales.map(locale => ({
  locale,
  touch,
  name: `site-lifecycle-${touch ? "touch-" : ""}${locale}`
})));
export const expectedLanes = [...lifecycleLanes.map(lane => lane.name), ...menuJourneys, ...workbookJourneys];

export function verifyReadinessMatrix(value: unknown, receipt: string): void {
  assert(/^[a-f0-9]{64}$/u.test(receipt), "provide the exact candidate receipt SHA-256");
  assert(value && typeof value === "object", "the browser matrix is missing");
  const matrix = value as Record<string, unknown>;
  assert(matrix.receiptSha256 === receipt && matrix.complete === true && matrix.receiptVerified === true && matrix.passed === true,
    "the candidate receipt lacks a complete passing browser matrix");
  assert(Array.isArray(matrix.results) && matrix.results.length === expectedLanes.length, "each release lane must have exactly one verdict");
  for (const [index, name] of expectedLanes.entries()) {
    const lane = matrix.results[index] as Record<string, unknown> | undefined;
    assert(lane && lane.name === name && lane.exitCode === 0 && lane.signal === null && lane.error === undefined,
      `the ${name} browser lane did not pass`);
  }
}

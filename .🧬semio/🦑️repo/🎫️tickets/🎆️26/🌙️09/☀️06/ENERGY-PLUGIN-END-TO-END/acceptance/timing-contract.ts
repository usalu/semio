/** ⏱️ Validates the presence and shape of core full-suite timing observations. */
import contract from "./timing-contract.json";

export function validCoreTimings(report: unknown): boolean {
  if (!report || typeof report !== "object" || !Array.isArray((report as {measures?: unknown}).measures)) return false;
  const measures: unknown[] = (report as {measures: unknown[]}).measures;
  return contract.required.every(required => {
    const matches = measures.filter(value => value && typeof value === "object" && (value as {name?: unknown}).name === required.name);
    if (matches.length !== 1) return false;
    const row = matches[0] as {value?: unknown; unit?: unknown};
    return row.unit === required.unit && typeof row.value === "number" && Number.isFinite(row.value) && row.value >= 0;
  });
}

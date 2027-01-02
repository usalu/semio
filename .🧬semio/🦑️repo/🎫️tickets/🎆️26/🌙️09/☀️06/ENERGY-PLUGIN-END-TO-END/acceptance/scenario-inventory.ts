import inventory from "./scenario-inventory.json" with {type: "json"};

export const releaseScenarioFiles = inventory.map(({file}) => file);
export const releaseScenarioIds = inventory.map(({id}) => id);
export const releaseRequiredChecks = inventory.flatMap(({id, requiredChecks}) =>
  (requiredChecks ?? []).map(check => [id, check] as const));

/** 📋️ Matches the entire release inventory, including sequence and multiplicity. */
export function exactScenarioOrder(observed: unknown, expected: readonly string[]): boolean {
  return Array.isArray(observed) && observed.length === expected.length &&
    expected.every((item, index) => observed[index] === item);
}

/** 🧾️ Requires passing, completed observations for every scenario in the full browser suite. */
export function completeReleaseScenarioEvidence(report: unknown): boolean {
  if (!report || typeof report !== "object") return false;
  const value = report as {execution?: {scope?: unknown}; passed?: unknown; failed?: unknown; missing?: unknown; checks?: unknown};
  if (value.execution?.scope !== "full" || value.failed !== 0 || value.missing !== 0 ||
    !Array.isArray(value.checks) || value.passed !== value.checks.length) return false;
  const observed = new Map<string, Map<string, number>>();
  for (const row of value.checks) {
    if (!row || typeof row.scenario !== "string" || typeof row.id !== "string" || !row.id ||
      row.ok !== true || row.result !== "pass" || (row.missing !== undefined && row.missing !== false)) return false;
    const checks = observed.get(row.scenario) ?? new Map<string, number>();
    checks.set(row.id, (checks.get(row.id) ?? 0) + 1);
    observed.set(row.scenario, checks);
  }
  return exactScenarioOrder([...observed.keys()], releaseScenarioIds) &&
    releaseRequiredChecks.every(([scenario, check]) => observed.get(scenario)?.get(check) === 1);
}

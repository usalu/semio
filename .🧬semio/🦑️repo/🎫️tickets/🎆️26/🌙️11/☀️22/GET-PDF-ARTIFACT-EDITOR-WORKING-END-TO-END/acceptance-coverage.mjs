/** 🧾 Assesses required assertions and identifies evidence gaps in the feature matrix. */
export function assessCoverage(features, verdicts) {
  return features.map(({ id, feature, steps, gap, excluded }) => {
    const patterns = steps.map(pattern => {
      const matcher = new RegExp(pattern, "u");
      const matched = verdicts.filter(verdict => matcher.test(`${verdict.suite}: ${verdict.step}`));
      return { pattern, matched: matched.length, failing: matched.filter(verdict => verdict.pass !== true).map(verdict => `${verdict.suite}: ${verdict.step}`) };
    });
    const failing = patterns.flatMap(pattern => pattern.failing);
    const missing = patterns.filter(pattern => pattern.matched === 0).map(pattern => pattern.pattern);
    const status = failing.length > 0 ? "failed" : missing.length > 0 || gap || (!excluded && steps.length === 0) ? "unproven" : excluded ? "excluded" : "passed";
    return { id, feature, verdicts: patterns.reduce((total, pattern) => total + pattern.matched, 0), failing, missing, gap, excluded, status, pass: status === "passed" || status === "excluded" };
  });
}

/** 🗺️ Checks the live descriptor action roster against the declared inventory. */
export function auditInventory(actions, features) {
  const expected = new Set(actions);
  const declared = new Set(features.filter(feature => feature.action).map(feature => feature.id));
  const missing = [...expected].filter(id => !declared.has(id)).sort();
  const stale = [...declared].filter(id => !expected.has(id)).sort();
  const duplicate = [...new Set(features.filter((feature, index) => features.findIndex(candidate => candidate.id === feature.id) !== index).map(feature => feature.id))].sort();
  return { complete: missing.length === 0 && stale.length === 0 && duplicate.length === 0, missing, stale, duplicate };
}

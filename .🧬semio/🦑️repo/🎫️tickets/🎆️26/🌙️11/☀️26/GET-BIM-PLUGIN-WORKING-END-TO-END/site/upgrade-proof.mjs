const hex = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);
const keys = (value, names) => value && typeof value === "object" && !Array.isArray(value) && Object.keys(value).sort().join("\0") === names.slice().sort().join("\0");
const before = ["previous release asset cached", "the drawing changes a stored document", "wall on the first deployment", "the page is the second deployment", "previous asset range is available from the union host", "candidate worker retains both release cohorts", "previous asset remains in the release cache", "cached range did not reach the host", "cached previous asset range survives the update"];
const after = ["drawing goes on", "and is kept over a reload", "no notice after the reload", "no refused request", "no error"];

/** 🧾 Verifies a local two-cohort upgrade record against independently established pins and asset custody. */
export function verifyUpgradeProofV1(proof, expected) {
 if (!keys(proof, ["schema", "candidateSha256", "releaseSha256", "baselineSha256", "suiteSha256", "cohorts"]) || proof.schema !== "bim-pages-upgrade-proof/v1" || !expected || !["candidateSha256", "releaseSha256", "baselineSha256", "suiteSha256"].every(key => hex(expected[key]) && proof[key] === expected[key]) || !Array.isArray(proof.cohorts) || proof.cohorts.length !== 2 || !Array.isArray(expected.cohorts) || expected.cohorts.length !== 2) throw Error("Invalid upgrade identity");
 for (const [index, cohort] of ["committed", "current"].entries()) {
  const item = proof.cohorts[index], pin = expected.cohorts[index];
  if (!keys(item, ["cohort", "oldReleaseSha256", "results"]) || !pin || item.cohort !== cohort || pin.cohort !== cohort || !hex(pin.oldReleaseSha256) || item.oldReleaseSha256 !== pin.oldReleaseSha256 || !Array.isArray(item.results) || item.results.length !== 2 || !keys(pin.asset, ["path", "sha256", "bytes", "rangeSha256"]) || typeof pin.asset.path !== "string" || !pin.asset.path.startsWith("/") || !hex(pin.asset.sha256) || !hex(pin.asset.rangeSha256) || !Number.isSafeInteger(pin.asset.bytes) || pin.asset.bytes < 16) throw Error("Invalid old cohort custody");
  for (const [i, language] of ["en", "de"].entries()) {
   const result = item.results[i];
   if (!keys(result, ["language", "asset", "checks"]) || result.language !== language || !keys(result.asset, ["path", "sha256", "bytes", "rangeSha256"]) || !Object.keys(pin.asset).every(key => result.asset[key] === pin.asset[key]) || !Array.isArray(result.checks)) throw Error("Invalid upgrade result");
   const names = result.checks.map(check => { if (!keys(check, ["name", "pass"]) || check.pass !== true || typeof check.name !== "string") throw Error("Failed upgrade check"); return check.name; });
   const direct = [...before, "the original wall identities and axes survive the update", ...after.slice(0, 2), "the original wall identities and axes survive reload", ...after.slice(2)], kept = [...before, "the stored file is kept and work goes on", "the edited file downloads unchanged", ...after];
   if (JSON.stringify(names) !== JSON.stringify(direct) && JSON.stringify(names) !== JSON.stringify(kept)) throw Error("Incomplete upgrade checks");
  }
 }
 return true;
}

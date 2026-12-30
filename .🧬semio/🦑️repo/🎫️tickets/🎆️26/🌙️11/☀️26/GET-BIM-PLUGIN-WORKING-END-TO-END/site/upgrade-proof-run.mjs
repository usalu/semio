/** 🚦 Runs both old cohorts and publishes an upgrade proof only after every check passes. */
import { spawn } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { existsSync, linkSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readSealedBimPagesCandidateV1 } from "../pages-install.ts";
import { oldRootPinsV1, expectedUpgradeCohortPinsV1 } from "./upgrade-custody.mjs";
import { selectOwnedAssetV1 } from "./upgrade-owned.mjs";
import { verifyUpgradeProofV1 } from "./upgrade-proof.mjs";

const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const read = path => readFileSync(path);
/** 📦 Verifies the pinned candidate and returns its logical release digest. */
export async function candidateRelease(candidate, pin, signal) {
 signal?.throwIfAborted();
 const { view } = await readSealedBimPagesCandidateV1(candidate, pin, signal);
 const rows = view.entries.filter(entry => entry.path === "release.json");
 if (rows.length !== 1) throw Error("Missing candidate release");
 const opened = await view.openFile("release.json");
 try { const bytes = await opened.handle.readFile({ signal }); if (hash(bytes) !== rows[0].sha256) throw Error("Candidate release changed"); } finally { await opened.handle.close(); }
 return rows[0].sha256;
}
async function cohortPin(baseline, cohort, old, signal) {
 const roots = await oldRootPinsV1(baseline, cohort, undefined, signal);
 for (const pin of roots.values()) { const bytes = read(join(old, pin.path)); if (bytes.length !== pin.bytes || hash(bytes) !== pin.sha256) throw Error("Old root changed " + pin.path); }
 const release = JSON.parse(read(join(old, "release.json")).toString("utf8"));
 const asset = selectOwnedAssetV1(release, baseline, baseline[cohort === "committed" ? "committedTrees" : "currentTrees"], path => read(join(old, path)));
 return { cohort, oldReleaseSha256: roots.get("release.json").sha256, asset };
}
function run(args, env, signal) {
 signal?.throwIfAborted();
 return new Promise((done, reject) => {
  const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", fileURLToPath(new URL("./upgrade.mjs", import.meta.url)), ...args], { stdio: "inherit", signal, killSignal: "SIGINT", env: { ...process.env, ...env, SEMIO_LANGUAGE: "en" } });
  child.once("error", error => reject(signal?.reason ?? error)); child.once("exit", (code, signal) => code === 0 && !signal ? done() : reject(Error("Upgrade cohort failed " + (signal ?? code))));
 });
}

/** 🧪 Executes the pinned real upgrade route for both cohorts and atomically publishes its local record. */
export async function runUpgradeProofV1({ committed, current, candidate, work, output, baselinePath, baselineSha256, candidateSha256, signal }) {
 signal?.throwIfAborted();
 if (![baselineSha256, candidateSha256].every(value => /^[a-f0-9]{64}$/u.test(value ?? ""))) throw Error("Expected full baseline and candidate pins");
 for (const key of ["committed", "current", "candidate", "work", "output", "baselinePath"]) if (typeof arguments[0][key] !== "string" || !arguments[0][key]) throw Error("Missing " + key);
 const bytes = read(baselinePath); if (hash(bytes) !== baselineSha256) throw Error("Baseline changed");
 const baseline = JSON.parse(bytes.toString("utf8"));
 const releaseSha256 = await candidateRelease(candidate, candidateSha256, signal);
 const checkoutPins = await expectedUpgradeCohortPinsV1(baseline, baseline.root, signal);
 const expected = { candidateSha256, releaseSha256, baselineSha256, cohorts: [] };
 const records = []; mkdirSync(work, { recursive: true });
 if (existsSync(output)) throw Error("Proof output already exists");
 const runId = randomUUID(), root = join(work, runId); mkdirSync(root);
 for (const [cohort, old] of [["committed", committed], ["current", current]]) {
  const expectedCohort = await cohortPin(baseline, cohort, old, signal);
  const checkoutPin = checkoutPins.find(pin => pin.cohort === cohort);
  if (JSON.stringify(expectedCohort) !== JSON.stringify(checkoutPin)) throw Error("Old cohort differs from reviewed checkout");
  const result = join(root, cohort + ".json"), runWork = join(root, cohort);
  await run([resolve(old), resolve(candidate), resolve(runWork), "en,de"], { SEMIO_UPGRADE_STRICT: "1", SEMIO_UPGRADE_COHORT_RESULT: resolve(result), SEMIO_OLD_BASELINE: resolve(baselinePath), SEMIO_OLD_BASELINE_SHA256: baselineSha256, SEMIO_OLD_COHORT: cohort, SEMIO_CANDIDATE_RECEIPT_SHA256: candidateSha256 }, signal);
  signal?.throwIfAborted();
  records.push(JSON.parse(read(result).toString("utf8"))); expected.cohorts.push(expectedCohort);
  if (JSON.stringify(await cohortPin(baseline, cohort, old, signal)) !== JSON.stringify(expectedCohort)) throw Error("Old cohort changed during upgrade");
 }
 if (hash(read(baselinePath)) !== baselineSha256 || await candidateRelease(candidate, candidateSha256, signal) !== releaseSha256 || JSON.stringify(await expectedUpgradeCohortPinsV1(baseline, baseline.root, signal)) !== JSON.stringify(checkoutPins)) throw Error("Release identity changed during upgrade");
 const proof = { schema: "bim-pages-upgrade-proof/v1", candidateSha256, releaseSha256, baselineSha256, cohorts: records };
 verifyUpgradeProofV1(proof, expected);
 const temporary = resolve(output) + "." + runId + ".tmp"; writeFileSync(temporary, JSON.stringify(proof) + "\n", { flag: "wx" });
 try { signal?.throwIfAborted(); linkSync(temporary, output); } finally { rmSync(temporary, { force: true }); }
 return proof;
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
 const [committed, current, candidate, work, output, baselinePath, baselineSha256, candidateSha256] = process.argv.slice(2);
 const controller = new AbortController();
 const cancel = () => controller.abort(new Error("Upgrade proof cancelled"));
 process.once("SIGINT", cancel);
 process.once("SIGTERM", cancel);
 try { await runUpgradeProofV1({ committed, current, candidate, work, output, baselinePath, baselineSha256, candidateSha256, signal: controller.signal }); }
 finally { process.off("SIGINT", cancel); process.off("SIGTERM", cancel); }
}

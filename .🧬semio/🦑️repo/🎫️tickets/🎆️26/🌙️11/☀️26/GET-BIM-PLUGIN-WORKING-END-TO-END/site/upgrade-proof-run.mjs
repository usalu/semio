/** 🚦 Runs both old cohorts and publishes an upgrade proof only after every check passes. */
import { spawn } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { existsSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { captureBrowserSuiteV1 } from "../bim-browser-suite.mjs";
import { withBimBrowserRuntimeV1 } from "../bim-browser-runtime.ts";
import { readGuardedBimBuildV1 } from "../bim-compiled-component.ts";
import { readPagesAcceptanceRecordV1 } from "../bim-pages-acceptance-bundle.mjs";
import { verifyPagesBrowserProofV1 } from "../bim-acceptance-runner.mjs";
import { verifyPagesSuiteEvidenceV1 } from "../bim-pages-visual-verdict.mjs";
import { withVerifiedCheckoutSnapshotV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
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
function run(suite, sourceRoot, args, env, signal) {
 signal?.throwIfAborted();
 return new Promise((done, reject) => {
  const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(suite.root, "site", "upgrade.mjs"), ...args], { stdio: "inherit", signal, killSignal: "SIGINT", env: { ...process.env, ...env, SEMIO_LANGUAGE: "en", BIM_SOURCE_ROOT: sourceRoot } });
  child.once("error", error => reject(signal?.reason ?? error)); child.once("exit", (code, signal) => code === 0 && !signal ? done() : reject(Error("Upgrade cohort failed " + (signal ?? code))));
 });
}

/** 🗂️ Creates a short unique root with separate paths for the two historical cohorts. */
export function createUpgradeRunV1(work) {
 if (!isAbsolute(work)) throw Error("Absolute upgrade work root required");
 mkdirSync(work, { recursive: true });
 const root = mkdtempSync(join(work, "u-"));
 return { root, committed: join(root, "c"), current: join(root, "n") };
}

/** 🧪 Executes the pinned real upgrade route for both cohorts and atomically publishes its local record. */
export async function runUpgradeProofV1({ committed, current, candidate, work, output, baselinePath, baselineSha256, candidateSha256, suite, sourceRoot, signal }) {
 signal?.throwIfAborted();
 if (![baselineSha256, candidateSha256].every(value => /^[a-f0-9]{64}$/u.test(value ?? ""))) throw Error("Expected full baseline and candidate pins");
 for (const key of ["committed", "current", "candidate", "work", "output", "baselinePath"]) if (typeof arguments[0][key] !== "string" || !arguments[0][key]) throw Error("Missing " + key);
 const bytes = read(baselinePath); if (hash(bytes) !== baselineSha256) throw Error("Baseline changed");
 const baseline = JSON.parse(bytes.toString("utf8"));
 const releaseSha256 = await candidateRelease(candidate, candidateSha256, signal);
 const checkoutPins = await expectedUpgradeCohortPinsV1(baseline, baseline.root, signal);
 if (!suite || !/^[a-f0-9]{64}$/u.test(suite.digest ?? "") || typeof suite.verify !== "function" || !isAbsolute(sourceRoot ?? "")) throw Error("Verified upgrade suite and source root required");
 await suite.verify();
 const expected = { candidateSha256, releaseSha256, baselineSha256, suiteSha256: suite.digest, cohorts: [] };
 const records = [];
 if (existsSync(output)) throw Error("Proof output already exists");
 const runId = randomUUID(), paths = createUpgradeRunV1(work);
 for (const [cohort, old] of [["committed", committed], ["current", current]]) {
  const expectedCohort = await cohortPin(baseline, cohort, old, signal);
  const checkoutPin = checkoutPins.find(pin => pin.cohort === cohort);
  if (JSON.stringify(expectedCohort) !== JSON.stringify(checkoutPin)) throw Error("Old cohort differs from reviewed checkout");
  const runWork = paths[cohort], result = runWork + ".json";
  await suite.verify();
  await run(suite, sourceRoot, [resolve(old), resolve(candidate), resolve(runWork), "en,de"], { SEMIO_UPGRADE_STRICT: "1", SEMIO_UPGRADE_COHORT_RESULT: resolve(result), SEMIO_OLD_BASELINE: resolve(baselinePath), SEMIO_OLD_BASELINE_SHA256: baselineSha256, SEMIO_OLD_COHORT: cohort, SEMIO_CANDIDATE_RECEIPT_SHA256: candidateSha256 }, signal);
  signal?.throwIfAborted();
  await suite.verify();
  const record=await readPagesAcceptanceRecordV1(resolve(result),"upgrade",signal);
  records.push(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(record))); expected.cohorts.push(expectedCohort);
  if (JSON.stringify(await cohortPin(baseline, cohort, old, signal)) !== JSON.stringify(expectedCohort)) throw Error("Old cohort changed during upgrade");
 }
 if (hash(read(baselinePath)) !== baselineSha256 || await candidateRelease(candidate, candidateSha256, signal) !== releaseSha256 || JSON.stringify(await expectedUpgradeCohortPinsV1(baseline, baseline.root, signal)) !== JSON.stringify(checkoutPins)) throw Error("Release identity changed during upgrade");
 const proof = { schema: "bim-pages-upgrade-proof/v1", candidateSha256, releaseSha256, baselineSha256, suiteSha256: suite.digest, cohorts: records };
 verifyUpgradeProofV1(proof, expected);
 const temporary = resolve(output) + "." + runId + ".tmp"; writeFileSync(temporary, JSON.stringify(proof) + "\n", { flag: "wx" });
 let published=false;
 try {
  signal?.throwIfAborted(); await suite.verify(); linkSync(temporary, output); published=true; await suite.verify();
 } catch(error) {
  if(published){const a=lstatSync(temporary,{throwIfNoEntry:false}),b=lstatSync(output,{throwIfNoEntry:false});if(a&&b&&a.dev===b.dev&&a.ino===b.ino)rmSync(output);}
  throw error;
 } finally { rmSync(temporary, { force: true }); }
 return proof;
}
/** 🛂 Requires the browser proof and guarded build before any upgrade work. */
export function upgradeProofArgumentsV1(args) {
 const [committed, current, candidate, work, output, baselinePath, baselineSha256, candidateSha256, browserPath, browserPin, sourceOrigin, buildPath, buildPin, extra] = args;
 if (extra || ![committed,current,candidate,work,output,baselinePath,browserPath,sourceOrigin,buildPath].every(value => isAbsolute(value ?? "")) || ![baselineSha256,candidateSha256,browserPin,buildPin].every(value => /^[a-f0-9]{64}$/u.test(value ?? ""))) throw Error("Provide absolute upgrade paths, baseline and candidate pins, browser proof path and pin, source origin, guarded build path and build pin");
 return {committed,current,candidate,work,output,baselinePath,baselineSha256,candidateSha256,browserPath,browserPin,sourceOrigin,buildPath,buildPin};
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
 const {committed,current,candidate,work,output,baselinePath,baselineSha256,candidateSha256,browserPath,browserPin,sourceOrigin,buildPath,buildPin}=upgradeProofArgumentsV1(process.argv.slice(2));
 const controller = new AbortController();
 const cancel = () => controller.abort(new Error("Upgrade proof cancelled"));
 process.once("SIGINT", cancel); process.once("SIGTERM", cancel);
 try {
  const bytes=await readPagesAcceptanceRecordV1(browserPath,"browser",controller.signal);
  const parsed=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
  const browser=verifyPagesBrowserProofV1(bytes,browserPin,parsed);
  if (browser.candidateSha256!==candidateSha256) throw Error("Browser proof identifies a different candidate");
  const profile=await verifyPagesSuiteEvidenceV1(dirname(browserPath),browser.suiteSha256,controller.signal);
  const build=await readGuardedBimBuildV1(buildPath,buildPin,controller.signal);
  if(build.candidateDigest!==browser.sourceCut||build.compiler.componentSha256!==browser.componentSha256||build.compiler.provenanceSha256!==browser.provenanceSha256)throw Error("Guarded build differs from browser proof");
  await withVerifiedCheckoutSnapshotV1({workspace:sourceOrigin,digest:browser.sourceCut,signal:controller.signal,immutableFiles:true},async held=>withBimBrowserRuntimeV1({sourceRoot:held.root,sourceCut:browser.sourceCut,buildPath,buildPin,signal:controller.signal},async runtime=>{
   const ticket=dirname(fileURLToPath(new URL("../bim-browser-suite.mjs",import.meta.url)));
   const suite=await captureBrowserSuiteV1({folder:join(ticket,"\u{1f5d1}\uFE0Fgenerated"),sourceRoot:held.root,runtime,signal:controller.signal,profile});
   try {
    if(suite.digest!==browser.suiteSha256)throw Error("Captured upgrade suite differs from browser acceptance");
    const runner=await import(pathToFileURL(join(suite.root,"site","upgrade-proof-run.mjs")).href);
    await suite.verify();
    await runner.runUpgradeProofV1({committed,current,candidate,work,output,baselinePath,baselineSha256,candidateSha256,suite,sourceRoot:runtime.root,signal:controller.signal});
   } finally {await suite.close();}
  }));
 } finally { process.off("SIGINT", cancel); process.off("SIGTERM", cancel); }
}

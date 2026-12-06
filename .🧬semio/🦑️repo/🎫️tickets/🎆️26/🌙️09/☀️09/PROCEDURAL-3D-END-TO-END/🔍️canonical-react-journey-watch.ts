/** 🧭️ Runs the canonical multi-role Chromium journey after the first live boot and interaction probe. */
import {readdir} from "node:fs/promises";
import {mkdirSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {deadlineMs, reactEvidence, runId, runWatchedProbe} from "./🔍️watch-evidence.mjs";
import {reactTransferEvidence} from "./🔍️react-transfer-evidence.mjs";
import {canonicalReactInput, canonicalReactLease, canonicalReactOrigin} from "./🔍️canonical-react-lease.mjs";
import {requireHeldExampleRoster} from "./🔍️held-example-roster.ts";
import {generation3dCatalogEvidence,verifyGeneration3dSourceCoverage} from "./generation3d-source-proof.mjs";
import {exactExampleRoster,requireLiveExampleRoster,requireSameLiveEvidence} from "./🔍️example-roster.mjs";
import {ORACLES,loadExampleOracles} from "./🐍️example-oracle.mjs";
import {readActivationReceipt} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";

const id=runId(process.env.SEMIO_PROBE_RUN_ID);
const deadline=Date.now()+deadlineMs(process.env.SEMIO_PROBE_DEADLINE);
const input=canonicalReactInput(process.env);

const evidence=join(import.meta.dir,"🗑️generated");
const marker=Bun.file(join(evidence,`canonical-react-${id}.started.json`));
async function firstProbeFinished() {
  if (!await marker.exists()) return false;
  const started=await marker.json();
  if (started.id!==id || !Number.isFinite(started.started) || !Number.isFinite(started.deadline) || Date.now()>started.deadline) throw Error("Expected React run marker is invalid or expired");
  if (!started.selected || started.firstComplete !== true) return false;
  if (JSON.stringify(started.input)!==JSON.stringify(input)) throw Error("React probe owner or source-cut identity differs");
  const windows=(await readdir(evidence)).filter(name=>name.startsWith(`probe-canonical-react-${id}-`));
  for (const run of windows) {
    const summaryFile=Bun.file(join(evidence,run,"summary.json"));
    if (!await summaryFile.exists()) continue;
    if (summaryFile.lastModified < started.started) continue;
    const summary=await summaryFile.json();
    const hoverFile=Bun.file(join(evidence,run,"bidirectional-hover.json"));
    const hover=await hoverFile.exists()?await hoverFile.json():null;
    if (!reactEvidence(id,run,summary,hover,started,summaryFile.lastModified,Date.now())) throw Error("Expected React probe completed without successful fresh hover evidence");
    return started;
  }
  return false;
}
let first;
while(!(first=await firstProbeFinished())) {
  if(Date.now()>=deadline) throw Error("Expected React probe did not finish before the deadline");
  await Bun.sleep(Math.min(5000,Math.max(1,deadline-Date.now())));
}
const runDeadline=Math.min(deadline,first.deadline);
const selected=canonicalReactLease(process.cwd(),input,first.selected);
if (!selected) throw Error("Canonical React lease vanished before the journey");
async function checkRoster(){
 if(input.cut!=="live")return requireHeldExampleRoster(process.cwd(),input.cut);
 const catalog=await generation3dCatalogEvidence(process.cwd(),"live"),examples=catalog.projection.playgrounds.find((row:{variant:string})=>row.variant==="generation3d")?.examples;
 const fixtures=requireLiveExampleRoster(examples);if(!exactExampleRoster(examples,Object.keys(ORACLES))||JSON.stringify(loadExampleOracles())!==JSON.stringify(ORACLES))throw Error("Live React oracle differs from declared catalog or fixture bytes");
 requireSameLiveEvidence(fixtures,requireLiveExampleRoster(examples));
 verifyGeneration3dSourceCoverage(process.cwd(),selected.layout.modules,readActivationReceipt(selected.layout.activation).plugins,catalog.projection);
 return {catalog:catalog.hashes,fixtures};
}
const roster=await checkRoster();
const url=canonicalReactOrigin(selected.lease)+"/?plugin=generation3d";
const response=await fetch(url,{signal:AbortSignal.timeout(5000)});
await response.body?.cancel();
if(!response.ok) throw Error("The canonical React route closed before the multi-role journey");
console.log("[DEBUG] The first live probe finished. Checking all authored examples across the canonical roles.");
const wire = await runWatchedProbe(runDeadline, [join(import.meta.dir, "wgpu-component-wire-proof.mjs"), "--activated=react", "--react-marker="+join(evidence,`canonical-react-${id}.started.json`), new URL(url).origin], {}, true);
if (wire !== 0) throw Error("Canonical React component wire verification failed");
const result = await runWatchedProbe(runDeadline, [join(import.meta.dir, "🐍️journey-probe.mjs")], {
  SEMIO_PROBE_URL: url,
  SEMIO_PROBE_OUT: "canonical-react-journey-" + id,
}, true);

if (result !== 0) throw Error("Canonical React authored journey failed");
if (!canonicalReactLease(process.cwd(),input,selected)) throw Error("Canonical React lease vanished during the journey");
const outName = `canonical-react-transfer-${id}`;
const transferDir = join(evidence, "journey", outName);
mkdirSync(join(evidence, "journey"), { recursive: true });
mkdirSync(transferDir);
const identity = { id, input, lease: selected.lease, process: selected.process, receiptSha256: selected.receiptSha256, url, started: Date.now() };
const identityPath = join(transferDir, "identity.json");
writeFileSync(identityPath, JSON.stringify(identity), { flag: "wx" });
console.log("[DEBUG] Checking mounted document export, import and reload.");
const transfer = await runWatchedProbe(runDeadline, [join(import.meta.dir, "react-journey-probe.mjs")], {
  SEMIO_PROBE_URL: url,
  SEMIO_PROBE_OUT: outName,
  SEMIO_PROBE_ONLY: "9",
  SEMIO_PROBE_MAX_MS: "480000",
}, true);
if (!canonicalReactLease(process.cwd(),input,selected)) throw Error("Canonical React lease vanished during the transfer");
const finalRoster=await checkRoster();if(input.cut==="live")requireSameLiveEvidence(roster,finalRoster);
const resultFile = Bun.file(join(transferDir, "results.json"));
if (transfer !== 0 || !await resultFile.exists()) throw Error("Canonical React transfer did not complete successfully");
const actual = await Bun.file(identityPath).json();
const rows = await resultFile.json();
if (Date.now() > runDeadline || !reactTransferEvidence({ expected: identity, actual, rows, modified: resultFile.lastModified, now: Date.now() })) throw Error("Canonical React transfer evidence is incomplete, stale or mismatched");
console.log("[DEBUG] Canonical React document transfer evidence accepted.");

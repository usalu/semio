/** 🌐️ Runs the WGPU journey against one fresh, source-witnessed listener. */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import { processIdentityOfV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { systemAncestryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import { loadFrameworkOsPlaygroundCatalog } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎮️playground/📚️catalog/🟦️.ts";
import { developmentRuntimeRoot, ACTIVATION_RECEIPT_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { deadlineMs, runId, runWatchedProbe } from "./🔍️watch-evidence.mjs";
import { listenerPids } from "./🔍️wgpu-listener.mjs";
import { rendererFiles, rendererHashes, validateWgpuIdentity, validateWgpuWitness } from "./🔍️canonical-wgpu-identity.mjs";
import { wgpuTransferEvidence } from "./🔍️wgpu-transfer-evidence.mjs";
import { ownedListener } from "./🔍️mounted-launch-policy.mjs";
import { exactExampleRoster, requireLiveExampleRoster } from "./🔍️example-roster.mjs";
import { ORACLES } from "./🐍️example-oracle.mjs";

const id = runId(process.env.SEMIO_PROBE_RUN_ID);
const deadline = Date.now() + deadlineMs(process.env.SEMIO_PROBE_DEADLINE);
const after = Number(process.env.SEMIO_PROBE_SERVE_AFTER), launch = {pid:Number(process.env.SEMIO_PROBE_LAUNCH_PID),startMs:Number(process.env.SEMIO_PROBE_LAUNCH_START)};
const logPath = process.env.SEMIO_PROBE_SERVE_LOG;
if (!logPath || !isAbsolute(logPath) || resolve(logPath) !== logPath) throw Error("Absolute fresh SEMIO_PROBE_SERVE_LOG required");
const playground = loadFrameworkOsPlaygroundCatalog<{variant:string;ports:{react:number;wgpu:number};examples:string[]}>(join(process.cwd(),"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated")).find(row => row.variant === "generation3d");
requireLiveExampleRoster(playground?.examples);
if (!exactExampleRoster(playground?.examples, Object.keys(ORACLES))) throw Error("Generation3D oracle differs from declared catalog");
const expectedPort = playground?.ports.wgpu;
const port = process.env.SEMIO_PROBE_PORT === undefined ? expectedPort! : Number(process.env.SEMIO_PROBE_PORT);
const requestedPid = process.env.SEMIO_PROBE_PID === undefined ? undefined : Number(process.env.SEMIO_PROBE_PID);
if (!Number.isSafeInteger(after) || after <= 0 || !Number.isSafeInteger(launch.pid) || launch.pid <= 0 || !Number.isSafeInteger(launch.startMs) || launch.startMs < after - 1000 || launch.startMs > Date.now() || (requestedPid !== undefined && (!Number.isSafeInteger(requestedPid) || requestedPid <= 0))) throw Error("Fresh recorded WGPU launch PID and start identity required");
const origin = `http://127.0.0.1:${port}`, url = origin + "/?plugin=generation3d";
const renderer = frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(process.cwd(), "products"), "prototype").renderer.directory;
const receipt = join(developmentRuntimeRoot(process.cwd(), "generation3d", "prototype", "wgpu"), "activation", ACTIVATION_RECEIPT_FILE);
const witnessPath = join(import.meta.dir, "🗑️generated", `wgpu-renderer-witness-${id}.json`);
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
async function verify(previous?: {process: {pid:number; startMs:number}; receiptHash:string; witnessHash:string}) {
  const pids = listenerPids(port), pid = pids[0];
  if (pids.length !== 1 || pid === undefined || (requestedPid !== undefined && requestedPid !== pid)) throw Error("Sole requested WGPU listener required");
  const observed = processIdentityOfV1(pid);
  ownedListener(pids, systemAncestryV1(process.platform,pid,64), launch, processIdentityOfV1(launch.pid), observed, after);
  const identity = validateWgpuIdentity({pid, after, port, expectedPort, logModified:statSync(logPath).mtimeMs, log:readFileSync(logPath,"utf8"), listenerPids:pids, process:observed, previous:previous?.process});
  const hashes = await rendererHashes(renderer), witnessBytes = readFileSync(witnessPath);
  validateWgpuWitness(JSON.parse(witnessBytes.toString()), id, after, hashes);
  const receiptHash = sha(readFileSync(receipt)), witnessHash = sha(witnessBytes);
  if (previous && (previous.receiptHash !== receiptHash || previous.witnessHash !== witnessHash)) throw Error("WGPU activation or renderer witness changed");
  for (const name of rendererFiles) {
    const response = await fetch(new URL("/renderer-modules/wgpu/" + name, origin), { signal: AbortSignal.timeout(30000) });
    if (!response.ok || !response.body) throw Error(`Served renderer unavailable: ${name}`);
    const hash = createHash("sha256");
    for await (const chunk of response.body) hash.update(chunk);
    if (hash.digest("hex") !== hashes[name]) throw Error(`Served renderer differs from witnessed publication: ${name}`);
  }
  return {process:identity, receiptHash, witnessHash};
}
let selected: Awaited<ReturnType<typeof verify>> | undefined, lastError: unknown;
while (!selected) {
  try { selected = await verify(); } catch (error) { lastError = error; }
  if (!selected) {
    if (Date.now() >= deadline) throw Error(`Canonical WGPU mount not ready: ${String(lastError)}`);
    await Bun.sleep(Math.min(5000, Math.max(1, deadline - Date.now())));
  }
}
const response = await fetch(url, { signal: AbortSignal.timeout(5000) });
if (!response.ok || !response.headers.get("content-type")?.includes("text/html")) throw Error("Canonical WGPU route is unavailable");
await response.body?.cancel();
const wire = await runWatchedProbe(deadline, [join(import.meta.dir, "wgpu-component-wire-proof.mjs"), "--activated=wgpu", origin], {}, true);
if (wire !== 0) throw Error("Canonical WGPU component wire verification failed");
await verify(selected);
const result = await runWatchedProbe(deadline, [join(import.meta.dir, "🐍️wgpu-journey-probe.mjs")], { SEMIO_PROBE_URL:url, SEMIO_PROBE_OUT:"wgpu-journey/canonical-" + id, SEMIO_PROBE_BOOT:"300", SEMIO_PROBE_ONLY:"" }, true);
await verify(selected);
if (result !== 0) throw Error("Canonical WGPU journey failed");
const outName = `wgpu-transfer/canonical-${id}`;
const transferDir = join(import.meta.dir, "🗑️generated", outName);
mkdirSync(join(import.meta.dir, "🗑️generated", "wgpu-transfer"), { recursive: true });
mkdirSync(transferDir);
const transferUrl = url + "&example=hexagonal-mushroom-column";
const identity = { id, pid:selected.process.pid, launch, port, after, logPath, origin, url:transferUrl, selected, started:Date.now() };
const identityPath = join(transferDir,"identity.json");
writeFileSync(identityPath,JSON.stringify(identity),{flag:"wx"});
const transfer = await runWatchedProbe(deadline,[join(import.meta.dir,"🐍️wgpu-transfer-probe.mjs")],{ SEMIO_PROBE_URL:transferUrl, SEMIO_PROBE_OUT:outName },true);
await verify(selected);
const resultsPath=join(transferDir,"results.json");
if (transfer !== 0 || Date.now() > deadline || !wgpuTransferEvidence({expected:identity, actual:JSON.parse(readFileSync(identityPath,"utf8")), result:JSON.parse(readFileSync(resultsPath,"utf8")), modified:statSync(resultsPath).mtimeMs, now:Date.now()})) throw Error("Canonical WGPU document transfer evidence is incomplete, stale or mismatched");
console.log("[DEBUG] Canonical WGPU document transfer evidence accepted.");

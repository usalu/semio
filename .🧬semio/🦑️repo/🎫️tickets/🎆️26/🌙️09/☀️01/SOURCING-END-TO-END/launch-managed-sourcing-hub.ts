import { strict as assert } from "node:assert";
import { appendFileSync, mkdirSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join } from "node:path";
import { runLifecycle } from "./retained-lifecycle.ts";
import { awaitManagedOwnerLine } from "./managed-owner-log.ts";
import { validateVerdicts } from "./functional-artifact-binding.ts";
import { readRetainedHubReadyReceiptV1, RETAINED_HUB_READY_PREFIX_V1, type RetainedHubReadyReceiptV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/📋️data.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import hubRoster from "./journey-hub-step-roster.json" with { type: "json" };
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { MODULE_PLUGIN_ROUTE, moduleDirectoryName } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";

const workspace = process.cwd();
const repo = process.env.SEMIO_REPO_BINARY || "repo";
const generated = join(import.meta.dir, "🗑️generated");
const toolkit = ["tools", "exec", "--light", "bun", "--"];
const origin = "http://127.0.0.1:8789";
const shell = "http://127.0.0.1:6084/";
const relayControl = "http://127.0.0.1:8791";
const extensionIds = ["sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const { systemAncestryV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
const { runOwnedCommand } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts"));

const ancestry = (pid: number) => systemAncestryV1(process.platform, pid, 32) as readonly { pid: number; started: string }[];
const watch = (stage: string, attempt: string) => (pid: number) => ({ command: repo, args: [...toolkit, import.meta.path, stage, attempt, String(pid)] });
const script = (name: string, env: Record<string, string | undefined>) => ({ command: repo, args: [...toolkit, join(import.meta.dir, name)], env });

async function available(port: number): Promise<void> {
  const check = createServer();
  await new Promise<void>((ready, reject) => { check.once("error", reject); check.listen(port, "127.0.0.1", ready); });
  await new Promise<void>((done, reject) => check.close(error => error ? reject(error) : done()));
}

async function execute(out: string, name: string, args: string[], env: Record<string, string | undefined>, limitMs: number): Promise<void> {
  await runOwnedCommand(repo, args, workspace, name, 0, {
    env, signal: AbortSignal.timeout(limitMs), input: "",
    output: { maximumBytes: 16_000_000, maximumLines: 250_000, stream: true },
    outputConsumer: bytes => appendFileSync(join(out, `${name}.log`), bytes),
  });
}

async function verifyHub(record: RetainedHubReadyReceiptV1, owner: { pid: number; started: string }): Promise<void> {
  const owns = () => ancestry(record.pid).some(row => row.pid === owner.pid && row.started === owner.started);
  assert.ok(owns(), "Retained Hub left its managed launcher");
  assert.equal(record.origin, origin);
  const response = await fetch(`${origin}/readyz`, { cache: "no-store", redirect: "error", signal: AbortSignal.timeout(5000) });
  assert.ok(response.status === 200 && response.body, "Retained Hub is not ready");
  const reader = response.body.getReader(), chunks: Uint8Array[] = [];
  let length = 0;
  try {
    for (;;) {
      const packet = await reader.read();
      if (packet.done) break;
      length += packet.value.byteLength;
      assert.ok(length <= 65536, "Retained Hub readiness exceeds its bounded envelope");
      chunks.push(packet.value);
    }
  } finally { await reader.cancel().catch(() => undefined); }
  const body = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(Buffer.concat(chunks)));
  assert.equal(body.schema, "semio.hub.readiness/v1");
  assert.equal(body.runId, record.runId);
  assert.equal(body.mode, "development");
  assert.equal(body.bindScope, "loopback");
  assert.equal(body.status, "ready");
  assert.equal(body.authentication?.kind, "local-bootstrap-pipe-v1");
  assert.equal(body.authentication?.bootstrapReady, true);
  assert.equal(body.authentication?.publicSessionIssuance, true);
  assert.ok(owns(), "Retained Hub left its managed launcher during readiness");
}

const [stage, name, pidValue, ...extra] = process.argv.slice(2);
assert.ok(name && /^[a-z0-9][a-z0-9-]{0,47}$/.test(name) && extra.length === 0);
const out = join(generated, name);
const recordPath = join(out, "hub-owner.json");
const readOwner = () => readFile(recordPath, "utf8").then(value => JSON.parse(value) as { receipt: unknown; owner: { pid: number; started: string } });

if (stage === "start") {
  assert.ok(pidValue === undefined || /^[a-f0-9]{64}$/u.test(pidValue));
  for (const port of [8789, 8791, 6084]) await available(port);
  mkdirSync(out, { mode: 0o700 });
  const args = ["./📜️script.ts", "dev", "hub", origin, "--packages", "stdio,stdio-text,gis,sourcing,space", pidValue ? `--source-cut=${pidValue}` : "--source-cut"];
  process.exit(await runLifecycle({ command:repo, args, env:{ ...process.env, SEMIO_BUILD_MODE:"release" } }, pid => ({ ...watch("hub", name)(pid), env: { ...process.env, S_PRESENCE_EXPECTED_SOURCE_CUT: pidValue } }), out));
}

const pid = Number(pidValue);
assert.ok(Number.isSafeInteger(pid) && pid > 1);
const processRow = ancestry(pid)[0];
assert.ok(processRow && processRow.pid === pid, "Managed acceptance process is unavailable");
const owner = { pid, started: processRow.started };
const owns = () => ancestry(pid)[0]?.started === owner.started;
const env = { ...process.env, SEMIO_BUILD_MODE:"prototype" };

if (stage === "hub") {
  const prefix = RETAINED_HUB_READY_PREFIX_V1.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
  const [, json] = await awaitManagedOwnerLine(join(out,"owner.log"), owns, new RegExp(`^${prefix}(.+)$`, "u"), 6 * 60 * 60 * 1000);
  const receipt = readRetainedHubReadyReceiptV1(JSON.parse(json!));
  if (process.env.S_PRESENCE_EXPECTED_SOURCE_CUT) assert.equal(receipt.sourceDigest, process.env.S_PRESENCE_EXPECTED_SOURCE_CUT);
  await verifyHub(receipt, owner);
  await writeFile(recordPath, JSON.stringify({ receipt, owner }) + "\n", { flag:"wx", mode:0o600 });
  const exactEnv = { ...env, S_PRESENCE_HUB_DATA: receipt.dataRoot, S_OS_HUB_BIN: receipt.binaryPath };
  await execute(out,"catalog",[...toolkit,join(import.meta.dir,"hub-acceptance.ts"),"--strict-extensions"],exactEnv,150_000);
  await verifyHub(receipt, owner);
  const catalogLog = await readFile(join(out,"catalog.log"),"utf8");
  const proof = JSON.parse(catalogLog.trimEnd().split(/\r?\n/u).at(-1)!);
  assert.ok(proof.ok === true && /^[a-f0-9]{64}$/u.test(proof.generationId));
  assert.deepEqual(proof.verifiedSourcingExtensionClaims, extensionIds);
  await writeFile(join(out,"catalog.json"),JSON.stringify({ ...proof, sourceCutDigest: receipt.sourceDigest, hubRunId: receipt.runId })+"\n",{flag:"wx"});
  await execute(out,"users",[...toolkit,join(import.meta.dir,"presence-live-users.ts")],exactEnv,120_000);
  const relayOut = join(out,"relay");
  mkdirSync(relayOut, { mode:0o700 });
  process.exit(await runLifecycle(script("presence-live-relay.ts", { ...env,S_RELAY_HUB:origin,S_RELAY_CONTROL:"8791" }),watch("relay",name),relayOut));
}

if (stage === "relay") {
  const [, relay] = await awaitManagedOwnerLine(join(out,"relay","owner.log"),owns,/^relay (http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}) control 8791$/u,60_000);
  assert.ok(relay && new URL(relay).port);
  const serveOut = join(out,"serve");
  mkdirSync(serveOut,{mode:0o700});
  const stored = await readOwner();
  const record = readRetainedHubReadyReceiptV1(stored.receipt);
  await verifyHub(record, stored.owner);
  const serveEnv = { ...env, S_OS_PORT: "6084", S_HUB_URL: relay, S_LOCAL_ONLY: undefined, S_LOCAL_RELAY_URL: undefined, S_LOCAL_RELAY_SECRET: undefined, SEMIO_VITE_HMR: "0", SEMIO_DEV_MODULE_SOURCE: "external-hub", S_DATA_DIR: join(out,"data"), SEMIO_VITE_CACHE_DIRECTORY: join(repositoryCachePartitionRootDataV1(workspace,"products"),"vite","sourcing-hub-test",name) };
  process.exit(await runLifecycle({ command: repo, args: ["./📜️script.ts", "dev", "playground", "sourcing", "react", "prototype", `--source-cut=${record.sourceDigest}`], env: serveEnv },watch("serve",name),serveOut));
}

assert.equal(stage,"serve");
await awaitManagedOwnerLine(join(out,"serve","owner.log"),owns,/^\[dev\] serving sourcing for agent .+ at http:\/\/(?:127\.0\.0\.1|0\.0\.0\.0):6084$/u,6 * 60 * 60 * 1000);
const hello = await fetch(shell,{signal:AbortSignal.timeout(10_000),redirect:"error"});
assert.equal(hello.status,200);
await hello.body?.cancel();
const localRoute = `${MODULE_PLUGIN_ROUTE}/${moduleDirectoryName("sourcing", specificOsDevBuildInventoryV1().plugins)}`;
for (const suffix of ["", "/🔣️.json"]) {
  const denied = await fetch(new URL(localRoute + suffix, shell), { signal: AbortSignal.timeout(10_000), redirect: "error" });
  assert.equal(denied.status, 404, `local Sourcing module route must be refused: ${suffix}`);
  assert.equal(denied.headers.get("x-semio-dev-module-source"), "external-hub", "linked Hub source guard must be active in the retained serve");
  await denied.body?.cancel();
}
const stored = await readOwner();
const record = readRetainedHubReadyReceiptV1(stored.receipt);
await verifyHub(record,stored.owner);
const journeyOut = join(out,"journeys");
const journeyEnv = { ...env,JOURNEY:"collaboration",JOURNEY_ARTIFACTS:journeyOut,SOURCING_HUB_ONLY:"1",SOURCING_HUB_SERVE_URL:shell,SOURCING_RELAY_CONTROL:relayControl };
await execute(out,"browser",[...toolkit,join(import.meta.dir,"journey-collaboration.ts"),"en","de"],journeyEnv,3600_000);
const rows = JSON.parse(await readFile(join(journeyOut,"collaboration.json"),"utf8"));
const proof = JSON.parse(await readFile(join(out,"catalog.json"),"utf8"));
validateVerdicts(rows,"collaboration",journeyEnv);
const generationStep = hubRoster.find(step => step.startsWith("hub: both browsers execute"));
assert.ok(generationStep);
for (const language of ["en","de"]) {
  assert.equal(rows.find((row:{step:string}) => row.step===`${language}: ${generationStep}`).evidence.generationId,proof.generationId);
  const evidence = rows.find((row:{step:string}) => row.step===`${language}: hub: both signed-in sessions verify published sourcing extensions`).evidence;
  assert.equal(evidence.generationId, proof.generationId);
  assert.equal(evidence.publishedExtensions.length, 2);
  for (const claims of evidence.publishedExtensions) assert.deepEqual(claims.map((claim:{pluginId:string})=>claim.pluginId),extensionIds);
}
await verifyHub(record,stored.owner);
assert.ok(owns(), "The managed Sourcing shell stopped during acceptance");

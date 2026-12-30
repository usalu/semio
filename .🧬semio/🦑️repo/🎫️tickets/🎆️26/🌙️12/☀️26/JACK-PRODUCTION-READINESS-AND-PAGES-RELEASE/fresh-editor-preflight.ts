import {readFullEditorTouchReportV1} from "./full-editor-touch-report.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { createGunzip } from "node:zlib";
import { readFile, realpath, mkdtemp, writeFile } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawn } from "node:child_process";
import { checkEvidence as checkObservedPublication } from "./browser-site-observer.mjs";
import touchTargets from "../../../../../../../🏢️semio-tech/🔣️jack/🧪️tests/mobile-graph-targets.json" with {type:"json"};

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const retainedComponent = "52cc9805e7d8adff31d7fedb923b4c14a559d71509a6a09e7167436c81a619ee";
const retainedCore = "401c4d0e6f480fbb0b923705660fa61d146ed51e36ac4d9dda4adba0c0c5c18e";
const retainedDecodedCore = "dfc7f0912ee460eb13e3cb41fef2ff1b1b0c7dcef0afd58cb39ffd8adb6cf93e";
const corePath = "🔌️plugin-modules/🔱️trinity/semio_hub_trinity_component.core.wasm.gz.bin";
const componentPath = "🔌️plugin-modules/🔱️trinity/🧾️receipt.json";
const selected = ["boot.first-visit", "type.run-at-once", "type.run-at-once-button", "type.run-at-once-text-kept"];
const legacy = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/RUN-JACK-END-TO-END-ON-ARTIFACTS/jack-site-acceptance.mjs");
const hash = (value: Uint8Array) => createHash("sha256").update(value).digest("hex");
const inside = (parent: string, child: string) => { const p = relative(parent, child); return !!p && p !== ".." && !p.startsWith("../") && !p.startsWith("..\\") && !isAbsolute(p); };

export function checkIdentity(a: any, component: any, manifest: any, paths: any, hashes: any) {
  assert.equal(a.schema, "semio.jack.fresh-editor-attestation/v1");
  assert.ok(typeof a.runId === "string" && a.runId.trim(), "Missing observed managed run id");
  assert.equal(a.exitCode, 0, "Managed run must have exited successfully");
  assert.ok(typeof a.completedAt === "string" && Number.isFinite(Date.parse(a.completedAt)), "Missing completion time");
  for (const key of ["outputRoot", "site", "rawComponent", "transpileReceipt", "componentSources", "sourceSnapshotDigest"]) assert.equal(a[key], paths[key], `Attested ${key} differs`);
  assert.ok(inside(paths.generated, paths.outputRoot), "Output must be inside this ticket generated directory");
  assert.equal(paths.site, paths.outputRoot, "Site must be the exact managed publication");
  assert.deepEqual(a.command, ["repo", "dev", "browser-site", "trinity-jack", "release", "--component-source=" + a.sourceSnapshotDigest, "--site-output=" + paths.outputRoot], "Managed command differs");
  assert.ok(typeof a.sourceSnapshotRoot === "string" && isAbsolute(a.sourceSnapshotRoot), "Missing absolute source snapshot");
  assert.match(a.sourceSnapshotDigest, /^[a-f0-9]{64}$/);
  assert.match(a.sourceTreeDigest, /^[a-f0-9]{64}$/);
  assert.match(a.rawComponentSha256, /^[a-f0-9]{64}$/);
  assert.equal(component.schema, "semio.plugin.component-receipt/v1");
  assert.equal(component.pluginId, "trinity");
  assert.equal(component.packageId, "semio:trinity");
  assert.equal(component.profile, "release");
  assert.equal(component.target, "wasm32-wasip2");
  assert.equal(component.sourceTreeDigest, a.sourceTreeDigest, "Component source ledger differs");
  assert.equal(component.wasmSha256, a.rawComponentSha256, "Raw component identity differs");
  assert.notEqual(component.wasmSha256, retainedComponent, "Retained component is not a fresh core");
  assert.equal(a.componentReceiptSha256, hashes.componentReceipt, "Component receipt differs");
  assert.equal(a.transpileReceiptSha256, hashes.transpileReceipt, "Transpile receipt differs");
  assert.equal(a.componentSourcesSha256, hashes.componentSources, "Component source file differs");
  assert.equal(manifest.version, 1);
  assert.equal(manifest.site, a.siteId, "Site id differs");
  assert.match(a.siteId, /^[a-f0-9]{16}$/);
  assert.ok(Array.isArray(manifest.files));
  const cores = manifest.files.filter((row: any) => row.path === corePath);
  assert.equal(cores.length, 1, "Primary core missing or duplicated");
  assert.match(cores[0].sha256, /^[a-f0-9]{64}$/);
  assert.notEqual(cores[0].sha256, retainedCore, "Retained primary core is not a fresh core");
  const receipts = manifest.files.filter((row: any) => row.path === componentPath);
  assert.equal(receipts.length, 1, "Published component receipt missing or duplicated");
  assert.equal(receipts[0].sha256, hashes.componentReceipt, "Published component receipt differs");
}

export function checkDecodedCore(digest: string) {
  assert.match(digest, /^[a-f0-9]{64}$/);
  assert.notEqual(digest, retainedDecodedCore, "Retained decoded primary core is not fresh");
}

/** 🧷️ Binds the independently checked editor cut to the process that installed its site. */
export function checkObserverIdentity(a: any, witness: any, record: any, manifestSha256: string): void {
  assert.equal(witness.schema, "semio.jack.browser-site-observer/v1");
  assert.equal(witness.runId, a.runId, "Observed run differs from the attestation");
  assert.equal(witness.site, a.site, "Observed destination differs from the attestation");
  assert.equal(witness.siteId, a.siteId, "Observed site differs from the attestation");
  assert.equal(witness.sourceSnapshotDigest, a.sourceSnapshotDigest, "Observed checkout differs from the descriptor capture");
  assert.deepEqual(witness.innerArgv, a.command, "Observed command differs from the attestation");
  assert.equal(witness.manifestSha256, manifestSha256, "Observed site manifest differs");
  assert.deepEqual(witness.repoRecord, record, "Observed Repo record differs from the current terminal record");
  assert.equal(Date.parse(a.completedAt), record.finishedAtMs, "Observed completion time differs");
}

/** 🧰️ Derives the editor attestation from observed publication and component receipt data. */
export function observedEditorAttestation(witness: any, component: any,
    paths: Readonly<{generated:string;outputRoot:string;site:string;rawComponent:string;transpileReceipt:string;componentSources:string;sourceSnapshotRoot:string;sourceSnapshotDigest:string}>,
    hashes: Readonly<{componentReceipt:string;transpileReceipt:string;componentSources:string}>) {
  return {
    schema: "semio.jack.fresh-editor-attestation/v1",
    ...paths,
    runId: witness.runId,
    exitCode: witness.repoRecord.exitCode,
    completedAt: new Date(witness.repoRecord.finishedAtMs).toISOString(),
    siteId: witness.siteId,
    command: witness.innerArgv,
    sourceTreeDigest: component.sourceTreeDigest,
    rawComponentSha256: component.wasmSha256,
    componentReceiptSha256: hashes.componentReceipt,
    transpileReceiptSha256: hashes.transpileReceipt,
    componentSourcesSha256: hashes.componentSources,
  };
}

/** 🧾️ Rechecks the ticket-local observer, captured terminal output and current Repo record. */
async function verifyObserver(a: any, site: string, generatedRoot: string, workspace: string): Promise<void> {
  const stem = basename(site);
  assert.equal(dirname(site), generatedRoot, "Observed site must be a direct generated child");
  const file = (suffix: string) => join(generatedRoot, stem + suffix);
  const [witnessBytes, terminalBytes, manifestBytes] = await Promise.all([
    readFile(file("-observer.json")), readFile(file("-terminal.json")), readFile(join(site, "semio-site.json")),
  ]);
  const witness = JSON.parse(witnessBytes.toString("utf8")), terminal = JSON.parse(terminalBytes.toString("utf8"));
  assert.equal(witness.terminal, file("-terminal.json"));
  assert.equal(witness.log, file("-observer.log"));
  assert.equal(terminal.log, witness.log);
  assert.equal(terminal.schema, "semio.jack.browser-site-observer-terminal/v1");
  assert.equal(terminal.streamError, null, "Observed output capture was incomplete");
  for (const key of ["site","cwd","innerArgv","outerArgv","request","requestSha256","memoryMiB","observedAt","sourceSnapshotDigest"]) {
    assert.deepEqual(terminal[key], witness[key], "Observed terminal " + key + " differs");
  }
  assert.equal(witness.terminalSha256, hash(terminalBytes), "Observed terminal bytes changed");
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(witness.log)) digest.update(chunk);
  assert.equal(digest.digest("hex"), witness.logSha256, "Observed output bytes changed");
  assert.equal(witness.logSha256, terminal.logSha256);
  assert.match(witness.runId, /^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u);
  const child = Bun.spawn(["repo","run-record","show",witness.runId,"--json"], {cwd:workspace, stdout:"pipe", stderr:"pipe"});
  const [output, errors, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  assert.equal(status, 0, errors);
  const record = JSON.parse(output), manifestSha256 = hash(manifestBytes);
  checkObserverIdentity(a, witness, record, manifestSha256);
  const observed = checkObservedPublication({
    ...terminal, expectedRoot: workspace, expectedSourceSnapshotDigest: a.sourceSnapshotDigest, record, terminalWritten: true, inventoryVerified: true,
    manifest: JSON.parse(manifestBytes.toString("utf8")), manifestBefore: witness.manifestSha256, manifestAfter: manifestSha256,
  });
  assert.deepEqual(observed, { runId: witness.runId, siteId: witness.siteId });
}

async function verifyDecodedCore(site: string) {
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(join(site, corePath)).pipe(createGunzip())) digest.update(chunk);
  checkDecodedCore(digest.digest("hex"));
}

export function checkReport(report: any, site: string) {
  assert.equal(resolve(report.target), site, "Editor report target differs");
  assert.equal(report.gpu, false);
  assert.ok(Array.isArray(report.results));
  assert.equal(report.results.length, selected.length, "Unexpected editor report rows");
  for (const id of selected) {
    const rows = report.results.filter((row: any) => row.step === id);
    assert.equal(rows.length, 1, `Missing or duplicated editor step ${id}`);
    assert.equal(rows[0].state, "passed", `Editor step did not pass: ${id}`);
  }
}

/** 📱️ Requires the touch acceptance to describe this exact verified site and manifest. */
export function checkTouchReport(report:any,site:string,siteId:string,manifestSha256:string):void {
  assert(report&&typeof report==="object"&&!Array.isArray(report),"Touch report missing");
  assert.equal(report.schema,"semio.jack.mobile-touch-acceptance/v1");
  assert.equal(report.site,site,"Touch report site differs");assert.equal(report.siteId,siteId,"Touch report site ID differs");assert.equal(report.manifestSha256,manifestSha256,"Touch report manifest differs");
  assert.equal(report.browser,"chromium");assert.deepEqual(report.viewport,touchTargets.viewport);assert.equal(report.emulatedTouch,true);assert.equal(report.node,touchTargets.node.id);assert.equal(report.edge,touchTargets.edge.id);assert.equal(report.keyboard,true);assert.equal(report.locale,"de");
  assert(Array.isArray(report.wasmRequests)&&report.wasmRequests.every((name:unknown)=>typeof name==="string")&&report.wasmRequests.includes("try/trinity_jack_lsp_bg.wasm"),"Published playground Wasm request missing");
}

/** 📥️ Reads and validates the exclusive touch report; missing or malformed evidence refuses. */
export async function readTouchReportV1(path:string,site:string,siteId:string,manifestSha256:string):Promise<Buffer>{
  const bytes=await readFile(path);checkTouchReport(JSON.parse(bytes.toString("utf8")),site,siteId,manifestSha256);return bytes;
}

async function command(script: string, args: string[], env = process.env) {
  console.log("Running", script, ...args);
  await new Promise<void>((done, fail) => {
    const child = spawn("repo", [script, ...args], { stdio: "inherit", env });
    child.on("error", fail);
    child.on("exit", (status, signal) => status === 0 ? done() : fail(Error(`${script} failed: ${status ?? signal}`)));
  });
}

async function run() {
  const args = process.argv.slice(2);
  assert.equal(args.length, 6, "Usage: repo fresh-editor-preflight.ts <site> <transpile receipt> <raw component> <descriptor source snapshot> <component sources> <full snapshot digest>");
  assert.ok(args.slice(0, 5).every(isAbsolute), "All input paths must be explicit absolute paths");
  const [site, transpileReceipt, rawComponent, sourceSnapshotRoot, componentSources] = await Promise.all(args.slice(0, 5).map(path => realpath(path)));
  const sourceSnapshotDigest = args[5]!;
  assert.match(sourceSnapshotDigest, /^[a-f0-9]{64}$/);
  const [generatedRoot, ticketRoot] = await Promise.all([realpath(generated), realpath(ticket)]);
  assert.equal(dirname(site), generatedRoot, "Observed site must be a direct generated child");
  const workspace = resolve(ticketRoot, "../../../../../../..");
  const paths = { outputRoot: site, site, rawComponent, transpileReceipt, componentSources, generated: generatedRoot, sourceSnapshotRoot, sourceSnapshotDigest };
  const readIdentity = async () => {
    const [componentBytes, transpileBytes, manifestBytes, sourcesBytes] = await Promise.all([
      readFile(join(site, componentPath)), readFile(transpileReceipt), readFile(join(site, "semio-site.json")), readFile(componentSources),
    ]);
    return {
      component: JSON.parse(componentBytes.toString("utf8")),
      manifest: JSON.parse(manifestBytes.toString("utf8")),
      hashes: { componentReceipt: hash(componentBytes), transpileReceipt: hash(transpileBytes), componentSources: hash(sourcesBytes) },
    };
  };
  const witness = JSON.parse(await readFile(join(generatedRoot, basename(site) + "-observer.json"), "utf8"));
  const current = await readIdentity();
  const a = observedEditorAttestation(witness, current.component, paths, current.hashes);
  checkIdentity(a, current.component, current.manifest, paths, current.hashes);
  const verifySource = () => command(join(ticket, "verify-component-snapshot.ts"),
    [sourceSnapshotRoot, sourceSnapshotDigest, join(site, componentPath), componentSources, rawComponent]);
  const verifyIdentity = async () => {
    const current = await readIdentity();
    checkIdentity(a, current.component, current.manifest, paths, current.hashes);
  };
  await verifySource();
  await command(join(ticket, "stage-pages.ts"), [site, "--verify"]);
  await verifyObserver(a, site, generatedRoot, workspace);
  await verifyDecodedCore(site);
  await command(join(ticket, "prove-editor-cores.ts"), [site, transpileReceipt, rawComponent]);
  const reportDir = await mkdtemp(join(generatedRoot, "fresh-editor-preflight-"));
  await command(legacy, [site, reportDir, "--only", "boot.first-visit,type.run-at-once"]);
  checkReport(JSON.parse(await readFile(join(reportDir, "report.json"), "utf8")), site);
  const touchReport=join(reportDir,"mobile-touch.json"),manifestSha256=hash(await readFile(join(site,"semio-site.json")));
  await command(join(ticket,"fresh-mobile-touch.ts"),[site,a.siteId,touchReport]);
  const touchBytes=await readTouchReportV1(touchReport,site,a.siteId,manifestSha256);
  const editorTouchReport=join(reportDir,"full-editor-touch.json"),touchSite={site,siteId:a.siteId,manifestSha256};
  await command(join(ticket,"full-editor-touch.ts"),[site,a.siteId,editorTouchReport]);
  const editorTouchBytes=await readFullEditorTouchReportV1(editorTouchReport,touchSite);
  const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("JACK_")));
  Object.assign(env, { JACK_EDITOR_SITE_ROOT: site, JACK_CANCEL_REPETITIONS: "2", JACK_CANCEL_MAX_MS: "1000" });
  await command(join(ticket, "editor-typed-cancel-probe.mjs"), [], env);
  await verifyIdentity();
  await verifySource();
  await command(join(ticket, "stage-pages.ts"), [site, "--verify"]);
  await verifyObserver(a, site, generatedRoot, workspace);
  await verifyDecodedCore(site);
  await command(join(ticket, "prove-editor-cores.ts"), [site, transpileReceipt, rawComponent]);
  const finalTouchBytes=await readTouchReportV1(touchReport,site,a.siteId,hash(await readFile(join(site,"semio-site.json"))));assert.equal(hash(finalTouchBytes),hash(touchBytes),"Touch report changed");
  const finalEditorTouchBytes=await readFullEditorTouchReportV1(editorTouchReport,touchSite);
  assert(finalEditorTouchBytes.equals(editorTouchBytes),"Full-editor touch report changed");
  const attestation = join(reportDir, "attestation.json");
  const touchReportSha256=hash(finalTouchBytes),editorTouchReportSha256=hash(finalEditorTouchBytes);
  await writeFile(attestation, JSON.stringify({...a,touchReport,touchReportSha256,editorTouchReport,editorTouchReportSha256,touchManifestSha256:manifestSha256}, null, 2) + "\n", { flag: "wx" });
  console.log(JSON.stringify({ result: "passed", runId: a.runId, sourceTreeDigest: a.sourceTreeDigest, sourceSnapshotDigest, site: a.siteId, rawComponentSha256: a.rawComponentSha256, componentReceiptSha256: a.componentReceiptSha256, transpileReceiptSha256: a.transpileReceiptSha256, componentSourcesSha256: a.componentSourcesSha256, touchReport,touchReportSha256,editorTouchReport,editorTouchReportSha256,reportDir, attestation }));
}

if (import.meta.main) await run();

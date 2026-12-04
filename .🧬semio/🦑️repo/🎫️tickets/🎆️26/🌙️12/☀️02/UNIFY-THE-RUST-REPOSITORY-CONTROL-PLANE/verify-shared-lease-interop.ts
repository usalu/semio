import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const ticket = resolve(import.meta.dir);
const scratch = await mkdtemp(join(ticket, "🗑️generated", "w"));
const leaseDir = join(scratch, "leases");
const imageDir = join(scratch, "image");
const binary = process.env.SEMIO_LEASE_INTEROP_BINARY ?? join(ticket, "🗑️generated", "entry", "debug", "lease-wire-proof");
const modulePath = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
const { acquireQueuedResourceLease, resourceLeasePathV1 } = await import(pathToFileURL(modulePath).href);
const signal = new AbortController().signal;
const resource = "native-fixed-image:" + imageDir;
const lease = (mode: "shared" | "exclusive", owner: string, timeoutMs = 10000) =>
  acquireQueuedResourceLease({directory:leaseDir, resource, mode, owner, signal, timeoutMs, sharedCohort:mode==="shared"});
const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
async function start(expectedResource = resource) {
  const child = spawn(binary, [resourceLeasePathV1(leaseDir, resource), expectedResource], {stdio:["pipe","pipe","pipe"]});
  let stdout = "", stderr = "";
  child.stdout.on("data", chunk => stdout += chunk);
  child.stderr.on("data", chunk => stderr += chunk);
  const ended = once(child, "exit").then(([code, signal]) => ({code, signal, stdout, stderr}));
  return { child, ended, out:() => stdout, err:() => stderr };
}
async function held(process: Awaited<ReturnType<typeof start>>) {
  for (let i=0;i<200;i++) {
    if (process.out().includes("held\n")) return;
    if (process.child.exitCode !== null || process.child.signalCode !== null) throw Error("Rust exited before hold: " + process.err());
    await sleep(25);
  }
  process.child.kill();
  throw Error("Rust did not acknowledge a held reader");
}
async function finish(process: Awaited<ReturnType<typeof start>>) {
  process.child.stdin.end("\n");
  const result = await Promise.race([process.ended, sleep(5000).then(() => { throw Error("Rust failed to close"); })]);
  assert.equal(result.code,0, result.stderr);
}
await mkdir(leaseDir,{recursive:true});
await mkdir(imageDir,{recursive:true});
let js: Awaited<ReturnType<typeof lease>> | undefined;
let rust: Awaited<ReturnType<typeof start>> | undefined;
try {
  js = await lease("shared","js-shared");
  rust = await start();
  await held(rust);
  const second = await lease("shared","js-cohort");
  second.release();
  js.release(); js=undefined;
  const blocked = await lease("exclusive","js-writer",300).then(value => { value.release(); return undefined; }, error => error);
  assert(blocked instanceof Error && /timed out/i.test(blocked.message), "JS writer must time out on Rust shared transaction: " + String(blocked));
  await finish(rust); rust=undefined;
  js = await lease("exclusive","js-writer-after");
  const rejected = await start();
  const duringWriter = await Promise.race([rejected.ended, sleep(5000).then(() => { rejected.child.kill(); throw Error("Rust did not refuse writer contention"); })]);
  assert.notEqual(duringWriter.code, 0, "Rust reader entered under JS exclusive");
  assert(!duringWriter.stdout.includes("held\n"));
  js.release(); js=undefined;
  rust = await start();
  await held(rust);
  await finish(rust); rust=undefined;
  const wrong = await start(resource + ":foreign");
  const foreign = await Promise.race([wrong.ended, sleep(5000).then(() => { wrong.child.kill(); throw Error("Rust identity check did not finish"); })]);
  assert.notEqual(foreign.code,0,"Rust accepted a foreign resource identity");
  assert(!foreign.stdout.includes("held\n"));
  rust = await start();
  await held(rust);
  rust.child.kill("SIGKILL");
  const killed = await rust.ended;
  assert.notEqual(killed.signal, null, "Rust was not terminated");
  rust=undefined;
  js = await lease("exclusive","js-final");
  js.release(); js=undefined;
  if (process.env.SEMIO_PROOF_DIRECTORY_ADMISSION === "1") {
    const gate = new Database(resourceLeasePathV1(leaseDir,"resource-directory-admission:v1"),{readwrite:true,create:false});
    try {
      gate.exec("BEGIN EXCLUSIVE");
      const stopped = await start();
      const result = await Promise.race([stopped.ended, sleep(5000).then(()=>{stopped.child.kill();throw Error("Rust entered a directory under retirement");})]);
      assert.notEqual(result.code,0);
      assert(!result.stdout.includes("held\n"));
      gate.exec("ROLLBACK");
    } finally { gate.close(); }
    rust=await start(); await held(rust); await finish(rust); rust=undefined;
  }
  console.log(JSON.stringify({version:1, sharedCoexistence:true, writerBlockedByRust:true, rustBlockedByWriter:true, releaseAndReacquire:true, exitCleanup:true, foreignIdentityRejected:true, directoryAdmission:process.env.SEMIO_PROOF_DIRECTORY_ADMISSION==="1",queueAdmissionByRust:false}));
} finally {
  if (rust) { rust.child.kill(); await rust.ended.catch(()=>{}); }
  js?.release();
  await rm(scratch,{recursive:true,force:true});
}

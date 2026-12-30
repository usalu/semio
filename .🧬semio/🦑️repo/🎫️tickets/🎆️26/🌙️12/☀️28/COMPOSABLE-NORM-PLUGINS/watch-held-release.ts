/** ⏳️ Waits for the observed release, then retains a verified release lane through the native guest law. */
import assert from "node:assert/strict";
import { readFile, stat } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { guestLawTestName, requireGuestLawEvidence, validateRelease } from "./validate-release-receipt.ts";
import {requireHeldSuccessorV1,requireLockedRefusalV1,lockedRefusalRetryArgsV1,lockedPredecessorId,successorPredecessorCapture,successorPredecessorId} from "./held-successor-guard.ts";

const runPath = resolve(".cache/f/runs/20261229T152604422Z-52418-l8htpf/run.json");
const ticket = import.meta.dir;
const originalCapture = resolve(ticket, "🗑️generated/channel29-locked-release-capture.json");
const previousHeldCapture = resolve(ticket, "🗑️generated/channel29-held-release-capture.json");
const groupPath = resolve("🌎️hub/🧩️compositions/📕️norm/🧪️tests/♻️group-lifecycle/🔣️.json");
const guestLaws = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🏛️guest-laws/📦️packages/🦀️rust/Cargo.toml";
const read = async (path: string) => JSON.parse(await readFile(path, "utf8"));
const originalArgs: string[] = await read(resolve(ticket, "release-invocation.json"));
const options = Bun.argv.slice(2);
const retryCompileFailure = options[0] === "--after-compile-failure";
const refreshPathLock = options[1] === "--refresh-path-lock";
const predecessor = options[2]?.match(/^--after-held-failure=(\d{8}T\d{9}Z-(\d+)-[a-z0-9]+)$/u);
const currentPredecessor = options[1] === "--after-current-held-failure";
const lockedRefusal = options[1] === "--after-locked-refusal";
assert(options.length === 0 || retryCompileFailure && (options.length === 1 || options.length === 2 && (currentPredecessor || lockedRefusal) || refreshPathLock && (options.length === 2 || options.length === 3 && predecessor)), "Unexpected release continuation option");
const heldCapture = lockedRefusal ? resolve(ticket, `🗑️generated/release-after-${lockedPredecessorId}.json`) : currentPredecessor ? resolve(ticket, `🗑️generated/release-after-${successorPredecessorId}.json`) : predecessor ? resolve(ticket, `🗑️generated/release-after-${predecessor[1]}.json`) : previousHeldCapture;
const deadline = Date.now() + 6 * 60 * 60_000;
if (lockedRefusal) {
  const previous=resolve(".cache/f/runs",lockedPredecessorId),capturePath=resolve(ticket,"🗑️generated",`release-after-${successorPredecessorId}.json`);
  console.log("Waiting for the locked held refusal: "+lockedPredecessorId);
  for (;;) {
    const run=await read(resolve(previous,"run.json"));
    assert.equal(run.id,lockedPredecessorId);assert.equal(run.pid,5050);
    if(run.state!=="running"){
      const outputPath=resolve(previous,"output.log"),outputStat=await stat(outputPath);
      assert(outputStat.size<=128*1024*1024,"Predecessor output exceeds the observation bound");
      requireLockedRefusalV1(run,await read(capturePath),(await stat(capturePath)).mtimeMs,await readFile(outputPath,"utf8"),originalArgs,resolve("."));
      break;
    }
    assert(Date.now()<deadline,"Locked held release did not finish in the observation window");await Bun.sleep(10_000);
  }
  await stat(heldCapture).then(()=>{throw Error("Successor capture already exists");},error=>{if(error.code!=="ENOENT")throw error;});
}
if (currentPredecessor) {
  const previous=resolve(".cache/f/runs",successorPredecessorId),capturePath=resolve(ticket,"🗑️generated",successorPredecessorCapture);
  console.log("Waiting for the current held compiler to finish: "+successorPredecessorId);
  for (;;) {
    const run=await read(resolve(previous,"run.json"));
    assert.equal(run.id,successorPredecessorId);assert.equal(run.pid,87601);
    if(run.state!=="running"){
      const outputPath=resolve(previous,"output.log"),outputStat=await stat(outputPath);
      assert(outputStat.size<=128*1024*1024,"Predecessor output exceeds the observation bound");
      const capture=await read(capturePath),mtime=(await stat(capturePath)).mtimeMs,output=await readFile(outputPath,"utf8"),args:string[]=await read(resolve(ticket,"release-invocation.json"));
      requireHeldSuccessorV1(run,capture,mtime,output,args.flatMap((arg,i)=>arg==="-p"?[args[i+1]!]:[]));
      const facade=await readFile(resolve("🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs"),"utf8");
      assert.match(facade,/^\s*pub use semio_framework_replication_causal::\{RetainedTransitionRowComparison, ScopedTransitionRowComparison\};\s*$/mu,"Current replication facade must forward the missing comparison");
      break;
    }
    assert(Date.now()<deadline,"Current held release did not finish in the observation window");await Bun.sleep(10_000);
  }
  await stat(heldCapture).then(()=>{throw Error("Successor capture already exists");},error=>{if(error.code!=="ENOENT")throw error;});
}
if (predecessor) {
  const [ , runId, pid ] = predecessor;
  const previous = resolve(".cache/f/runs", runId!);
  console.log("Waiting for the failed held compiler to finish its independent units: " + runId);
  for (;;) {
    const run = await read(resolve(previous, "run.json"));
    assert.equal(run.id, runId);
    assert.equal(run.pid, Number(pid));
    assert(run.command.includes("watch-held-release.ts --after-compile-failure --refresh-path-lock"));
    if (run.state !== "running") {
      assert.equal(run.state, "failed");
      const capture = await read(previousHeldCapture);
      assert((await stat(previousHeldCapture)).mtimeMs >= run.startedAtMs, "Previous held capture predates its invocation");
      assert.equal(capture.schema, "semio.cargo.capture/v1");
      assert.equal(capture.exit.status, 101);
      assert.equal(capture.exit.capacity, "none");
      const output = await readFile(resolve(previous, "output.log"), "utf8");
      assert.deepEqual([...new Set([...output.matchAll(/^error: could not compile `([^`]+)`/gmu)].map(row => row[1]))].sort(), [
        "semio-plugin-instance-docs-envelope", "semio-plugin-instance-original-typing", "semio-plugin-runtime-exchange",
      ], "Review additional compiler failures before retrying");
      break;
    }
    assert(Date.now() < deadline, "Previous held release did not finish in the observation window");
    await Bun.sleep(10_000);
  }
}
console.log("Waiting for the original release run before starting the held retry");
let originalStatus: number;
for (;;) {
  const run = await read(runPath);
  assert.equal(run.pid, 52418);
  if (run.state !== "running") {
    originalStatus = run.exitCode;
    const success = run.state === "finished" && originalStatus === 0;
    const compileFailure = run.state === "failed" && originalStatus === 101;
    const interrupted = ["failed", "cancelled"].includes(run.state) && originalStatus === 130;
    assert(retryCompileFailure ? compileFailure || interrupted : success, "Original release exited with an unexpected status");
    break;
  }
  assert(Date.now() < deadline, "Original release did not finish in the observation window");
  await Bun.sleep(10_000);
}
if (originalStatus === 130) {
  const output = await readFile(resolve(dirname(runPath), "output.log"), "utf8");
  assert(output.includes("error: could not compile `semio-os-store-engine-derived`"));
  assert(output.includes("cannot find type `RetainedTransitionRowComparison`"));
  assert(output.includes("cannot find value `EDIT_MAXIMUM_BYTES`"));
} else {
  const original = await read(originalCapture);
  assert.equal(original.schema, "semio.cargo.capture/v1");
  assert.equal(original.exit.status, originalStatus);
  assert.equal(original.exit.capacity, "none");
  if (originalStatus === 0) assert(original.observation && original.receipt, "Original release requires a complete observation");
}
const captureIndex = originalArgs.findIndex(arg => arg.startsWith("--capture="));
assert(captureIndex > 0 && originalArgs.filter(arg => arg.startsWith("--capture=")).length === 1);
assert.equal(resolve(originalArgs[captureIndex]!.slice("--capture=".length)), originalCapture);
const args = lockedRefusal ? lockedRefusalRetryArgsV1(originalArgs,originalCapture,heldCapture) : [...originalArgs];
if (!lockedRefusal) {
  args[captureIndex] = "--capture=" + heldCapture;
  args.splice(captureIndex, 0, "--hold");
  if (refreshPathLock) {
    const index = args.indexOf("--locked");
    assert(index > args.indexOf("--") && index === args.lastIndexOf("--locked"), "Expected one explicit Cargo lock constraint");
    args.splice(index, 1);
  }
}
const { members } = await read(groupPath);
const expected: string[] = members.map((member: {component: string}) => member.component);
console.log("Starting held incremental release retry");
const build = Bun.spawn(["repo", ...args], { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
let held: {reason: string; version: number; status: number; target: string; capture: string} | undefined;
try {
  const decoder = new TextDecoder();
  let pending = "";
  for await (const chunk of build.stdout) {
    const text = decoder.decode(chunk, {stream: true});
    process.stdout.write(text);
    pending += text;
    const lines = pending.split("\n");
    pending = lines.pop()!;
    for (const line of lines) {
      if (!line.startsWith("{")) continue;
      let value: any;
      try { value = JSON.parse(line); } catch { continue; }
      if (value.reason === "semio-cargo-held") { held = value; break; }
    }
    assert(pending.length <= 1_048_576, "Unexpected held output length");
    if (held) break;
  }
  assert(held && held.version === 1 && typeof held.target === "string" && typeof held.capture === "string", "Cargo exited without lane custody");
  const directory = await validateRelease(heldCapture, held, expected);
  console.log("Verified held release artifacts in " + directory);
  const guest = Bun.spawn(["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--manifest-path", guestLaws, "--lib", "--", "--ignored", "--exact", guestLawTestName], {
    env: { ...process.env, SEMIO_COMPONENT_GROUP: groupPath, SEMIO_COMPONENT_GROUP_DIST: directory }, stdout: "pipe", stderr: "inherit", stdin: "ignore",
  });
  const evidence: string[] = [];
  const record = (line: string) => {
    if (line.startsWith("test ")) evidence.push(line.trimEnd());
  };
  let guestPending = "";
  for await (const text of guest.stdout.pipeThrough(new TextDecoderStream())) {
    process.stdout.write(text);
    const lines = (guestPending + text).split("\n");
    guestPending = lines.pop()!;
    for (const line of lines) record(line);
  }
  record(guestPending);
  const result = await guest.exited;
  assert.equal(result, 0, "Native guest law failed");
  requireGuestLawEvidence(evidence);
  assert.equal(await validateRelease(heldCapture, held, expected), directory, "Held artifacts changed during the guest law");
  console.log("Native component group law passed with retained release artifact custody");
} finally {
  build.stdin.end();
  const status = await build.exited;
  if (status !== 0) throw Error("Held release retry exited " + status);
}

/** 🔁️ Retries a failed exact guest and runs the existing Pages acceptance chain. */
import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { readFile, statfs } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readLaneV1, extendGuardedLaneRestartHoldV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import { selectedLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🟦️.ts";

const [previous, guestCut, guestDigest, hostCut, hostDigest, threads = "1", ...flags] = process.argv.slice(2);
const fresh = previous === "fresh";
const verified = flags.find(arg => arg.startsWith("--admitted-predecessor="))?.slice("--admitted-predecessor=".length);
const memory = flags.find(arg => arg.startsWith("--native-memory="))?.slice("--native-memory=".length);
const attached = flags.find(arg => arg.startsWith("--attach-reservation="))?.slice("--attach-reservation=".length);
const waitReachable = flags.includes("--wait-reachable");
const prepareRun = flags.find(arg => arg.startsWith("--prepared-emitter-run="))?.slice("--prepared-emitter-run=".length);
const idleWaiter = flags.find(arg => arg.startsWith("--after-idle-waiter="))?.slice("--after-idle-waiter=".length);
const previousReleaseGate = flags.find(arg => arg.startsWith("--after-release-gate="))?.slice("--after-release-gate=".length);
const placements = flags.filter(arg => arg.startsWith("--offload="));
assert.ok(placements.length <= 1);
const placement = placements[0]?.slice("--offload=".length) ?? "distribute";
assert.match(placement, /^(?:distribute|finals|pin:g[0-9]+-(?:m[0-9]+|server))$/u);
const storage = flags.filter(arg => !arg.startsWith("--admitted-predecessor=") && !arg.startsWith("--native-memory=") && !arg.startsWith("--attach-reservation=") && !arg.startsWith("--prepared-emitter-run=") && !arg.startsWith("--after-idle-waiter=") && !arg.startsWith("--after-release-gate=") && !arg.startsWith("--offload=") && arg !== "--wait-reachable");
const runPattern = /^(\d{8}T\d{9}Z-\d+-[a-z0-9]+)$/u;
const warmForecast = storage.length === 1 && storage[0].startsWith("--warm-forecast=") ? storage[0].slice("--warm-forecast=".length) : undefined;
const [mount, keepId, collectId] = warmForecast === undefined ? storage : [];
if (fresh) assert.ok(storage.length === 0 && verified === undefined && attached === undefined);
else assert.match(previous, runPattern);
if (warmForecast !== undefined) assert.match(warmForecast, runPattern);
if (prepareRun !== undefined) { assert.ok(fresh); assert.match(prepareRun, runPattern); }
if (idleWaiter !== undefined) {
  assert.ok(fresh && memory === undefined && prepareRun !== undefined);
  assert.match(idleWaiter, runPattern);
}
if (previousReleaseGate !== undefined) { assert.ok(fresh); assert.match(previousReleaseGate, runPattern); }
if (verified !== undefined) assert.match(verified, runPattern);
if (memory !== undefined) assert.ok(/^[1-9][0-9]*$/u.test(memory) && Number.isSafeInteger(Number(memory)));
if (attached !== undefined) assert.match(attached, runPattern);
assert.ok(attached === undefined || memory === undefined);
assert.ok(attached === undefined || placements.length === 0);
assert.ok(!waitReachable || memory !== undefined);
for (const digest of [guestDigest, hostDigest]) assert.match(digest, /^[a-f0-9]{64}$/u);
assert.match(threads, /^[12]$/u);
assert.equal(Boolean(mount), Boolean(keepId && collectId));
if (mount) {
  for (const id of [keepId, collectId]) assert.match(id, /^p[a-f0-9]{6}$/u);
  assert.notEqual(keepId, collectId);
}
const coldFreeBytes = 6978492403;
const root = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const stop = new AbortController();
const abort = () => stop.abort();
const receipt = async id => {
  const run = JSON.parse(await readFile(join(root, ".cache/f/runs", id, "run.json"), "utf8"));
  assert.equal(run.id, id);
  return run;
};
const waitForReceipt = async id => {
  for (;;) {
    const record = await receipt(id);
    if (record.state !== "running") return record;
    await delay(5000, undefined, { signal: stop.signal });
  }
};
const waitForReachableMemory = async megabytes => {
  const command = promisify(execFile);
  let lastReport = 0;
  for (;;) {
    const { stdout } = await command("repo", ["capacity", "status", "--json"], { cwd: root, signal: stop.signal, timeout: 15_000 });
    const status = JSON.parse(stdout);
    const available = status.evaluation?.reachableMegabytes;
    assert.ok(Number.isFinite(available), "Capacity status must include reachable memory");
    if (available >= megabytes) return;
    if (Date.now() - lastReport >= 5 * 60_000) {
      console.log(`The Layout reservation needs ${megabytes} MB. The host can currently reach ${available} MB.`);
      lastReport = Date.now();
    }
    await delay(30_000, undefined, { signal: stop.signal });
  }
};
const followReservation = async reservation => {
  for (;;) {
    const entry = await receipt(reservation);
    assert.ok(entry.command.startsWith("repo capacity run --memory=") && entry.command.includes("repo tools exec --light --language=en bun -- "));
    const log = await readFile(join(root, ".cache/f/runs", reservation, "output.log"), "utf8");
    for (const match of log.matchAll(/^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log /gmu)) {
      const child = await receipt(match[1]);
      if (child.command.startsWith("repo tools exec --light --language=en bun -- ") && child.command.includes("stage-layout-catalog.ts publish-layout-release-component")) {
        return { id: child.id, result: waitForReceipt(child.id).then(record => record.exitCode) };
      }
    }
    assert.equal(entry.state, "running", "The reservation ended before admitting the Layout stage");
    await delay(5000, undefined, { signal: stop.signal });
  }
};
const start = (language, name, args, environment = process.env, reservedMegabytes) => {
  const ownEnvironment = { ...environment };
  for (const name of ["SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_LEASE_OWNER", "SEMIO_SCHEDULED_JOB",
    "SEMIO_SCRIPT_PROCESS_OWNER", "SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SCRIPT_CAPABILITIES",
    "SEMIO_HOST_CAPACITY_GRANT", "SEMIO_HOST_CAPACITY_PLAN", "SEMIO_BUILD_INVOCATION_PID", "SEMIO_BUILD_INVOCATION_PIDS"]) {
    delete ownEnvironment[name];
  }
  const command = ["tools", "exec", "--light", "--language=en", language, "--", "./" + relative(root, join(ticket, name)), ...args];
  const launch = reservedMegabytes === undefined ? command
    : ["capacity", "run", `--memory=${reservedMegabytes}`, "--cpu=1", "--", "repo", ...command];
  const child = spawn("repo", launch, { cwd: root, env: ownEnvironment, stdio: ["ignore", "pipe", "pipe"], signal: stop.signal });
  let admitted, reservation;
  const lines = [child.stdout, child.stderr].map(input => createInterface({ input }));
  const result = new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("close", code => {
      if (code === 0 && !admitted && !reservation) reject(Error("The successful repository tool omitted its run identity"));
      else resolve(code);
    });
  });
  const id = new Promise((resolve, reject) => {
    for (const stream of lines) stream.on("line", line => {
      console.log(line);
      const match = /^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log /u.exec(line);
      if (match && !admitted && !reservation) {
        if (reservedMegabytes === undefined) {
          admitted = match[1];
          resolve(admitted);
        } else {
          reservation = match[1];
          followReservation(reservation).then(actual => { admitted = actual.id; resolve(admitted); }, reject);
        }
      }
    });
    result.then(code => { if (!admitted && !reservation) reject(Error("No repository run identity. Exit " + code)); }, reject);
  });
  return { id, result };
};
const waitForStorage = async minimumFreeBytes => {
  if (!mount) return;
  const cache = join(mount, "u");
  const keep = readLaneV1(cache, keepId);
  const collect = readLaneV1(cache, collectId);
  for (const lane of [keep, collect]) {
    assert.deepEqual(lane?.crates, ["semio-hub-layout-component"]);
    assert.equal(lane.origin, keep.origin);
    assert.equal(lane.agent, keep.agent);
    assert.equal(lane.session, keep.session);
    assert.equal(lane.workspace, keep.workspace);
    assert.equal(lane.crateKey, keep.crateKey);
    assert.ok(Number.isSafeInteger(lane.holdUntilMs));
    const snapshot = JSON.parse(await readFile(join(cache, "l", lane.id, "semio-snapshot-root.json"), "utf8"));
    assert.equal(snapshot.root, guestCut);
  }
  const releaseAt = collect.holdUntilMs;
  let extended = extendGuardedLaneRestartHoldV1(cache, keepId, { ...keep, snapshotRoot: guestCut }, Date.now());
  assert.ok(extended > releaseAt, "The exact warmer lane needs custody through the duplicate's restart deadline");
  const ready = () => {
    assert.ok(extendGuardedLaneRestartHoldV1(cache, keepId, { ...keep, holdUntilMs: extended, snapshotRoot: guestCut }, Date.now()),
      "The exact warmer lane must stay held during the descriptor prerequisite");
  };
  console.log(JSON.stringify({ keepId, collectId, minimumFreeBytes, releaseAt: new Date(releaseAt).toISOString(), heldUntil: new Date(extended).toISOString() }));
  while (true) {
    const free = await statfs(mount);
    const current = readLaneV1(cache, collectId);
    if (current === undefined && free.bavail * free.bsize >= minimumFreeBytes) return ready();
    if (current) {
      assert.equal(current.createdMs, collect.createdMs);
      assert.equal(current.holdUntilMs, releaseAt);
    }
    if (current && Date.now() >= releaseAt) {
      assert.equal(selectedLaneV1(cache, collectId, false).status, "eligible");
      assert.equal(selectedLaneV1(cache, collectId, true).status, "removed");
      const after = await statfs(mount);
      console.log(JSON.stringify({ removedIdleDuplicate: collectId, freeBytes: after.bavail * after.bsize }));
      if (after.bavail * after.bsize >= minimumFreeBytes) return ready();
    }
    if (extended - Date.now() < 5 * 60_000) {
      extended = extendGuardedLaneRestartHoldV1(cache, keepId, { ...keep, holdUntilMs: extended, snapshotRoot: guestCut }, Date.now());
      assert.ok(extended > Date.now(), "Lost custody of the warmer Layout lane");
    }
    await delay(15_000, undefined, { signal: stop.signal });
  }
};
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  await withExistingCheckoutSnapshotV1(root, guestCut, stop.signal, async guest => {
    assert.equal(guest.digest, guestDigest);
    console.log(`Held Layout guest ${guestDigest}`);
    await withExistingCheckoutSnapshotV1(root, hostCut, stop.signal, async host => {
      assert.equal(host.digest, hostDigest);
      console.log(`Held Layout host ${hostDigest}`);
      let minimumFreeBytes;
      if (!fresh) {
        let prior;
        while ((prior = await receipt(previous)).state === "running") await delay(15_000, undefined, { signal: stop.signal });
        if (prior.state === "finished" && prior.exitCode === 0) return;
        assert.equal(prior.state, "failed");
        assert.ok(prior.command.includes("stage-layout-catalog.ts publish-layout-release-component"), "Expected the exact native guest");
        const log = await readFile(join(root, ".cache/f/runs", previous, "output.log"), "utf8");
        assert.ok(log.includes(guestDigest), "The failed build must have owned the same exact guest");
        if (memory !== undefined) {
          assert.ok(log.includes("semio_s_artifact_layout_layout_mutations") && /compiler admission or memory|HostWardenCancelled/u.test(log), "A memory-reserved retry requires evidence of the Layout compiler admission refusal");
        }
        if (mount) assert.ok(log.includes(join(mount, "u", "l", collectId)), "The duplicate must belong to the supplied failed build");
        let forecastLog = log;
        if (warmForecast) {
          const owner = await receipt(warmForecast);
          assert.ok(owner.state === "failed" && owner.command.includes("stage-layout-catalog.ts publish-layout-release-component"));
          forecastLog = await readFile(join(root, ".cache/f/runs", warmForecast, "output.log"), "utf8");
          assert.ok(forecastLog.includes(guestDigest), "The warm forecast must come from the same exact guest");
        }
        const forecast = /\bminimumFreeBytes:\s*(\d+),/gu;
        const minimum = Number([...forecastLog.matchAll(forecast)].at(-1)?.[1]);
        if (mount || warmForecast) assert.ok(Number.isSafeInteger(minimum) && minimum > 0, "The terminal storage refusal must report its exact forecast");
        minimumFreeBytes = mount || warmForecast ? minimum + 256 * 1048576 : coldFreeBytes;
        await waitForStorage(minimumFreeBytes);
      }
      let predecessor;
      if (verified !== undefined) {
        const proof = await receipt(verified);
        assert.equal(proof.exitCode, 0);
        assert.ok(proof.command.includes("stage-layout-catalog.ts verify-layout-release-emitter-predeces"));
        const output = await readFile(join(root, ".cache/f/runs", verified, "output.log"), "utf8");
        const row = JSON.parse(output.split("\n").find(line => line.startsWith('{"predecessor":')) ?? "null");
        assert.equal(row?.source, guestCut);
        assert.match(row.predecessor, /^[a-f0-9]{32}$/u);
        assert.match(row.reissued, /^[a-f0-9]{32}$/u);
        assert.notEqual(row.reissued, row.predecessor);
        assert.match(row.sha256, /^[a-f0-9]{64}$/u);
        predecessor = row.predecessor;
      }
      if (prepareRun !== undefined) {
        console.log("Waiting for the separate exact descriptor publication");
        let prepared;
        while ((prepared = await receipt(prepareRun)).state === "running") await delay(15_000, undefined, { signal: stop.signal });
        assert.ok(prepared.command.includes("stage-layout-catalog.ts prepare-layout-release-emitter"));
        if (prepared.exitCode === 0) {
          const output = await readFile(join(root, ".cache/f/runs", prepareRun, "output.log"), "utf8");
          const row = JSON.parse(output.split("\n").findLast(line => line.startsWith('{"predecessor":')) ?? "null");
          assert.equal(row?.source, guestCut);
          assert.match(row.predecessor, /^[a-f0-9]{32}$/u);
          assert.match(row.sha256, /^[a-f0-9]{64}$/u);
          predecessor = row.predecessor;
          console.log("The exact descriptor is ready for the Layout guest");
        } else {
          console.log("The separate descriptor exited before publication. The release builder will prepare its descriptor.");
        }
      }
      if (idleWaiter !== undefined) {
        console.log("The exact source pair is ready to take over from the idle reservation watcher");
        let earlier;
        while ((earlier = await receipt(idleWaiter)).state === "running") await delay(5000, undefined, { signal: stop.signal });
        assert.ok(earlier.command.includes("retry-layout-after-warden.mjs fresh"));
        const earlierOutput = await readFile(join(root, ".cache/f/runs", idleWaiter, "output.log"), "utf8");
        assert.ok(earlierOutput.includes("Held Layout guest " + guestDigest) && earlierOutput.includes("Held Layout host " + hostDigest));
        assert.ok(earlierOutput.includes("The Layout reservation needs ") && !/\{"nativeId"|Run \d{8}T/u.test(earlierOutput), "The previous watcher must have retired before launching a build");
      }
      if (previousReleaseGate !== undefined) {
        console.log("Awaiting the prior Pages gate before starting the reduced guest");
        let gate;
        while ((gate = await receipt(previousReleaseGate)).state === "running") await delay(5000, undefined, { signal: stop.signal });
        assert.ok(gate.command.includes("promote-verified-layout-replay.mjs"));
        if (gate.state === "finished" && gate.exitCode === 0) return;
        assert.equal(gate.state, "failed");
      }
      console.log(fresh ? "Preparing the corrected source for the native build" : "Retrying the sealed guest after the failed build released its writer");
      const env = {
        ...process.env,
        SEMIO_WORKSPACE_ROOT: root,
        SEMIO_LAYOUT_RELEASE_SNAPSHOT: guestCut,
        SEMIO_LAYOUT_RELEASE_EMITTER_PREDECESSOR: predecessor,
        SEMIO_OFFLOAD: placement,
        SEMIO_COMPILER_PARALLELISM: threads,
        CARGO_BUILD_JOBS: threads,
      };
      const laneFloor = fresh || verified !== undefined && mount === undefined && warmForecast === undefined ? [] : [`--minimum-lane-free=${minimumFreeBytes}`];
      if (waitReachable) await waitForReachableMemory(Number(memory));
      const native = attached === undefined ? start("bun", "stage-layout-catalog.ts", ["publish-layout-release-component", ...laneFloor], env, memory) : await followReservation(attached);
      const nativeId = await native.id;
      const proof = start("node", "finish-layout-replay.mjs", [nativeId, guestDigest]);
      const proofId = await proof.id;
      const install = start("node", "promote-verified-layout-replay.mjs", [proofId, guestCut]);
      const installerId = await install.id;
      console.log(JSON.stringify({ nativeId, proofId, installerId }));
      const codes = await Promise.all([native.result, proof.result, install.result]);
      assert.deepEqual(codes, [0, 0, 0], "Exact Layout release retry did not complete");
    });
  });
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}

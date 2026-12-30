import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, stat, statfs } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [observerId, ...rest] = process.argv.slice(2);
const runPattern = /\d{8}T\d{9}Z-\d+-[a-z0-9]+/u;
assert.ok(!rest.length && new RegExp("^" + runPattern.source + "$", "u").test(observerId ?? ""));
const root = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const stage = name => "./" + relative(root, join(ticket, name));
const mount = "/Users/ueli/.l/3f08/x/p-16c1dec9/m";
const guest = "a048734100d0761677be0cc10bd235056996743a5417eaf48e6c24d27cfb8ed1";
const guestPath = "/Users/ueli/.l/3f08/c/" + guest.slice(0, 12);
const host = "8db198a1df0c91fcafc2038929e9dabfea094065101eec334686f369d8b0f9c2";
const hostRun = "20261227T142502231Z-90654-bjniwp";
const previousRun = "20261227T150945535Z-80307-rgspuy";
const controller = new AbortController();
const abort = () => controller.abort();
const ledger = (id, file) => join(root, ".cache", "f", "runs", id, file);
const json = async file => JSON.parse(await readFile(file, "utf8"));

/** 🪪️ Starts a recorded repository tool job and announces the exact ledger it created. */
function launch(label, tool, args, env = process.env) {
  let start, refuse;
  const started = new Promise((ok, fail) => { start = ok; refuse = fail; });
  const child = spawn("repo", ["tools", "exec", "--light", "--language=en", tool, "--", ...args], {
    env, signal: controller.signal, stdio: ["ignore", "pipe", "pipe"],
  });
  let id;
  for (const stream of [child.stdout, child.stderr]) {
    stream.setEncoding("utf8");
    let prefix = "";
    stream.on("data", chunk => {
      if (id) return;
      prefix = (prefix + chunk).slice(0, 8192);
      const match = new RegExp("^Run (" + runPattern.source + "): output and log ", "mu").exec(prefix);
      if (!match) return;
      [, id] = match;
      console.log(JSON.stringify({ kind: "layout-retry-child", label, id }));
      start(id);
    });
  }
  const done = new Promise((ok, fail) => {
    child.once("error", fail);
    child.once("close", (code, signal) => code === 0 && id
      ? ok(id)
      : fail(Error(`${label} ${id ?? "without a run receipt"} ended with ${signal ?? code}`)));
  });
  done.catch(refuse);
  return { started, done };
}

process.once("SIGINT", abort);
process.once("SIGTERM", abort);
try {
  while (true) {
    const run = await json(ledger(observerId, "run.json"));
    assert.ok(run.id === observerId && run.command.includes("layout-storage-ready.mjs"));
    if (run.state === "finished") {
      assert.equal(run.exitCode, 0);
      break;
    }
    assert.equal(run.state, "running", "Compiler storage observer stopped before readiness");
    await delay(5000, undefined, { signal: controller.signal });
  }
  const observerLog = await readFile(ledger(observerId, "output.log"), "utf8");
  const readyRows = observerLog.split("\n").filter(line => line.startsWith('{"kind":"layout-storage-ready","receipt":')).map(line => JSON.parse(line));
  assert.equal(readyRows.length, 1, "The observer must publish exactly one readiness receipt");
  const { receipt: path } = readyRows[0];
  const name = relative(generated, path);
  assert.match(name, /^layout-storage-ready-\d+\.json$/u);
  const proof = await json(join(generated, name));
  assert.deepEqual([proof.version, proof.kind, proof.mount, proof.guestCut, proof.hostCut, proof.hostRun, proof.previousRun],
    [1, "layout-storage-ready", mount, guest, host, hostRun, previousRun]);
  assert.ok(proof.minimumFreeBytes === 6978492403 && proof.marginMiB === 256 &&
    proof.requiredBytes === proof.minimumFreeBytes + proof.marginMiB * 1048576 &&
    proof.continuousMilliseconds >= 120_000 && proof.freeBytes >= proof.requiredBytes &&
    proof.exactLayoutActive === false && Date.now() - Date.parse(proof.observedAt) <= 45_000,
  "The storage receipt is no longer sufficient or fresh");
  const [identity, available, hostRecord, previous] = await Promise.all([
    stat(mount, { bigint: true }), statfs(mount, { bigint: true }),
    json(ledger(hostRun, "run.json")), json(ledger(previousRun, "run.json")),
  ]);
  assert.equal(identity.dev + "/" + identity.ino, proof.device);
  assert.ok(available.bavail * available.bsize >= BigInt(proof.requiredBytes), "Storage headroom changed before replay");
  assert.ok(hostRecord.id === hostRun && hostRecord.state === "running");
  assert.ok(previous.id === previousRun && previous.state === "failed");

  const started = [];
  try {
    const native = launch("native", "bun", [stage("stage-layout-catalog.ts"), "publish-layout-release-component"],
      { ...process.env, SEMIO_LAYOUT_RELEASE_SNAPSHOT: guestPath, SEMIO_OFFLOAD: "pin:g1-server" });
    started.push(native.done);
    const build = await native.started;
    const verify = launch("verify", "node", [stage("finish-layout-replay.mjs"), build, guest, hostRun]);
    started.push(verify.done);
    const verification = await verify.started;
    const promote = launch("promote", "node", [stage("promote-verified-layout-replay.mjs"), verification, guestPath]);
    started.push(promote.done);
    await promote.started;
  } finally {
    const results = await Promise.allSettled(started);
    for (const result of results) if (result.status === "rejected") throw result.reason;
  }
} finally {
  process.off("SIGINT", abort);
  process.off("SIGTERM", abort);
}

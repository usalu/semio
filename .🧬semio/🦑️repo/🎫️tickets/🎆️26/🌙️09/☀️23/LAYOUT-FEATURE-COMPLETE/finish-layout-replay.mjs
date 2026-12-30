/** 🏁️ Stages and verifies the sealed Layout guest and host in release order. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { readFile, rename, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [replayId, expectedCut, hostRunId, resumeFlag, ...rest] = process.argv.slice(2);
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const resumeProof = resumeFlag?.match(/^--resume-proof=(.+)$/u)?.[1];
const resumeHost = resumeFlag === "--resume-host";
assert.ok(runId.test(replayId ?? "") && !rest.length &&
  (expectedCut === undefined || /^[a-f0-9]{64}$/u.test(expectedCut)) &&
  (hostRunId === undefined || expectedCut && runId.test(hostRunId)) &&
  (resumeFlag === undefined || hostRunId && (resumeHost || runId.test(resumeProof ?? ""))));
const ticket = dirname(fileURLToPath(import.meta.url));
const ledger = join(process.cwd(), ".cache/f/runs", replayId);
const hostDigest = "8db198a1df0c91fcafc2038929e9dabfea094065101eec334686f369d8b0f9c2";
const retainedSiteScript = "/Users/ueli/.l/3f08/c/8db198a1df0c/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts";
const guest = ".cache/b/p/m/browser/release/modules/📏️layout";
const previous = "b9b0ad4de5b1f81f65867cd97c12e83900104d68e76d464e602b1fbb74ec584e";
const stage = join(ticket, "stage-layout-catalog.ts");
const controller = new AbortController();
const abort = () => controller.abort();
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const json = async path => JSON.parse(await readFile(path, "utf8"));
const exec = (args, env = process.env) => new Promise((ok, fail) => {
  const child = spawn("repo", args, { stdio: "inherit", env, signal: controller.signal });
  child.once("error", fail);
  child.once("close", (code, signal) =>
    code === 0 ? ok() : fail(Error(`${args.at(-1)} ended with ${signal ?? code}`)));
});
const wrapper = (language, ...args) => ["tools", "exec", "--light", "--language=en", language, "--", ...args];
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  while (true) {
    const run = await json(join(ledger, "run.json"));
    assert.equal(run.id, replayId);
    const operation = expectedCut ? "stage-layout-catalog.ts publish-layout-release-component" : "replay-layout-command-ownership.mjs";
    assert.ok(run.command.includes(operation), "Expected the corrected native replay");
    if (run.state === "finished" || run.state === "failed") {
      assert.ok(run.state === "finished" && run.exitCode === 0, "Corrected native replay did not publish");
      break;
    }
    assert.equal(run.state, "running");
    await delay(15_000, undefined, { signal: controller.signal });
  }
  const log = await readFile(join(ledger, "output.log"), "utf8");
  const source = expectedCut
    ? /^\[snapshot\] source root (\/Users\/ueli\/\.l\/3f08\/c\/[a-f0-9]{12}) digest ([a-f0-9]{64})$/mu.exec(log)
    : /^Pinned Layout guest source ([a-f0-9]{64}) (\/Users\/ueli\/\.l\/3f08\/c\/[a-f0-9]{12})$/mu.exec(log);
  assert.ok(source, "Replay reported its exact sealed cut");
  const [cut, cutDigest] = expectedCut ? source.slice(1) : source.slice(1).reverse();
  assert.ok(cutDigest.slice(0, 12) === cut.split("/").at(-1) && (expectedCut === undefined || cutDigest === expectedCut), "Replay used the approved sealed cut");
  const receipt = await readFile(join(guest, "🧾️receipt.json"));
  assert.notEqual(sha(receipt), previous);
  const pin = await json(join(cut, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"));
  const descriptor = await json(join(guest, "🔣️.json"));
  const sourceReceipt = await json(join(guest, "🧾️sources.json"));
  const { pluginId, profile, sourceTreeDigest } = JSON.parse(receipt);
  assert.deepEqual([pluginId, profile, descriptor.executionProtocol.appChannelVersion], ["layout", "release", pin.channelVersion]);
  const witness = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧱️create-layout-app/🦀️.rs";
  assert.equal(sourceTreeDigest, sourceReceipt.sourceTreeDigest);
  assert.equal(new Map(sourceReceipt.rows).get(witness), sha(await readFile(join(cut, witness))), "Fresh guest embeds the corrected command owner");
  const env = { ...process.env, SEMIO_OFFLOAD: "never", CARGO_BUILD_JOBS: "1", SEMIO_COMPILER_PARALLELISM: "1" };
  console.log(`Released Layout guest ${sha(receipt)} on channel ${pin.channelVersion}`);
  if (!resumeProof && !resumeHost) await exec(wrapper("bun", stage, "stage-layout-release-session"), env);
  const output = ".cache/b/p/m/vite/release/782893b4e15ce45f/out";
  if (hostRunId) {
    const hostLedger = join(process.cwd(), ".cache/f/runs", hostRunId);
    const marker = join(ticket, "🗑️generated", `layout-session-${cutDigest.slice(0, 12)}.json`);
    const readHostRun = async () => {
      const run = await json(join(hostLedger, "run.json"));
      assert.ok(run.id === hostRunId && run.command.includes("stage-layout-catalog.ts build-layout-react-release"), "Expected the approved retained Layout host");
      return run;
    };
    const markerReceipt = { nativeRun: replayId, sourceCut: hostDigest, guestCut: cutDigest, guestReceipt: sha(receipt) };
    if (resumeProof || resumeHost) assert.deepEqual(await json(marker), markerReceipt, "The session marker must still pin this release");
    else {
      assert.equal((await readHostRun()).state, "running", "The held host must be awaiting the fresh session");
      const pending = marker + ".pending";
      await writeFile(pending, JSON.stringify(markerReceipt) + "\n", { flag: "wx" });
      await rename(pending, marker);
    }
    while (true) {
      const run = await readHostRun();
      if (run.state === "finished" || run.state === "failed") {
        assert.ok(run.state === "finished" && run.exitCode === 0, "Held Layout host did not publish");
        break;
      }
      assert.equal(run.state, "running");
      await delay(5000, undefined, { signal: controller.signal });
    }
    const hostLog = await readFile(join(hostLedger, "output.log"), "utf8");
    assert.ok(hostLog.split("\n").includes(`Retained distribution ${hostDigest}: ${join(process.cwd(), output)}`), "Expected publication from the exact Layout host");
  } else {
    await exec(wrapper("bun", stage, "build-layout-react-release", `--source-cut=${hostDigest}`), env);
  }
  const candidate = relative(process.cwd(), join(ticket, "🗑️generated", "c-closure"));
  const siteScript = resumeHost ? "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts" : retainedSiteScript;
  const packCandidate = destination => exec(wrapper("bun", siteScript, "candidate",
    "--build", output, "--contribution", "✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json",
    "--variants", "layout", "--destination", destination), env);
  if (!resumeProof) await packCandidate(candidate);
  const siteReceipt = sha(await readFile(join(candidate, ".semio-site.json")));
  if (resumeProof) {
    const earlier = join(process.cwd(), ".cache/f/runs", resumeProof);
    const run = await json(join(earlier, "run.json"));
    assert.equal(run.id, resumeProof);
    assert.ok(["finished", "failed"].includes(run.state) && run.command.includes("finish-layout-replay.mjs") &&
      run.command.includes(replayId), "The prior verifier must have used this native build");
    const log = (await readFile(join(earlier, "output.log"), "utf8")).split("\n");
    const reports = log.filter(line => line.startsWith('{"candidate":')).map(line => JSON.parse(line));
    assert.equal(reports.length, 1, "The prior verifier must have published one private candidate");
    assert.equal(reports[0].candidate, join(process.cwd(), candidate));
    assert.equal(reports[0].receiptSha256, siteReceipt, "The candidate bytes must still be pinned to the earlier proof");
    assert.ok(log.includes('[script] {"owner":"framework-os-dev-site","command":"candidate","stage":"complete"}'));
    const comparison = join(dirname(candidate), "c-" + randomBytes(3).toString("hex"));
    await packCandidate(comparison);
    try {
      const rebuilt = sha(await readFile(join(comparison, ".semio-site.json")));
      assert.equal(rebuilt, siteReceipt, "The retained candidate must match a fresh pack of the exact held host");
    } finally {
      await rm(comparison, { recursive: true });
    }
  }
  const checks = await Promise.allSettled([
    exec(wrapper("node", join(ticket, "pages-guest-smoke.mjs"), candidate, guest, cut), env),
    exec(wrapper("bun", join(ticket, "pages-http-smoke.mjs"), candidate), env),
  ]);
  for (const result of checks) if (result.status === "rejected") throw result.reason;
  await exec(["capacity", "run", "--memory=1536", "--cpu=1", "--",
    "repo", ...wrapper("bun", join(ticket, "pages-browser-proof.mjs"), candidate, resumeProof ? `resume-${resumeProof.slice(-12)}` : "release-closure")], env);
  assert.equal(sha(await readFile(join(candidate, ".semio-site.json"))), siteReceipt, "The receipt stayed pinned throughout verification");
  console.log(JSON.stringify({ acceptedCandidate: candidate, siteReceipt, guestCut: cut, hostDigest }));
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}

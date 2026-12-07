/** 🔑 Reuses an existing exact Layout publication and owns its browser acceptance listener. */
import assert from "node:assert/strict";
import { runPublishedBrowserOrRepair } from "./layout-browser-launch-path.mjs";
import { spawn } from "node:child_process";
import { closeSync, mkdirSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { delimiter, dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { assertLayoutClipboardIdentitySources, assertLayoutSelectionSources, fileSha256, verifyLayoutPublication } from "./layout-publication-proof.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const [source, scope, output, mode] = process.argv.slice(2);
assert.ok(source && (scope === "ownership" || scope === "current") &&
  /^[a-z0-9-]{1,28}$/.test(output ?? "") && (mode == null || mode === "--verify-only"),
  "Expected sealed source root, ownership or current, and a fresh output name");
const moduleRoot = join(root, ".cache/b/p/m/browser/prototype/modules");
const workerPath = join(moduleRoot, "🧵️shard", "🟨️shard-worker.js");
const proof = verifyLayoutPublication(join(moduleRoot, "📏️layout"), source, scope);
const worker = fileSha256(workerPath);
console.log(JSON.stringify({ ...proof, worker }));
if (mode === "--verify-only") process.exit(0);

const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
assert.ok(repo === "repo" || isAbsolute(repo), "Set SEMIO_LAYOUT_REPO to the installed repo executable");
const plan = process.env.SEMIO_JOURNEY_DRIVERS ?? (scope === "ownership" ? "editor,viewer-page" :
  "editor,editor-windows,editor-selection,viewer-page,viewer-camera,viewer-fidelity,editor-transfer,editor-linked,editor-linked-placement,viewer-drawing,clipboard,clipboard-window");
if (plan.split(",").includes("editor-selection")) assertLayoutSelectionSources(source);
if (plan.split(",").includes("clipboard-identity")) {
  assert.equal(scope, "current", "Clipboard identity requires current source proof");
  assertLayoutClipboardIdentitySources(source);
}
const serverLog = output + "-serve.log";
const proofPath = join(generated, output + "-module.json");
mkdirSync(generated, { recursive: true });
writeFileSync(proofPath, JSON.stringify(proof.files, null, 2) + "\n", { flag: "wx" });
const env = {
  ...process.env,
  PATH: isAbsolute(repo) ? dirname(repo) + delimiter + (process.env.PATH ?? "") : process.env.PATH,
  SEMIO_LAYOUT_REPO: repo,
  SEMIO_LANGUAGE: "en",
  SEMIO_JOURNEY_REQUIRE_HMR_OFF: "1",
  SEMIO_JOURNEY_SERVER_LOG: serverLog,
  SEMIO_JOURNEY_EXPECTED_WORKER_SHA256: worker,
  SEMIO_JOURNEY_EXPECTED_MODULE_PROOF: proofPath,
  SEMIO_JOURNEY_DRIVERS: plan,
  SEMIO_PROBE_OUT: output,
};

function start(args, log, childEnv) {
  const descriptor = openSync(join(generated, log), "wx");
  let child;
  try {
    child = spawn(repo, args, { cwd: root, env: childEnv, stdio: ["ignore", descriptor, descriptor] });
  } finally {
    closeSync(descriptor);
  }
  const done = new Promise(resolve => {
    child.once("error", error => resolve({ code: 1, error }));
    child.once("exit", (code, signal) => resolve({ code, signal }));
  });
  return { child, done };
}

const launchLane = ["layout", "react", "prototype"];
const serverEnv = { ...env, SEMIO_DEV_STALE_COMPONENT_POLICY: "serve", SEMIO_VITE_HMR: "0" };
const stop = child => { if (child.exitCode === null && child.signalCode === null) child.kill(); };
let cancellation;
const cancelled = new Promise(resolve => { cancellation = resolve; });
const cancelInterrupt = () => cancellation({ phase: "signal", code: 130 });
const cancelTerminate = () => cancellation({ phase: "signal", code: 143 });
process.once("SIGINT", cancelInterrupt);
process.once("SIGTERM", cancelTerminate);

async function runBrowser(args, serveLog, chromiumLog) {
  const server = start(args, serveLog, serverEnv);
  let journeys;
  try {
    journeys = start(["tools", "exec", "--light", "python", "--", join(ticket, "react-worker-wait.py")],
      chromiumLog, { ...env, SEMIO_JOURNEY_SERVER_LOG: serveLog });
    console.log(JSON.stringify({ serverPid: server.child.pid, browserGatePid: journeys.child.pid, serverLog: serveLog, journeys: plan }));
    const outcome = await Promise.race([
      server.done.then(result => ({ phase: "server", ...result })),
      journeys.done.then(result => ({ phase: "journeys", ...result })),
      cancelled,
    ]);
    if (outcome.phase === "signal") return { outcome, started: false };
    if (outcome.phase === "server") stop(journeys.child);
    await journeys.done;
    return { outcome, started: readFileSync(join(generated, chromiumLog), "utf8").includes("Publication verified, starting ") };
  } finally {
    if (journeys) stop(journeys.child);
    stop(server.child);
    await server.done;
  }
}

try {
  const outcome = await runPublishedBrowserOrRepair(
    () => runBrowser(["./📜️script.ts", "dev", "playground", ...launchLane, "--serve-existing"], serverLog, output + "-chromium.log"),
    failure => {
      if (process.env.SEMIO_LAYOUT_PUBLISHED_ONLY === "1") return { outcome: failure, started: false };
      console.error("Published browser startup failed; running the managed component preparation path", failure);
      return runBrowser(["./📜️script.ts", "dev", "playground", ...launchLane], output + "-repair-serve.log", output + "-repair-chromium.log");
    },
  );
  if (outcome.phase === "journeys" && outcome.code === 0) {
    console.log("The selected browser journeys passed");
  } else {
    process.exitCode = outcome.code || 1;
    console.error(outcome);
  }
} finally {
  process.off("SIGINT", cancelInterrupt);
  process.off("SIGTERM", cancelTerminate);
}

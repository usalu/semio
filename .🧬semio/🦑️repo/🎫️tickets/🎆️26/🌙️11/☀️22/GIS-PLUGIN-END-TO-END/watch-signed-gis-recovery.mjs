import { execFile, spawn } from "node:child_process";
import { dirname, isAbsolute, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";

const script = fileURLToPath(import.meta.url);
const execute = promisify(execFile);

export async function waitForSignedGisRecovery({
  signal, deadline, checkPackage, checkRuntime, pause = sleep, now = Date.now, intervalMilliseconds = 30_000,
}) {
  const running = () => !signal.aborted && now() < deadline;
  const options = () => ({ signal, timeout: Math.max(1, Math.min(8000, deadline - now())) });
  try {
    while (running()) {
      if (await checkPackage(options()) && running() && await checkRuntime(options()) && running()) return "ready";
      if (running()) await pause(Math.min(intervalMilliseconds, deadline - now()), undefined, { signal });
    }
  } catch (error) {
    if (!signal.aborted) throw error;
  }
  return signal.aborted ? "cancelled" : "timeout";
}

const packageProbe = 'const fs=require("node:fs");const value=JSON.parse(fs.readFileSync("node_modules/typescript/package.json","utf8"));if(value.name!=="typescript"||typeof value.version!=="string"||!value.version)process.exitCode=1;';

async function commandAnswers(binary, args, options, valid = () => true) {
  try {
    const { stdout } = await execute(binary, args, { ...options, killSignal: "SIGKILL", maxBuffer: 128 * 1024 });
    return valid(stdout);
  } catch {
    return false;
  }
}

function signedSupervisor(workspace, digest, signal) {
  const supervisor = join(dirname(script), "supervisor.mjs");
  const child = spawn("repo", [
    "capacity", "run", "--memory=1536", "--jobs=1", "--",
    "repo", "tools", "exec", "--light", "bun", "--", supervisor, "--retained-hub=" + digest,
  ], { cwd: workspace, stdio: "inherit", signal, env: { ...process.env, SEMIO_OFFLOAD: "never", CARGO_BUILD_JOBS: "1" } });
  return new Promise((accept, reject) => {
    child.once("error", error => { if (!signal.aborted) reject(error); });
    child.once("close", code => accept(code ?? 1));
  });
}

async function main() {
  const [root, digest, ...extra] = process.argv.slice(2);
  if (!root || !isAbsolute(root) || !/^[a-f0-9]{64}$/.test(digest ?? "") || extra.length) throw Error("Exact retained checkout root and digest required");
  const workspace = process.cwd();
  const owner = pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href;
  const { withExistingCheckoutSnapshotV1 } = await import(owner);
  const control = new AbortController();
  const onInterrupt = () => control.abort(130);
  const onTerminate = () => control.abort(143);
  const emit = (event, details = {}) => console.log(JSON.stringify({ event, digest, ...details }));
  process.once("SIGINT", onInterrupt);
  process.once("SIGTERM", onTerminate);
  try {
    const deadline = Date.now() + 90 * 60_000;
    await withExistingCheckoutSnapshotV1(workspace, root, control.signal, async snapshot => {
      if (snapshot.digest !== digest) throw Error("Retained checkout digest changed");
      emit("signed-gis-recovery-source-held", { root: snapshot.root });
      const outcome = await waitForSignedGisRecovery({
        signal: control.signal, deadline,
        checkPackage: options => commandAnswers(process.execPath, ["-e", packageProbe], options),
        checkRuntime: options => commandAnswers(
          "repo", ["tools", "exec", "--light", "bun", "--", "--version"], options,
          stdout => stdout.split("\n").some(line => /^\d+\.\d+\.\d+(?:[-+]\S+)?$/.test(line.trim())),
        ),
      });
      if (outcome !== "ready") {
        emit("signed-gis-recovery-" + outcome);
        process.exitCode = control.signal.aborted ? control.signal.reason : 124;
        return;
      }
      emit("signed-gis-recovery-launching");
      const code = await signedSupervisor(workspace, digest, control.signal);
      emit("signed-gis-recovery-settled", { code });
      process.exitCode = control.signal.aborted ? control.signal.reason : code;
    });
  } catch (error) {
    if (!control.signal.aborted) throw error;
    process.exitCode = control.signal.reason;
  } finally {
    process.off("SIGINT", onInterrupt);
    process.off("SIGTERM", onTerminate);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === script) await main();

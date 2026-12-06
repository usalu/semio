/** 🚀️ Runs fresh canonical React and WGPU mounted acceptance inside the caller's admission. */
import { spawn, type ChildProcess } from "node:child_process";
import { randomUUID } from "node:crypto";
import { closeSync, mkdirSync, openSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { currentAgentSessionV1, agentSessionEnvironmentV1, systemAncestryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import { processIdentityOfV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { loadFrameworkOsPlaygroundCatalog } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎮️playground/📚️catalog/🟦️.ts";
import { listenerPids } from "./🔍️wgpu-listener.mjs";
import { launchEnvironment, ownedListener, mountedOptions, mountedDeadlinesV1, mountedWgpuCutArguments, holdMountedServer, scanMountedReadyLog } from "./🔍️mounted-launch-policy.mjs";
import { parsePreparedWgpuRecord } from "./🔍️canonical-wgpu-identity.mjs";
import { monitorMountedServer, stopMountedChild, waitMountedCheck } from "./🔍️mounted-cleanup.ts";

const workspace = resolve(process.cwd());
const {seconds,wgpuOnly,keepServing,wgpuSourceCut,wgpuBuildSeconds} = mountedOptions(process.argv.slice(2));
const preparedWgpu = wgpuSourceCut !== undefined;
const session = currentAgentSessionV1();
const base = { ...launchEnvironment(process.env), ...agentSessionEnvironmentV1(session), SEMIO_WORKSPACE_ROOT: workspace, SEMIO_BUILD_MODE: "prototype", S_LOCAL_ONLY: "1" };
const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const id = "mounted-" + randomUUID();
const run = join(generated, id);
mkdirSync(run);
const port = loadFrameworkOsPlaygroundCatalog(join(workspace,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated")).find(row => row.variant === "generation3d")?.ports.wgpu;
if (!Number.isSafeInteger(port) || !port || port < 1 || port > 65535) throw Error("Declared WGPU port unavailable");
let active: ChildProcess | undefined, server: ChildProcess | undefined, interrupted = false;
let cancel: () => void = () => {};
const cancelled = new Promise<void>(resolve => { cancel = resolve; });
const stop = () => { interrupted = true; cancel(); if (active) void stopMountedChild(active).catch(() => {}); if (server) void stopMountedChild(server).catch(() => {}); };
process.on("SIGINT", stop);
process.on("SIGTERM", stop);

function launch(args: string[], env: NodeJS.ProcessEnv, log?: string) {
  const fd = log ? openSync(log, "wx") : undefined;
  try { return spawn("repo", args, { cwd: workspace, env, stdio: fd === undefined ? "inherit" : ["ignore", fd, fd], windowsHide: true }); }
  finally { if (fd !== undefined) closeSync(fd); }
}
async function check(args: string[], env: NodeJS.ProcessEnv, deadline: number, owned: ReturnType<typeof monitorMountedServer>) {
  if (interrupted || Date.now() >= deadline) throw Error("Acceptance deadline expired or cancelled");
  if (owned.failure()) throw Error(owned.failure());
  active = launch(args, env);
  const child = active;
  try { await waitMountedCheck(child, owned, deadline, cancelled); }
  finally { active = undefined; }
}
const bun = (file: string) => ["tools", "exec", "--light", "bun", "--", join(import.meta.dir, file)];
async function phase(renderer: "react" | "wgpu") {
  const phaseId = id + "-" + renderer;
  const after = Date.now(), buildSeconds = renderer === "wgpu" ? wgpuBuildSeconds : undefined, readinessDeadline = mountedDeadlinesV1(after, seconds, buildSeconds).readiness, log = join(run, renderer + ".log");
  let deadline = mountedDeadlinesV1(after, seconds, buildSeconds).checks;
  const common = { ...base, SEMIO_PROBE_RUN_ID: phaseId, SEMIO_PROBE_SERVE_AFTER: String(after), SEMIO_PROBE_SERVE_LOG: log, SEMIO_PROBE_DEADLINE: String(seconds) };
  server = launch(["./📜️script.ts", "dev", "playground", "generation3d", renderer, "prototype", ...renderer === "wgpu" ? mountedWgpuCutArguments(wgpuSourceCut) : []], base, log);
  const child = server;
  const owned = monitorMountedServer(child);
  try {
    if (renderer === "react") {
      const env = { ...common, SEMIO_PROBE_OWNER: session.id, SEMIO_PROBE_SOURCE_CUT: "live" };
      await check(bun("🔍️canonical-react-watch.ts"), env, deadline, owned);
      await check(bun("🔍️canonical-react-journey-watch.ts"), env, deadline, owned);
    } else {
      const root = child.pid ? processIdentityOfV1(child.pid) : undefined;
      if (!root) throw Error("Cannot pin the fresh WGPU launch process");
      const select = () => {
        if (owned.failure() || child.exitCode !== null || child.signalCode !== null) throw Error("Fresh WGPU launch exited");
        const pids = listenerPids(port);
        if (pids.length !== 1) throw Error("WGPU port has ambiguous ownership");
        const listener = processIdentityOfV1(pids[0]);
        return ownedListener(pids, systemAncestryV1(process.platform, pids[0], 64), root, processIdentityOfV1(root.pid), listener, after);
      };
      let pid: number | undefined, last: unknown;
      let cut: string;
      const logFile = openSync(log, "r");
      try {
        const ready = scanMountedReadyLog(logFile);
        while (!pid && !interrupted && Date.now() < readinessDeadline) {
          if (owned.failure() || child.exitCode !== null || child.signalCode !== null) throw Error("Fresh WGPU launch exited: " + String(owned.failure() ?? child.exitCode));
          if (ready()) try { pid = select(); } catch (error) { last = error; }
          if (!pid) await Bun.sleep(Math.min(1000, Math.max(1, readinessDeadline - Date.now())));
        }
        if (!pid) throw Error("Owned WGPU listener unavailable: " + String(last));
        const readyAt = Date.now();
        if (buildSeconds !== undefined && readyAt > readinessDeadline) throw Error("Owned WGPU listener readiness deadline expired");
        deadline = mountedDeadlinesV1(after, seconds, buildSeconds, readyAt).checks;
        cut = preparedWgpu ? parsePreparedWgpuRecord(readFileSync(logFile, "utf8"), typeof wgpuSourceCut === "string" ? wgpuSourceCut : undefined).sourceDigest : "live";
      } finally { closeSync(logFile); }
      const env = { ...common, SEMIO_PROBE_PID: String(pid), SEMIO_PROBE_PORT: String(port), SEMIO_PROBE_LAUNCH_PID: String(root.pid), SEMIO_PROBE_LAUNCH_START: String(root.startMs), SEMIO_PROBE_SOURCE_CUT: cut };
      if (!preparedWgpu) await check([...bun("native-launch.ts"), ".", "repo", ...bun("wgpu-current-witness.ts")], env, deadline, owned);
      if (select() !== pid) throw Error("WGPU listener changed after source witness");
      await check(bun("🔍️canonical-wgpu-watch.ts"), env, deadline, owned);
      if (select() !== pid) throw Error("WGPU listener changed during acceptance");
    }
    console.log(renderer + " mounted acceptance passed");
    if (renderer === "wgpu" && keepServing) {
      console.log(`WGPU remains available at http://127.0.0.1:${port}/?plugin=generation3d; stop this launcher to clean up`);
      await holdMountedServer(cancelled, owned);
    }
  } finally {
    await stopMountedChild(child);
    server = undefined;
  }
}
try {
  console.log("Mounted acceptance run " + id + " logs: " + run);
  if (!wgpuOnly) await phase("react");
  await phase("wgpu");
} finally {
  stop();
  const cleanup = await Promise.allSettled([active, server].filter((child): child is ChildProcess => !!child).map(stopMountedChild));
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
  const failed = cleanup.find(result => result.status === "rejected");
  if (failed?.status === "rejected") throw failed.reason;
}

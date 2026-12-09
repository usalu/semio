import {Worker, isMainThread, parentPort, workerData} from "node:worker_threads";
import {execFileSync} from "node:child_process";
import {writeSync} from "node:fs";
import {setTimeout as wait} from "node:timers/promises";

export type LivenessOptions = {url: string; intervalMs?: number; probeTimeoutMs?: number; strikes?: number; staleMs?: number};
export type Liveness = {stop: () => void};
export const hungExitCode = 70;

/** 🫀️ Process tree helpers. See https://nodejs.org/api/child_process.html */
export function descendants(root: number): number[] {
  if (process.platform === "win32") return [];
  const rows = execFileSync("ps", ["-A", "-o", "pid=,ppid="], {encoding: "utf8"}).split("\n").map(line => line.trim().split(/\s+/).map(Number));
  const children = new Map<number, number[]>();
  for (const [pid, parent] of rows) if (Number.isInteger(pid) && Number.isInteger(parent)) children.set(parent, [...children.get(parent) ?? [], pid]);
  const found: number[] = [];
  for (const queue = [root]; queue.length;) for (const child of children.get(queue.shift()!) ?? []) { found.push(child); queue.push(child); }
  return found;
}

export function terminateDescendants(root = process.pid): void {
  if (process.platform === "win32") return void execFileSync("taskkill", ["/pid", String(root), "/T", "/F"], {stdio: "ignore"});
  for (const pid of descendants(root).reverse()) try { process.kill(pid, "SIGKILL"); } catch {}
}

/** 🫀️ Starts a watchdog thread that probes the server over HTTP with Vite's cheap ping request (https://vite.dev/guide/api-hmr) and the main loop through a shared heartbeat; after `strikes` failed rounds it kills the process tree so the supervisor restarts the preview. A round that arrives late (the host suspended the whole process) counts for nothing. */
export function startLiveness(options: LivenessOptions): Liveness {
  const beat = new Float64Array(new SharedArrayBuffer(8));
  beat[0] = Date.now();
  const timer = setInterval(() => { beat[0] = Date.now(); }, 1000);
  const worker = new Worker(new URL(import.meta.url), {workerData: {...options, beat, pid: process.pid}});
  worker.unref();
  return {stop: () => { clearInterval(timer); void worker.terminate(); }};
}

async function watch(options: Required<LivenessOptions> & {beat: Float64Array; pid: number}) {
  let strikes = 0;
  for (;;) {
    const waited = Date.now();
    await wait(options.intervalMs);
    if (Date.now() - waited > 2 * options.intervalMs) { strikes = 0; continue; }
    const stale = Date.now() - options.beat[0] > options.staleMs;
    const probed = Date.now();
    const answered = await fetch(options.url, {headers: {accept: "text/x-vite-ping"}, signal: AbortSignal.timeout(options.probeTimeoutMs)}).then(r => (r.body?.cancel(), r.status < 500), () => false);
    if (Date.now() - probed > 2 * options.probeTimeoutMs + 1000) { strikes = 0; continue; }
    strikes = stale || !answered ? strikes + 1 : 0;
    if (strikes < options.strikes) continue;
    writeSync(2, `[liveness] ${options.url} failed ${strikes} rounds (main loop ${stale ? "stalled" : "alive"}); terminating pid ${options.pid} and its children\n`);
    try { terminateDescendants(options.pid); } catch {}
    process.kill(options.pid, "SIGKILL");
    return;
  }
}

if (!isMainThread && workerData?.url && parentPort) {
  await watch({intervalMs: 15000, probeTimeoutMs: 20000, strikes: 3, staleMs: 60000, ...workerData});
}

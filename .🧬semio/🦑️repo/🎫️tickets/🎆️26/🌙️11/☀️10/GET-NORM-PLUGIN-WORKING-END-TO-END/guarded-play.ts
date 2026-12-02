import { spawn, type ChildProcess } from "node:child_process";
import { closeSync, mkdirSync, openSync } from "node:fs";
import { readdir, readFile, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { terminateOwnedChildTree } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import { readLiveHostCapacityReservationV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import { BUILD_HOST_CAPACITY_POLICY_V1 as policy } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const ticket = import.meta.dirname;
export const root = resolve(ticket, "../../../../../../..");
export const play = join(root, "🏢️semio-tech/🎡️play");
const output = join(ticket, "🗑️generated");
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const budget = policy.envelopes.find(row => row.name === "end-to-end");
if (!budget) throw Error("The repository has no end-to-end capacity envelope");
type PlayCapacity = Readonly<{megabytes:number;cpu:number}>;
const endToEndCapacity: PlayCapacity = budget;
export const replayCapacity: PlayCapacity = Object.freeze({ megabytes: 3072, cpu: 1 });

/** 🚦️ Starts every scope only while its predecessor and shared resource grant still hold. */
export async function runSweep(scopes: readonly string[], signal: AbortSignal, run: (scope: string) => Promise<void>): Promise<void> {
  for (const scope of scopes) {
    signal.throwIfAborted();
    await run(scope);
  }
  signal.throwIfAborted();
}

/** 🌳️ Starts an owned command and binds cancellation to its process tree. */
export function startSweepCommand(command: readonly [string, ...string[]], signal: AbortSignal, options: Parameters<typeof spawn>[2], stopWithInput = false) {
  signal.throwIfAborted();
  const child = spawn(command[0], command.slice(1), options) as ChildProcess;
  let deadline: ReturnType<typeof setTimeout> | undefined;
  const stop = () => {
    if (!stopWithInput || !child.stdin) return terminateOwnedChildTree(child);
    if (deadline || child.exitCode !== null || child.signalCode !== null) return;
    deadline = setTimeout(() => terminateOwnedChildTree(child), 20_000);
    child.stdin.once("error", () => terminateOwnedChildTree(child));
    child.stdin.end();
  };
  signal.addEventListener("abort", stop, { once: true });
  const exit = new Promise<number>((accept, reject) => {
    child.once("error", reject);
    child.once("exit", (code, reason) => accept(code ?? (reason === "SIGINT" ? 130 : reason === "SIGKILL" ? 137 : 143)));
  }).finally(() => {
    clearTimeout(deadline);
    signal.removeEventListener("abort", stop);
  });
  return { child, exit, stop };
}

function requireReservation(env: NodeJS.ProcessEnv, { megabytes, cpu }: PlayCapacity) {
  const reservation = readLiveHostCapacityReservationV1(env, policy);
  if (reservation?.retainReservation !== true || reservation.reservedMegabytes < megabytes || reservation.cpu < cpu) {
    throw Error(`The Norm workflow requires a retained grant of ${megabytes} MB and ${cpu} CPU slots`);
  }
}

function logged(args: readonly string[], name: string, cwd: string, env: NodeJS.ProcessEnv, signal: AbortSignal, capacity: PlayCapacity, stopWithInput = false) {
  signal.throwIfAborted();
  requireReservation(env, capacity);
  const log = openSync(join(output, name + ".log"), "w");
  try {
    return startSweepCommand(["repo", ...args], signal, {
      cwd, env: stopWithInput ? {...env, NORM_PLAY_SUPERVISED:"1"} : env,
      stdio: [stopWithInput ? "pipe" : "ignore", log, log], windowsHide: true,
    }, stopWithInput);
  } finally {
    closeSync(log);
  }
}

/** 🧾️ Reads staged browser receipts paired with an active component-model generation. */
export async function publishedModules(browserRoot = join(root, ".cache/b/p/m/browser/prototype")) {
  const read = (path: string) => readFile(path, "utf8").catch(() => undefined);
  const active = new Set<string>();
  const models = join(browserRoot, "component-models");
  for (const entry of await readdir(models).catch(() => [])) {
    const directory = join(models, entry);
    const head = await read(join(directory, "head.json"));
    let generation: unknown;
    try { generation = head && JSON.parse(head).generation; } catch { continue; }
    if (typeof generation !== "string" || !/^[a-f0-9]{24}$/.test(generation)) continue;
    const receipt = await read(join(directory, generation, "🧾️receipt.json"));
    if (receipt && await stat(join(directory, generation, "📦️component.wasm")).then(file => file.isFile() && file.size > 0, () => false)) active.add(receipt);
  }
  const receipts: { pluginId: string; wasmSha256: string; directory: string }[] = [];
  const staged = join(browserRoot, "modules");
  for (const entry of await readdir(staged).catch(() => [])) {
    const dir = join(staged, entry);
    const source = await read(join(dir, "🧾️receipt.json"));
    if (!source || !active.has(source)) continue;
    let receipt: { pluginId?: unknown; wasmSha256?: unknown };
    try { receipt = JSON.parse(source); } catch { continue; }
    const files = await readdir(dir).catch(() => []);
    if (typeof receipt.pluginId === "string" && receipt.pluginId && typeof receipt.wasmSha256 === "string" && receipt.wasmSha256 &&
      files.includes("🌉️bridge.js") && files.includes("🟨️.js") && files.some(name => name.endsWith(".core.wasm"))) {
      receipts.push({ pluginId: receipt.pluginId, wasmSha256: receipt.wasmSha256, directory: dir });
    }
  }
  return receipts;
}

/** ⏳️ Waits for passive publication checks before taking the browser reservation. */
export async function waitForPublication(check: () => Promise<boolean>, intervalMs: number, message: string, signal: AbortSignal) {
  const deadline = performance.now() + 1000 * Number(process.env.NORM_PUBLICATION_WAIT_SECONDS ?? 10800);
  while (performance.now() < deadline) {
    signal.throwIfAborted();
    if (await check()) return;
    await sleep(intervalMs, undefined, { signal });
  }
  throw Error(message);
}

export type PlayProbe = Readonly<{ script: string; log: string; args?: readonly string[]; cwd?: string; environment?: NodeJS.ProcessEnv }>;
export type PlayPlan = Readonly<{
  scope: string; port: string; lanes: readonly string[]; laneLog: (lane: string, phase: string) => string;
  serverLog: string; readyAttempts: number; probes: readonly PlayProbe[]; environment?: NodeJS.ProcessEnv;
}>;

/** 🎡️ Activates lanes, runs their probes and closes the owned service before releasing the grant. */
export async function runPlayPlan(plan: PlayPlan, signal: AbortSignal, capacity = endToEndCapacity) {
  const origin = `http://127.0.0.1:${plan.port}`;
  const env: NodeJS.ProcessEnv = {
    ...process.env, ...plan.environment, SEMIO_TECH_PLAY_PORT: plan.port, SEMIO_TECH_PLAY_SCOPE: plan.scope, PLAYWRIGHT_BASE_URL: origin,
    PLAYWRIGHT_BROWSERS_PATH: join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"),
    SEMIO_PLUGIN_CATALOG: join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"),
  };
  const check = async (args: string[], name: string, cwd = root, activity = signal, environment = env) => {
    const result = await logged(args, name, cwd, environment, activity, capacity).exit;
    activity.throwIfAborted();
    if (result) throw Error(`${name} exited with status ${result}`);
  };
  const registry = join(os, "🔌️plugin/📇️registry");
  const dev = join(os, "🧑‍💻dev/📦️packages/🟦️typescript");
  for (const lane of plan.lanes) {
    for (const [owner, phase, ...tail] of [[registry, "session"], [dev, "prepare", "react", "prototype"], [dev, "activate", "react", "prototype"]]) {
      await check([join(ticket, "native-exec.ts"), owner!, "./📜️script.ts", phase!, lane, ...tail], plan.laneLog(lane, phase!));
    }
  }
  const service = logged([join(ticket, "serve-play-native.ts")], plan.serverLog, root, env, signal, capacity, true);
  const stopped = new AbortController();
  const activity = AbortSignal.any([signal, stopped.signal]);
  void service.exit.then(code => stopped.abort(Error(`${plan.scope} Play service stopped with status ${code}`)), error => stopped.abort(error));
  const serviceReady = async () => {
    for (let attempt = 0; attempt < plan.readyAttempts; attempt++) {
      activity.throwIfAborted();
      const response = await fetch(origin, { signal: AbortSignal.any([activity, AbortSignal.timeout(2000)]) }).catch(() => undefined);
      await response?.body?.cancel();
      if (response?.ok) return;
      await sleep(2000, undefined, { signal: activity });
    }
    throw Error(`${plan.scope} Play service did not start`);
  };
  try {
    await serviceReady();
    for (const probe of plan.probes) {
      await check(["tools", "exec", "bun", "--", join(ticket, probe.script), ...(probe.args ?? [])], probe.log, probe.cwd, activity, { ...env, ...probe.environment });
    }
    activity.throwIfAborted();
  } catch (error) {
    activity.throwIfAborted();
    throw error;
  } finally {
    service.stop();
    await service.exit;
  }
}

/** 🎟️ Runs one Play entrypoint under a single live end-to-end capacity reservation. */
export async function guardedPlay(entry: string, run: (args: string[], signal: AbortSignal) => Promise<void>, before?: (args: string[], signal: AbortSignal) => Promise<void>, capacityFor?: (args: string[]) => PlayCapacity | undefined) {
  const [first, ...tail] = process.argv.slice(2);
  const controller = new AbortController();
  let cancellation = 0;
  const cancel = (code: number) => { cancellation ||= code; controller.abort(); };
  process.once("SIGINT", () => cancel(130));
  process.once("SIGTERM", () => cancel(143));
  const signal = controller.signal;
  try {
    if (first === "--admitted") {
      requireReservation(process.env, capacityFor?.(tail) ?? endToEndCapacity);
      mkdirSync(output, { recursive: true });
      await run(tail, signal);
    } else {
      const args = first === undefined ? [] : [first, ...tail];
      await before?.(args, signal);
      const { megabytes, cpu } = capacityFor?.(args) ?? endToEndCapacity;
      process.exitCode = await startSweepCommand(["repo", "capacity", "run", `--memory=${megabytes}`, `--cpu=${cpu}`, "--",
        "repo", entry, "--admitted", ...args], signal, { cwd: root, stdio: "inherit", windowsHide: true }).exit;
    }
  } catch (error) {
    console.error(`[DEBUG] ${error}`);
    process.exitCode = 1;
  } finally {
    if (cancellation) process.exitCode = cancellation;
  }
}

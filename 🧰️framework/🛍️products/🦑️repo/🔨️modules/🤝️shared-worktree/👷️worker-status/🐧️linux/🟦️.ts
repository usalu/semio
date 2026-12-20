import {existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {meshUserBusEnvironmentV1} from "../../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {settleWorkerStatusV1, workerStatusAdmissionV1, workerStatusFreshV1, workerStatusImplementationV1, workerStatusServiceV1} from "../🟨️status.mjs";
import type {WorkerStatusIdentityV1, WorkerStatusInstallReadinessV1, WorkerStatusPortsV1, WorkerStatusResultV1} from "../🍎️macos/🟦️.ts";
import {FLEET_WORKER_HOME_PLACEHOLDER_V1, FLEET_WORKER_USER_PLACEHOLDER_V1, workerPartsV1, worktreePathV1, type FleetTopologyV1} from "../../🗺️topology/🟦️.ts";
export type {WorkerStatusIdentityV1, WorkerStatusPortsV1, WorkerStatusResultV1} from "../🍎️macos/🟦️.ts";

/** 📄 Renders the Linux user unit for the account and selected language. */
export function renderWorkerStatusAgentV1(topology: FleetTopologyV1, groupId: string, input: Readonly<{home: string; user: string; worktree: string; language: "en" | "de"}>): string {
  const escape = (value: string) => value.replaceAll("\\", "\\\\").replaceAll('"', '\\"').replaceAll("%", "%%").replaceAll("\n", "\\n").replaceAll("\r", "\\r");
  return workerPartsV1(topology, groupId, "linux")["status-definition"]!.replaceAll(worktreePathV1(topology, "linux"), () => escape(input.worktree.replace(/\/+$/u, ""))).replaceAll(FLEET_WORKER_HOME_PLACEHOLDER_V1, () => escape(input.home.replace(/\/+$/u, ""))).replaceAll(FLEET_WORKER_USER_PLACEHOLDER_V1, () => escape(input.user)).replaceAll("__SEMIO_LANGUAGE__", input.language).replace(/^(Environment="SEMIO_LANGUAGE=.*)$/mu, line => [line, ...Object.entries(workerStatusAdmissionV1.environment).map(([name, value]) => `Environment="${escape(name)}=${escape(value)}"`)].join("\n"));
}

const label = workerStatusServiceV1.linux;
const paths = (ports: WorkerStatusPortsV1) => ({target: join(process.env.XDG_CONFIG_HOME || join(ports.home, ".config"), "systemd", "user", label), previous: join(ports.directory, "previous", "unit.service")});
const read = (path: string): string | undefined => {try {return readFileSync(path, "utf8");} catch {return undefined;}};
const notice = (en: string, de: string) => ({en, de});
const bus = async (ports: WorkerStatusPortsV1, install = false): Promise<NodeJS.ProcessEnv | undefined> => {
  for (let attempt = 0; attempt < (install ? 11 : 1); attempt++) {
    if (attempt > 0) await ports.sleep(500);
    const env = meshUserBusEnvironmentV1(process.env, ports.uid);
    if (env && ports.run("systemctl", ["--user", "show-environment"], env as Record<string, string>).status === 0) return env;
  }
  return undefined;
};
const run = (ports: WorkerStatusPortsV1, env: NodeJS.ProcessEnv, args: string[]) => ports.run("systemctl", ["--user", ...args], env as Record<string, string>);
const result = (ports: WorkerStatusPortsV1, env: NodeJS.ProcessEnv | undefined, action: WorkerStatusResultV1["action"], identity: WorkerStatusIdentityV1 | undefined, text: ReturnType<typeof notice>): WorkerStatusResultV1 => {
  const out = env && run(ports, env, ["show", label, "--property=LoadState", "--property=MainPID"]);
  const pid = Number(/^MainPID=(\d+)$/mu.exec(out?.stdout ?? "")?.[1] ?? 0);
  return {action, label, loaded: /^LoadState=loaded$/mu.test(out?.stdout ?? ""), jobPid: pid || null, identity: identity ?? null, client: null, previous: existsSync(paths(ports).previous), notice: text};
};
const unavailable = (ports: WorkerStatusPortsV1) => result(ports, undefined, "failed", undefined, notice("The systemd user manager is unavailable; enable linger and start the user manager", "Der systemd-Benutzerdienst ist nicht verfügbar; Linger und den Benutzerdienst aktivieren"));
const requestStart = (ports: WorkerStatusPortsV1, env: NodeJS.ProcessEnv, deferred: boolean): boolean =>
  run(ports, env, ["daemon-reload"]).status === 0 &&
  run(ports, env, [...deferred ? ["--no-block"] : [], "enable", "--now", label]).status === 0;
const pendingStart = (ports: WorkerStatusPortsV1, env: NodeJS.ProcessEnv) =>
  result(ports, env, "pending", undefined, notice("The service start was accepted and readiness is pending", "Der Dienststart wurde angenommen, die Betriebsbereitschaft steht noch aus"));
const boot = async (ports: WorkerStatusPortsV1, env: NodeJS.ProcessEnv) => {
  const sinceMs = Date.now();
  if (!requestStart(ports, env, false)) return undefined;
  const identity = await settleWorkerStatusV1(ports, {sinceMs});
  const job = run(ports, env, ["show", label, "--property=MainPID"]);
  return identity !== undefined && workerStatusFreshV1(identity, sinceMs) && job.status === 0 && new RegExp(`^MainPID=${identity.pid}$`, "mu").test(job.stdout) ? identity : undefined;
};
const stop = async (ports: WorkerStatusPortsV1, env: NodeJS.ProcessEnv): Promise<boolean> => {
  if (await ports.drain() && await settleWorkerStatusV1(ports, {gone: true})) return false;
  return run(ports, env, ["stop", label]).status === 0;
};
const place = (path: string, value: string) => {mkdirSync(dirname(path), {recursive: true}); const next = `${path}.${process.pid}.${Math.random().toString(36).slice(2)}.next`; writeFileSync(next, value, {mode: 0o644, flag: "wx"}); renameSync(next, path);};

/** 📥 Installs the user unit and restores its previous definition if startup fails. */
export async function installWorkerStatusV1(ports: WorkerStatusPortsV1, unit: string, _language: "en" | "de", readiness: WorkerStatusInstallReadinessV1 = "wait"): Promise<WorkerStatusResultV1> {
  const linger = ports.run("loginctl", ["--no-ask-password", "enable-linger", ports.user]);
  if (linger.status !== 0) return result(ports, undefined, "failed", undefined, notice(`Could not enable linger: ${linger.stderr.trim()}`, `Linger konnte nicht aktiviert werden: ${linger.stderr.trim()}`));
  const env = await bus(ports, true); if (!env) return unavailable(ports);
  const at = paths(ports), current = read(at.target), running = await ports.identity();
  if (current === unit && running?.implementation === workerStatusImplementationV1() && !running.draining) {
    const unchanged = result(ports, env, "unchanged", running, notice("The worker status service is current and running", "Der Worker-Status-Dienst ist aktuell und läuft"));
    if (unchanged.loaded && unchanged.jobPid === running.pid && run(ports, env, ["is-enabled", "--quiet", label]).status === 0) return unchanged;
  }
  const sameUnit = current === unit, deferred = readiness === "defer";
  const replaceRunning = running !== undefined && (!deferred || running.implementation !== workerStatusImplementationV1());
  if ((!sameUnit && current !== undefined || replaceRunning) && !await stop(ports, env)) return result(ports, env, "failed", await ports.identity(), notice("Could not stop the service", "Der Dienst konnte nicht beendet werden"));
  if (deferred && sameUnit) return requestStart(ports, env, true) ? pendingStart(ports, env)
    : result(ports, env, "failed", undefined, notice("The service start was refused", "Der Dienststart wurde abgelehnt"));
  if (sameUnit) {const identity = await boot(ports, env); return result(ports, env, identity ? "started" : "failed", identity, identity ? notice("The service started", "Der Dienst wurde gestartet") : notice("The service did not answer", "Der Dienst antwortete nicht"));}
  const previous = read(at.previous);
  if (current !== undefined) place(at.previous, current);
  place(at.target, unit);
  if (deferred && requestStart(ports, env, true)) return pendingStart(ports, env);
  const identity = deferred ? undefined : await boot(ports, env);
  if (identity) return result(ports, env, "installed", identity, notice("The worker status service is running", "Der Worker-Status-Dienst läuft"));
  if (!deferred) await stop(ports, env);
  if (previous === undefined) rmSync(at.previous, {force: true}); else place(at.previous, previous);
  if (current === undefined) {run(ports, env, ["disable", label]); rmSync(at.target, {force: true}); run(ports, env, ["daemon-reload"]); return result(ports, env, "failed", undefined, notice("The service failed and its unit was removed", "Der Dienst ist fehlgeschlagen und seine Unit wurde entfernt"));}
  place(at.target, current); run(ports, env, ["daemon-reload"]);
  if (deferred) {
    const restored = run(ports, env, ["--no-block", "start", label]).status === 0;
    return result(ports, env, restored ? "restored" : "failed", undefined, restored
      ? notice("The previous unit was restored and its start requested", "Die vorherige Unit wurde wiederhergestellt und ihr Start angefordert")
      : notice("The previous unit was restored but its start was refused", "Die vorherige Unit wurde wiederhergestellt, ihr Start wurde jedoch abgelehnt"));
  }
  run(ports, env, ["start", label]);
  const restored = await settleWorkerStatusV1(ports);
  return result(ports, env, restored ? "restored" : "failed", restored, restored ? notice("The previous service was restored after startup failed", "Der vorherige Dienst wurde nach dem fehlgeschlagenen Start wiederhergestellt") : notice("The previous unit was restored but its service did not answer", "Die vorherige Unit wurde wiederhergestellt, aber ihr Dienst antwortete nicht"));
}

/** ▶️ Starts the installed service. */
export async function startWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const env = await bus(ports); if (!env) return unavailable(ports);
  if (!existsSync(paths(ports).target)) return result(ports, env, "refused", undefined, notice("Install the service first", "Zuerst den Dienst installieren"));
  const identity = await boot(ports, env);
  return result(ports, env, identity ? "started" : "failed", identity, identity ? notice("The service started", "Der Dienst wurde gestartet") : notice("The service did not answer", "Der Dienst antwortete nicht"));
}
/** 🩺 Reports the service identity and systemd state. */
export async function workerStatusStateV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const env = await bus(ports); if (!env) return unavailable(ports);
  const identity = await ports.identity(); return result(ports, env, identity ? "running" : "stopped", identity, identity ? notice("The service is running", "Der Dienst läuft") : notice("The service does not answer", "Der Dienst antwortet nicht"));
}
/** 🚰 Lets the running service finish its requests and stop; `Restart=always` starts a fresh instance after `RestartSec`, only `stop` keeps it stopped. */
export async function drainWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const env = await bus(ports); if (!env) return unavailable(ports);
  const asked = await ports.drain(), identity = asked ? await settleWorkerStatusV1(ports, {gone: true}) : await ports.identity();
  return result(ports, env, identity ? "failed" : "drained", identity, identity ? notice("The service still answers", "Der Dienst antwortet noch") : notice("The service drained", "Der Dienst wurde geleert"));
}
/** ⏹ Stops the service until the next start. */
export async function stopWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const env = await bus(ports); if (!env) return unavailable(ports); const stopped = await stop(ports, env);
  const identity = await ports.identity(); return result(ports, env, stopped && !identity ? "stopped" : "failed", identity, stopped && !identity ? notice("The service was stopped", "Der Dienst wurde beendet") : notice("The service could not be stopped", "Der Dienst konnte nicht beendet werden"));
}
/** ⏪ Swaps the current and previous unit definitions. */
export async function rollbackWorkerStatusV1(ports: WorkerStatusPortsV1): Promise<WorkerStatusResultV1> {
  const env = await bus(ports); if (!env) return unavailable(ports);
  const at = paths(ports), previous = read(at.previous), current = read(at.target);
  if (previous === undefined) return result(ports, env, "refused", await ports.identity(), notice("There is no previous service", "Es gibt keinen vorherigen Dienst"));
  if (!await stop(ports, env)) return result(ports, env, "failed", await ports.identity(), notice("Could not stop the service", "Der Dienst konnte nicht beendet werden"));
  place(at.target, previous);
  if (current === undefined) rmSync(at.previous, {force: true}); else place(at.previous, current);
  const identity = await boot(ports, env);
  if (!identity) {await stop(ports, env); if (current === undefined) rmSync(at.target, {force: true}); else place(at.target, current); place(at.previous, previous); run(ports, env, ["daemon-reload"]); if (current !== undefined) run(ports, env, ["start", label]);}
  return result(ports, env, identity ? "rolled-back" : "failed", identity, identity ? notice("The previous service is running", "Der vorherige Dienst läuft") : notice("The previous service did not answer", "Der vorherige Dienst antwortete nicht"));
}

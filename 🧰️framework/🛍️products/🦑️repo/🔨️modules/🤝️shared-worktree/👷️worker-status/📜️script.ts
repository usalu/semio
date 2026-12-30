#!/usr/bin/env repo
import {refuseHeldInstallerV1} from "../../📚️library/🏗️build/✋️holds/🟦️.ts";
import {foreignServiceRefusalV1} from "../🔁️replica/🧷️sidecars/🕸️mesh/🏠️account/🟨️.mjs";
import {isMainModuleV1, onTerminationV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {spawnSync} from "node:child_process";
import {appendFileSync, existsSync, mkdirSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {homedir, userInfo} from "node:os";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as sleep} from "node:timers/promises";
import {signStableIdentityV1} from "../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {hostReadinessV1, hostStepTextV1} from "../../📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🚦️readiness/🟦️.ts";
import {readTopologyV1 as readFleetTopologyV1} from "../🗺️topology/🟦️.ts";
import * as macos from "./🍎️macos/🟦️.ts";
import * as linux from "./🐧️linux/🟦️.ts";
import {runWorkerStatusWindowsV1} from "./🪟️windows/🟦️.ts";
import {readTranscriptV1, readWorkerStatusV1, serveWorkerStatusV1, workerStatusDirectoryV1, workerStatusImplementationV1, workerStatusMeshDirectoryV1, workerStatusRequestV1, workerStatusSocketV1} from "./🟨️status.mjs";
import {readTopologyV1} from "./🟨️topology.mjs";
import {readMachinesV1} from "./🟨️machines.mjs";
import {clearV1, planClearV1, readStorageV1, storageTargetsV1} from "./💽️storage/🟨️.mjs";
import {dashboardPortsV1, dashboardProgramV1, runDashboardV1, type DashboardLanguageV1, type DashboardVerbV1} from "./🎛️dashboard/🟦️.ts";

type WorkerStatusPortsV1 = macos.WorkerStatusPortsV1;
type WorkerStatusLifecyclePortsV1 = Readonly<{platform: NodeJS.Platform; ports: WorkerStatusPortsV1}>;
const WINDOWS_DIRECTORY = join(dirname(fileURLToPath(import.meta.url)), "🪟️windows");
const WORKTREE = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..", "..", "..");
const USAGE = "usage: 📜️script.ts snapshot [--limit <n>] [--peer <id>] [--verb <verb>] [--state <state>] [--since <ms>] [--until <ms>] [--text <text>] | transcript <id> | topology | machines | storage | clear-plan <target> [<scope>] | clear <target> [<scope>] | serve [--client <path>] | life <marker> | dashboard web|tui|status|stop (the dashboard of the status menu; one JSON event per line) | client (macOS: rebuild and swap only the menu bar app) | install | start | status | drain | stop | rollback (macOS launchd, Linux systemd user unit, Windows scheduled task: install and status only)";
const STATES = ["running", "succeeded", "failed", "refused", "interrupted"];

const option = (args: readonly string[], name: string): string | undefined => {const index = args.indexOf(`--${name}`); return index >= 0 ? args[index + 1] : undefined;};

/** 🧭️ The worktree the service reads: `SEMIO_WORKSPACE_ROOT`, else the checkout this script belongs to. */
export const workerStatusWorktreeV1 = (environment: Readonly<Record<string, string | undefined>>): string => environment.SEMIO_WORKSPACE_ROOT !== undefined && environment.SEMIO_WORKSPACE_ROOT !== "" ? environment.SEMIO_WORKSPACE_ROOT : WORKTREE;

/** 🔎️ The activity filter of the `snapshot` options; an invalid value is refused by name. */
export function workerStatusFilterV1(args: readonly string[]): Readonly<Record<string, string | number>> {
  const filter: Record<string, string | number> = {};
  for (const [flag, key] of [["peer", "peer"], ["verb", "verb"], ["text", "text"], ["state", "state"]] as const) {const value = option(args, flag); if (value !== undefined) filter[key] = value;}
  for (const [flag, key] of [["since", "sinceMs"], ["until", "untilMs"]] as const) {const value = option(args, flag); if (value !== undefined) {if (!/^\d+$/u.test(value)) throw Error(`--${flag} needs milliseconds / --${flag} braucht Millisekunden`); filter[key] = Number(value);}}
  if (filter.state !== undefined && !STATES.includes(String(filter.state))) throw Error(`--state is one of ${STATES.join(", ")} / --state ist eines von ${STATES.join(", ")}`);
  return filter;
}

/** 🧭️ The `repo` program the dashboard runs: the first of the service programs that answers, on Windows the command of the account. */
const dashboardRepoV1 = (ports: WorkerStatusPortsV1, host: NodeJS.Platform): string => {
  if (host === "win32") {const own = join(ports.home, ".local", "bin", "repo.exe"); return existsSync(own) ? own : "repo.exe";}
  const picked = macos.pickWorkerStatusProgramV1(ports.run, macos.workerStatusProgramsV1(ports.home));
  return "program" in picked ? picked.program : "repo";
};

/** 🎛️ `dashboard web|tui|status|stop` answers the menu with events. */
async function runWorkerStatusDashboardV1(verb: string | undefined, write: (text: string) => void, notice: (line: string) => void, environment: Readonly<Record<string, string | undefined>>, host: NodeJS.Platform): Promise<number> {
  const language = environment.SEMIO_LANGUAGE;
  if (language !== "en" && language !== "de") {notice("Set SEMIO_LANGUAGE to en or de / SEMIO_LANGUAGE auf en oder de setzen"); return 2;}
  if (verb !== "web" && verb !== "tui" && verb !== "status" && verb !== "stop") {notice(USAGE); return 2;}
  const worktree = workerStatusWorktreeV1(environment), directory = join(workerStatusDirectoryV1(environment), "dashboard");
  const program = dashboardProgramV1(environment, () => dashboardRepoV1(realPorts(environment), host));
  const ports = dashboardPortsV1({environment, directory, worktree, language: language as DashboardLanguageV1, program});
  return await runDashboardV1(verb as DashboardVerbV1, ports, event => write(`${JSON.stringify(event)}\n`));
}

const realPorts = (environment: Readonly<Record<string, string | undefined>>): WorkerStatusPortsV1 => {
  const socket = workerStatusSocketV1(environment);
  return {
    uid: userInfo().uid, user: userInfo().username, home: environment.HOME ?? homedir(), directory: workerStatusDirectoryV1(environment),
    run: (command, args, extra) => {const refused = foreignServiceRefusalV1(command, args, environment.HOME ?? homedir()); if (refused !== undefined) return {status: 1, stdout: "", stderr: refused}; const out = spawnSync(command, [...args], {encoding: "utf8", timeout: 600_000, env: {...process.env, ...extra}}); return {status: out.status ?? 1, stdout: out.stdout ?? "", stderr: out.stderr ?? String(out.error ?? "")};},
    identity: async signal => {try {const [answer] = await workerStatusRequestV1(socket, {op: "identity"}, {timeoutMs: 1500, signal}); return answer?.ok === true ? answer.value : undefined;} catch {return undefined;}},
    probe: async () => {
      try {
        const [answer] = await workerStatusRequestV1(socket, {op: "identity"}, {timeoutMs: 1500});
        return answer?.ok === true ? `${socket} answers as pid ${answer.value.pid} started ${new Date(answer.value.startedAtMs).toISOString()}${answer.value.draining ? " draining" : ""}` : `${socket} answers without an identity: ${JSON.stringify(answer).slice(0, 160)}`;
      } catch (error) {return `${socket} probe failed: ${(error as {code?: string}).code ?? (error as Error).message}`;}
    },
    drain: async () => {try {const [answer] = await workerStatusRequestV1(socket, {op: "drain"}, {timeoutMs: 1500}); return answer?.ok === true;} catch {return false;}},
    sign: bundle => signStableIdentityV1(bundle, {kind: "status", home: environment.HOME ?? homedir()}),
    sleep: (milliseconds, signal) => sleep(milliseconds, undefined, {signal}),
    kill: pid => {try {process.kill(pid, "SIGTERM"); return true;} catch {return false;}},
  };
};

/** 📜️ Runs one worker status command with explicit sinks and returns its exit code: the reads (`snapshot`, `transcript`, `topology`) work on every platform without the service; `serve` runs the service; the lifecycle (`install`, `start`, `status`, `drain`, `stop`, `rollback`) manages the service of the account on the platform it runs on: the launchd agent on macOS (`🍎️macos`), the systemd user unit on Linux (`🐧️linux`) and, on Windows, the scheduled task through `🪟️windows/Install.ps1` and `Life.ps1` (`install`, `status`; the other commands are refused); on every platform `install` drains the running service only after the new one showed its sign of life (`life <marker>`) and can be cancelled. `install` takes no option and is idempotent: a second run reports `unchanged` on macOS and Linux and ends with 0. */
export async function runWorkerStatusScriptV1(args: readonly string[], signal: AbortSignal, write: (text: string) => void, notice: (line: string) => void, environment: Readonly<Record<string, string | undefined>> = process.env, lifecycle?: WorkerStatusLifecyclePortsV1): Promise<number> {
  const [command, ...rest] = args, worktree = workerStatusWorktreeV1(environment), meshDirectory = workerStatusMeshDirectoryV1(environment);
  const host = lifecycle?.platform ?? process.platform;
  const json = (value: unknown): void => write(`${JSON.stringify(value)}\n`);
  try {
    if (command === "snapshot") {const limit = option(rest, "limit"); json(readWorkerStatusV1({worktree, meshDirectory, limit: limit === undefined ? undefined : Number(limit), filter: workerStatusFilterV1(rest)})); return 0;}
    if (command === "transcript") {
      const record = readTranscriptV1(meshDirectory, rest[0]);
      try {const audit = join(workerStatusDirectoryV1(environment), "access.jsonl"); mkdirSync(dirname(audit), {recursive: true, mode: 0o700}); appendFileSync(audit, `${JSON.stringify({atMs: Date.now(), op: "transcript", id: rest[0], purpose: "export", found: record !== null, via: "cli"})}\n`, {mode: 0o600});} catch {}
      if (record === null) {notice(`No transcript is stored for ${rest[0]} / Für ${rest[0]} ist kein Protokoll gespeichert`); return 1;}
      json(record); return 0;
    }
    if (command === "topology") {json(await readTopologyV1(worktree)); return 0;}
    if (command === "machines") {const machine = JSON.parse(readFileSync(join(worktree, ".cache", "f", "machine.json"), "utf8")) as {storeRoot?: string; originId?: string}; json(await readMachinesV1({storeRoot: machine.storeRoot ?? "", observer: machine.originId ?? null})); return 0;}
    if (command === "storage") {json({storage: await readStorageV1({worktree, meshDirectory, signal}), targets: storageTargetsV1}); return 0;}
    if (command === "clear-plan" || command === "clear") {
      const target = rest[0];
      if (!storageTargetsV1.some((entry: {id: string}) => entry.id === target)) {notice(`clear targets / Leerziele: ${storageTargetsV1.map((entry: {id: string}) => entry.id).join(", ")}`); return 2;}
      const context = {worktree, meshDirectory, signal, ...rest[1] === undefined ? {} : {scope: rest[1]}};
      json(command === "clear-plan" ? await planClearV1(target, context) : await clearV1(target, {...context, progress: (message: unknown) => notice(String((message as {en?: string})?.en ?? message))}));
      return 0;
    }
    if (command === "life") {
      const marker = rest[0] ?? "", folder = join(workerStatusDirectoryV1(environment), "life");
      if (rest.length !== 1 || dirname(marker) !== folder || !/^[0-9a-f-]{36}\.json$/u.test(marker.slice(folder.length + 1))) {notice(`life needs one marker <uuid>.json in ${folder} / life braucht eine Markierung <uuid>.json in ${folder}`); return 2;}
      writeFileSync(`${marker}.next`, `${JSON.stringify({version: 1, pid: process.pid, atMs: Date.now(), implementation: workerStatusImplementationV1()})}\n`);
      renameSync(`${marker}.next`, marker);
      return 0;
    }
    if (command === "serve") return await serveWorkerStatusV1({socket: workerStatusSocketV1(environment), worktree, meshDirectory, signal, environment: environment as NodeJS.ProcessEnv, ...option(rest, "client") === undefined ? {} : {client: option(rest, "client")}});
    if (command === "dashboard") return await runWorkerStatusDashboardV1(rest.length === 1 ? rest[0] : undefined, write, notice, environment, host);
    if (!["install", "client", "start", "status", "drain", "stop", "rollback"].includes(command ?? "")) {notice(USAGE); return 2;}
    if (command === "install" || command === "rollback") refuseHeldInstallerV1("worker-status", environment);
    const platform = host === "darwin" ? macos : host === "linux" ? linux : undefined;
    if ((command === "install" || command === "client") && rest.length > 0) {notice(USAGE); return 2;}
    if (command === "client" && platform !== macos) {notice("client applies to macOS; elsewhere install refreshes the menu / client gilt für macOS; sonst erneuert install das Menü"); return 2;}
    const progress = (text: Readonly<{en: string; de: string}>): void => notice(`${text.en} / ${text.de}`);
    const ports: WorkerStatusPortsV1 = {progress, ...lifecycle?.ports ?? {...realPorts(environment), hostState: () => hostReadinessV1({home: environment.HOME ?? homedir(), environment: {...environment}, root: worktree, progress: (step, fields) => progress(hostStepTextV1(step, fields))})}};
    const outcome = command === "client" ? await (async () => {
      const language = environment.SEMIO_LANGUAGE;
      if (language !== "en" && language !== "de") throw Error("Set SEMIO_LANGUAGE to en or de / SEMIO_LANGUAGE auf en oder de setzen");
      return macos.refreshWorkerStatusClientV1(ports, language, signal);
    })() : platform === undefined ? await runWorkerStatusWindowsV1(command!, ports, {worktree, directory: WINDOWS_DIRECTORY}, signal) : command === "install" ? await (async () => {
      const language = environment.SEMIO_LANGUAGE;
      if (language !== "en" && language !== "de") throw Error("Set SEMIO_LANGUAGE to en or de / SEMIO_LANGUAGE auf en oder de setzen");
      const machine = JSON.parse(readFileSync(join(worktree, ".cache", "f", "machine.json"), "utf8")) as {groupId?: unknown};
      if (typeof machine.groupId !== "string") throw Error("This machine has no fleet group in .cache/f/machine.json / Diese Maschine hat keine Fleet-Gruppe in .cache/f/machine.json");
      const rendered = platform.renderWorkerStatusAgentV1(readFleetTopologyV1(), machine.groupId, {home: ports.home, user: ports.user, worktree, language});
      return host === "darwin" ? macos.installWorkerStatusV1(ports, rendered, language, signal) : linux.installWorkerStatusV1(ports, rendered, language, signal);
    })() : command === "start" ? await platform.startWorkerStatusV1(ports) : command === "status" ? await platform.workerStatusStateV1(ports) : command === "drain" ? await platform.drainWorkerStatusV1(ports) : command === "stop" ? await platform.stopWorkerStatusV1(ports) : await platform.rollbackWorkerStatusV1(ports);
    if (command === "install") signal.throwIfAborted();
    const episode = outcome.episode;
    notice(episode === undefined || episode.first ? `${outcome.notice.en} / ${outcome.notice.de}` : `Still ${episode.state} since ${new Date(episode.sinceMs).toISOString()}, reported before / Weiterhin ${episode.state} seit ${new Date(episode.sinceMs).toISOString()}, bereits gemeldet`);
    json(outcome);
    return ["failed", "refused", "restored", "host-missing", "host-not-applicable", "host-not-executable", "host-not-first", "consent-pending", "start-hung"].includes(outcome.action) || command === "status" && outcome.action !== "running" ? 1 : 0;
  } catch (error) {
    if (command === "install" && signal.aborted) {
      notice("Worker status installation interrupted / Installation des Worker-Status-Dienstes unterbrochen");
      return 130;
    }
    notice(error instanceof Error ? error.message : String(error));
    return 1;
  }
}

if (isMainModuleV1(import.meta.url)) {
  const controller = new AbortController(), stop = onTerminationV1(() => controller.abort());
  process.exitCode = await runWorkerStatusScriptV1(process.argv.slice(2), controller.signal, text => {process.stdout.write(text);}, line => {process.stderr.write(`${line}\n`);});
  stop();
}

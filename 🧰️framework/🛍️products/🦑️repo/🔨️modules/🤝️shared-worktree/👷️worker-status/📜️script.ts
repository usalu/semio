#!/usr/bin/env repo
import {isMainModuleV1, onTerminationV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {spawnSync} from "node:child_process";
import {appendFileSync, mkdirSync, readFileSync} from "node:fs";
import {homedir, userInfo} from "node:os";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {signStableIdentityV1} from "../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {readTopologyV1 as readFleetTopologyV1} from "../🗺️topology/🟦️.ts";
import {drainWorkerStatusV1, installWorkerStatusV1, renderWorkerStatusAgentV1, rollbackWorkerStatusV1, startWorkerStatusV1, stopWorkerStatusV1, workerStatusStateV1, type WorkerStatusPortsV1} from "./🍎️macos/🟦️.ts";
import {readTranscriptV1, readWorkerStatusV1, serveWorkerStatusV1, workerStatusDirectoryV1, workerStatusMeshDirectoryV1, workerStatusRequestV1, workerStatusSocketV1} from "./🟨️status.mjs";
import {readTopologyV1} from "./🟨️topology.mjs";
import {readMachinesV1} from "./🟨️machines.mjs";
import {clearV1, planClearV1, readStorageV1, storageTargetsV1} from "./💽️storage/🟨️.mjs";

const WORKTREE = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..", "..", "..");
const USAGE = "usage: 📜️script.ts snapshot [--limit <n>] [--peer <id>] [--verb <verb>] [--state <state>] [--since <ms>] [--until <ms>] [--text <text>] | transcript <id> | topology | machines | storage | clear-plan <target> [<scope>] | clear <target> [<scope>] | serve [--client <path>] | install | start | status | drain | stop | rollback";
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

const realPorts = (environment: Readonly<Record<string, string | undefined>>): WorkerStatusPortsV1 => {
  const socket = workerStatusSocketV1(environment);
  return {
    uid: userInfo().uid, user: userInfo().username, home: environment.HOME ?? homedir(), directory: workerStatusDirectoryV1(environment),
    run: (command, args, extra) => {const out = spawnSync(command, [...args], {encoding: "utf8", timeout: 600_000, env: {...process.env, ...extra}}); return {status: out.status ?? 1, stdout: out.stdout ?? "", stderr: out.stderr ?? String(out.error ?? "")};},
    identity: async () => {try {const [answer] = await workerStatusRequestV1(socket, {op: "identity"}, {timeoutMs: 1500}); return answer?.ok === true ? answer.value : undefined;} catch {return undefined;}},
    drain: async () => {try {const [answer] = await workerStatusRequestV1(socket, {op: "drain"}, {timeoutMs: 1500}); return answer?.ok === true;} catch {return false;}},
    sign: bundle => signStableIdentityV1(bundle, {kind: "status", home: environment.HOME ?? homedir()}),
    sleep: milliseconds => new Promise(done => setTimeout(done, milliseconds)),
  };
};

/** 📜️ Runs one worker status command with explicit sinks and returns its exit code: the reads (`snapshot`, `transcript`, `topology`) work on every platform without the service; `serve` runs the service; the lifecycle (`install`, `start`, `status`, `drain`, `stop`, `rollback`) manages the launchd agent of the account on macOS. */
export async function runWorkerStatusScriptV1(args: readonly string[], signal: AbortSignal, write: (text: string) => void, notice: (line: string) => void, environment: Readonly<Record<string, string | undefined>> = process.env): Promise<number> {
  const [command, ...rest] = args, worktree = workerStatusWorktreeV1(environment), meshDirectory = workerStatusMeshDirectoryV1(environment);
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
    if (command === "serve") return await serveWorkerStatusV1({worktree, meshDirectory, signal, environment: environment as NodeJS.ProcessEnv, ...option(rest, "client") === undefined ? {} : {client: option(rest, "client")}});
    if (!["install", "start", "status", "drain", "stop", "rollback"].includes(command ?? "")) {notice(USAGE); return 2;}
    if (process.platform !== "darwin") {notice("The worker status agent is managed here on macOS; Windows installs it with 🪟️windows/Install.ps1, Linux with its systemd user unit (pending) / Der Worker-Status-Agent wird hier unter macOS verwaltet; Windows installiert ihn mit 🪟️windows/Install.ps1, Linux mit seiner systemd-Benutzereinheit (ausstehend)"); return 2;}
    const ports = realPorts(environment);
    const outcome = command === "install" ? await (async () => {
      const language = environment.SEMIO_LANGUAGE;
      if (language !== "en" && language !== "de") throw Error("Set SEMIO_LANGUAGE to en or de / SEMIO_LANGUAGE auf en oder de setzen");
      const machine = JSON.parse(readFileSync(join(worktree, ".cache", "f", "machine.json"), "utf8")) as {groupId?: unknown};
      if (typeof machine.groupId !== "string") throw Error("This machine has no fleet group in .cache/f/machine.json / Diese Maschine hat keine Fleet-Gruppe in .cache/f/machine.json");
      return installWorkerStatusV1(ports, renderWorkerStatusAgentV1(readFleetTopologyV1(), machine.groupId, {home: ports.home, user: ports.user, worktree, language}), language);
    })() : command === "start" ? await startWorkerStatusV1(ports) : command === "status" ? await workerStatusStateV1(ports) : command === "drain" ? await drainWorkerStatusV1(ports) : command === "stop" ? await stopWorkerStatusV1(ports) : await rollbackWorkerStatusV1(ports);
    notice(`${outcome.notice.en} / ${outcome.notice.de}`);
    json(outcome);
    return ["failed", "refused", "restored"].includes(outcome.action) || command === "status" && outcome.action !== "running" ? 1 : 0;
  } catch (error) {notice(error instanceof Error ? error.message : String(error)); return 1;}
}

if (isMainModuleV1(import.meta.url)) {
  const controller = new AbortController(), stop = onTerminationV1(() => controller.abort());
  process.exitCode = await runWorkerStatusScriptV1(process.argv.slice(2), controller.signal, text => {process.stdout.write(text);}, line => {process.stderr.write(`${line}\n`);});
  stop();
}

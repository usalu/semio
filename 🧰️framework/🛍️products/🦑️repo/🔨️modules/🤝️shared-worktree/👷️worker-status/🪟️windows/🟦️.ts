import {randomUUID} from "node:crypto";
import {existsSync, rmSync} from "node:fs";
import {join} from "node:path";
import {workerStatusServiceV1} from "../🟨️status.mjs";
import {awaitWorkerStatusLifeV1, clearWorkerStatusEpisodeV1, workerStatusEpisodeV1, workerStatusStartHungNoticeV1, type WorkerStatusLifeLookV1, type WorkerStatusLifeV1} from "../💓️life/🟦️.ts";
import type {WorkerStatusPortsV1, WorkerStatusResultV1} from "../🍎️macos/🟦️.ts";
export type {WorkerStatusPortsV1, WorkerStatusResultV1} from "../🍎️macos/🟦️.ts";

const label = workerStatusServiceV1.windows, LIFE_TASK = `${label}-life`;
const POWERSHELL = ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass"] as const;
const NOT_RUN = ["267011", "267009"];
const tail = (text: string): string => text.trim().split(/\r?\n/u).slice(-3).join(" ").slice(0, 400);
const result = (action: WorkerStatusResultV1["action"], loaded: boolean, en: string, de: string): WorkerStatusResultV1 => ({action, label, loaded, jobPid: null, identity: null, client: null, previous: false, notice: {en, de}});
const script = (ports: WorkerStatusPortsV1, directory: string, file: string, args: readonly string[]) => ports.run("powershell.exe", [...POWERSHELL, "-File", join(directory, file), ...args]);

/** 👀️ One look at the life task from the `State=` and `LastTaskResult=` lines of `Life.ps1 look` and whether its marker is there: running while the task runs, exited once it ran to a result (267011 has not run, 267009 is running).
 * @see ../🧬️service.json `#/$defs/lifeLook`
 * @see https://learn.microsoft.com/windows/win32/taskschd/task-scheduler-error-and-success-constants */
export function workerStatusWindowsLifeLookV1(look: string, marked: boolean, elapsedMilliseconds: number): WorkerStatusLifeLookV1 {
  const field = (name: string): string => new RegExp(`^${name}=(.*)$`, "mu").exec(look)?.[1]?.trim() ?? "";
  const state = field("State"), last = field("LastTaskResult"), loaded = state !== "" && state !== "Absent";
  return {marked, loaded, running: loaded && state === "Running", exited: loaded && state !== "Running" && /^-?\d+$/u.test(last) && !NOT_RUN.includes(last), elapsedMilliseconds};
}

const proveLife = async (ports: WorkerStatusPortsV1, directory: string, app: string, signal?: AbortSignal): Promise<Readonly<{verdict: WorkerStatusLifeV1; trouble: string}>> => {
  const folder = join(ports.directory, "life"), marker = join(folder, `${randomUUID()}.json`);
  const drop = (): void => {script(ports, directory, "Life.ps1", ["-Action", "drop"]); rmSync(folder, {recursive: true, force: true});};
  const started = script(ports, directory, "Life.ps1", ["-Action", "start", "-App", app, "-Marker", marker]);
  try {
    const verdict: WorkerStatusLifeV1 = started.status !== 0 ? "failed" : await awaitWorkerStatusLifeV1(ports, elapsed => workerStatusWindowsLifeLookV1(script(ports, directory, "Life.ps1", ["-Action", "look"]).stdout, existsSync(marker), elapsed), signal);
    const trouble = verdict === "alive" ? "" : started.status !== 0 ? `Life.ps1 ${started.status}: ${tail(started.stderr || started.stdout)}` : tail(script(ports, directory, "Life.ps1", ["-Action", "look"]).stdout);
    drop();
    return {verdict, trouble};
  } catch (error) {
    drop();
    throw error;
  }
};

const install = async (ports: WorkerStatusPortsV1, input: Readonly<{worktree: string; directory: string}>, signal?: AbortSignal): Promise<WorkerStatusResultV1> => {
  const staged = script(ports, input.directory, "Install.ps1", ["-Worktree", input.worktree, "-Stage"]);
  const plan = (() => {try {return JSON.parse(staged.stdout.trim().split(/\r?\n/u).at(-1) ?? "") as {app?: unknown; change?: unknown};} catch {return undefined;}})();
  if (staged.status !== 0 || typeof plan?.app !== "string" || typeof plan.change !== "boolean") return result("failed", false, `Staging the worker status program failed (${staged.status}): ${tail(staged.stderr || staged.stdout)}`, `Das Worker-Status-Programm konnte nicht bereitgestellt werden (${staged.status}): ${tail(staged.stderr || staged.stdout)}`);
  signal?.throwIfAborted();
  if (plan.change) {
    const life = await proveLife(ports, input.directory, plan.app, signal);
    if (life.verdict === "held") {
      const hung = workerStatusStartHungNoticeV1(LIFE_TASK, life.trouble);
      return {...result("start-hung", true, hung.en, hung.de), episode: workerStatusEpisodeV1(ports.directory, "start-hung")};
    }
    if (life.verdict !== "alive") return result("failed", true, `The new worker status program gave no sign of life (${life.verdict}), the running task is left alone: ${life.trouble}`, `Das neue Worker-Status-Programm gab kein Lebenszeichen (${life.verdict}), die laufende Aufgabe bleibt unberührt: ${life.trouble}`);
    signal?.throwIfAborted();
  }
  const out = script(ports, input.directory, "Install.ps1", ["-Worktree", input.worktree]);
  if (out.status !== 0) return result("failed", false, `Installing the worker status task failed and the previous one was put back (${out.status}): ${tail(out.stderr || out.stdout)}`, `Die Worker-Status-Aufgabe konnte nicht installiert werden, die vorherige wurde wiederhergestellt (${out.status}): ${tail(out.stderr || out.stdout)}`);
  clearWorkerStatusEpisodeV1(ports.directory);
  return plan.change
    ? result("installed", true, `The worker status task is installed and running: ${tail(out.stdout)}`, `Die Worker-Status-Aufgabe ist installiert und läuft: ${tail(out.stdout)}`)
    : result("unchanged", true, "The worker status task is current and running", "Die Worker-Status-Aufgabe ist aktuell und läuft");
};

/** 🪟️ The lifecycle commands the Windows tray service has: `install` stages the tray program (`Install.ps1 -Stage`: compiled once per source digest and self-tested), proves a changed program through the life task (`Life.ps1`, progress lines, cancellation) and only then lets `Install.ps1` stop the running task, replace the installed copy and start it again (it puts the previous one back when the start fails); a program that stays silent leaves the running task alone (`start-hung` once per episode, else `failed`); `status` reads the scheduled task; the other commands have no Windows counterpart and are refused by name. `ports.run` carries the timeout. @see ./Install.ps1 @see ./Life.ps1 */
export async function runWorkerStatusWindowsV1(command: string, ports: WorkerStatusPortsV1, input: Readonly<{worktree: string; directory: string}>, signal?: AbortSignal): Promise<WorkerStatusResultV1> {
  if (command === "install") return install(ports, input, signal);
  if (command === "status") {
    const out = ports.run("powershell.exe", [...POWERSHELL, "-Command", `(Get-ScheduledTask -TaskName '${label}' -ErrorAction Stop).State`]);
    const running = out.status === 0 && out.stdout.trim() === "Running";
    return running ? result("running", true, "The worker status task is running", "Die Worker-Status-Aufgabe läuft") : result("stopped", out.status === 0, `The worker status task is not running (${tail(out.stdout || out.stderr) || "absent"})`, `Die Worker-Status-Aufgabe läuft nicht (${tail(out.stdout || out.stderr) || "fehlt"})`);
  }
  return result("refused", false, `Windows has no ${command} for the worker status task; use install or status`, `Windows kennt kein ${command} für die Worker-Status-Aufgabe; install oder status verwenden`);
}

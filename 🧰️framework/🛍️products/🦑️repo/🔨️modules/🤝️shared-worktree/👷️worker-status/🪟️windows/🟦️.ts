import {join} from "node:path";
import {workerStatusServiceV1} from "../🟨️status.mjs";
import type {WorkerStatusPortsV1, WorkerStatusResultV1} from "../🍎️macos/🟦️.ts";
export type {WorkerStatusPortsV1, WorkerStatusResultV1} from "../🍎️macos/🟦️.ts";

const label = workerStatusServiceV1.windows;
const POWERSHELL = ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass"] as const;
const tail = (text: string): string => text.trim().split(/\r?\n/u).slice(-3).join(" ").slice(0, 400);
const result = (action: WorkerStatusResultV1["action"], loaded: boolean, en: string, de: string): WorkerStatusResultV1 => ({action, label, loaded, jobPid: null, identity: null, client: null, previous: false, notice: {en, de}});

/** 🪟️ The lifecycle commands the Windows tray service has: `install` runs `Install.ps1` for the worktree (compiles the tray program once per source digest, self-tests it, replaces the installed copy and registers and starts the scheduled task, so a second run changes nothing and ends with 0) and `status` reads the scheduled task; the other commands have no Windows counterpart and are refused by name. `ports.run` carries the timeout. @see ./Install.ps1 */
export async function runWorkerStatusWindowsV1(command: string, ports: WorkerStatusPortsV1, input: Readonly<{worktree: string; directory: string}>): Promise<WorkerStatusResultV1> {
  if (command === "install") {
    const out = ports.run("powershell.exe", [...POWERSHELL, "-File", join(input.directory, "Install.ps1"), "-Worktree", input.worktree]);
    return out.status === 0
      ? result("installed", true, `The worker status task is installed and running: ${tail(out.stdout)}`, `Die Worker-Status-Aufgabe ist installiert und läuft: ${tail(out.stdout)}`)
      : result("failed", false, `Installing the worker status task failed (${out.status}): ${tail(out.stderr || out.stdout)}`, `Die Worker-Status-Aufgabe konnte nicht installiert werden (${out.status}): ${tail(out.stderr || out.stdout)}`);
  }
  if (command === "status") {
    const out = ports.run("powershell.exe", [...POWERSHELL, "-Command", `(Get-ScheduledTask -TaskName '${label}' -ErrorAction Stop).State`]);
    const running = out.status === 0 && out.stdout.trim() === "Running";
    return running ? result("running", true, "The worker status task is running", "Die Worker-Status-Aufgabe läuft") : result("stopped", out.status === 0, `The worker status task is not running (${tail(out.stdout || out.stderr) || "absent"})`, `Die Worker-Status-Aufgabe läuft nicht (${tail(out.stdout || out.stderr) || "fehlt"})`);
  }
  return result("refused", false, `Windows has no ${command} for the worker status task; use install or status`, `Windows kennt kein ${command} für die Worker-Status-Aufgabe; install oder status verwenden`);
}

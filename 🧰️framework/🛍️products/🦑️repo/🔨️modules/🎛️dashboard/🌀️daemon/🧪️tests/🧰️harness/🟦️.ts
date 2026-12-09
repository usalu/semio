/** 🧰️ The Node reference runs of the daemon cases: the shared child program started by Node's own child_process module, so every exit code, signal death, output and environment a daemon case expects comes from the operating system and not from the daemon.
 *
 * @see https://nodejs.org/api/child_process.html
 * @see ../../../🧪️tests/🧫️fixtures/🌀️control-plane/child.mjs
 */
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { constants } from "node:os";

export const CHILD = "shared://🌀️control-plane/child.mjs";

export type Run = { stdout: string; status: number | null; pid: number };

/** 🌱️ The variables a program needs to run, and what a case adds. */
export function environment(extra: Record<string, string> = {}): Record<string, string> {
  const kept = ["PATH", "Path", "SystemRoot", "SYSTEMROOT", "windir", "TEMP", "TMP", "HOME", "USERPROFILE", "LANG", "ComSpec", "PATHEXT"];
  return { ...Object.fromEntries(kept.filter((name) => process.env[name] !== undefined).map((name) => [name, process.env[name]!])), ...extra };
}

/** 🏃️ Runs one mode of the child program to its end, or until the time is up for a program that holds on. */
export function run(program: string, mode: string, args: string[] = [], options: { env?: Record<string, string>; input?: string; timeout?: number; cwd?: string } = {}): Run {
  const done = spawnSync("node", [program, mode, ...args], { env: options.env ?? environment(), input: options.input, timeout: options.timeout ?? 20000, cwd: options.cwd, encoding: "utf8" });
  if (done.error !== undefined && (done.error as NodeJS.ErrnoException).code === "ENOENT") throw new Error("the node executable is not on the path");
  return { stdout: done.stdout ?? "", status: done.status, pid: done.pid };
}

/** 📜️ The non-empty lines of a text. */
export function linesOf(text: string): string[] {
  return text.split(/\r?\n/).filter((line) => line.length > 0);
}

/** 🏁️ The exit code of a child as a shell reports it: its own, or 128 plus the number of the signal that ended it. */
function reported(code: number | null, signal: NodeJS.Signals | null): number {
  return code ?? 128 + (signal === null ? 0 : constants.signals[signal]);
}

/** 📡️ Starts one mode, waits until it printed its marker, sends the signals one after another and gives the code the child ended with. */
export async function signalled(program: string, mode: string, marker: string, signals: NodeJS.Signals[], args: string[] = []): Promise<number> {
  const child: ChildProcess = spawn("node", [program, mode, ...args], { env: environment(), stdio: ["pipe", "pipe", "inherit"] });
  let output = "";
  child.stdout!.on("data", (chunk: Buffer) => (output += chunk.toString("utf8")));
  const ended = new Promise<number>((resolve) => child.on("close", (code, signal) => resolve(reported(code, signal))));
  const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));
  for (let waited = 0; !output.includes(marker) && waited < 20000; waited += 20) await pause(20);
  for (const signal of signals) {
    child.kill(signal);
    await pause(400);
  }
  return Promise.race([ended, pause(15000).then(() => -1)]);
}

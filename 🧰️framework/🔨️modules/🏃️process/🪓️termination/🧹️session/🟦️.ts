import { execFile } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { tmpdir, platform as osPlatform } from "node:os";
import { join } from "node:path";
import { terminateOwnedProcessTreeGracefullyV1, TERMINATION_POLICY_V1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

/** 🧹️ How owned build trees are owned by a session: the token every owned command carries and the sweep that ends build processes whose session is gone.
 * @see ../🧬️schema/🔣️.json `Session`
 * @see ./🦀️.rs */
export const OWNED_SESSION_POLICY_V1 = schema.definitions.Session.const;

/** 🏷️ One process that carries a session token: its pid, program name and the pid of the session that owns it. */
export type TaggedSessionProcessV1 = Readonly<{ pid: number; program: string; owner: number }>;

/** 🎫️ The token of a process as owner: `<pid>-<creation time in ms>`. */
export const ownedSessionTokenV1 = (pid: number = process.pid, now: number = Date.now()): string => `${pid}-${now}`;

/** 🏷️ The environment variable that marks a command, and so everything it starts, as owned by this process. */
export const ownedSessionEnvironmentV1 = (pid: number = process.pid): Readonly<Record<string, string>> => ({ [OWNED_SESSION_POLICY_V1.tokenVariable]: ownedSessionTokenV1(pid) });

/** 🔎️ The owner pid a token names (`<pid>-<digits>`), nothing for anything else or for pid 1 and below. */
export function ownerOfSessionTokenV1(token: string): number | undefined {
  const found = /^(\d{1,10})-(\d+)$/u.exec(token);
  const pid = found === null ? 0 : Number(found[1]);
  return Number.isSafeInteger(pid) && pid > 1 ? pid : undefined;
}

const programOf = (first: string): string => first.split(/[\\/]/u).pop() ?? first;

/** 📋️ Reads the rows of `ps -A -ww -E -o pid=,command=` (macOS appends the environment to the command) that carry a session token; every other row is skipped. */
export function parseTaggedSessionRowsV1(text: string): readonly TaggedSessionProcessV1[] {
  const mark = `${OWNED_SESSION_POLICY_V1.tokenVariable}=`;
  return text.split("\n").flatMap((line) => {
    const found = /^\s*(\d+)\s+(.*)$/u.exec(line);
    if (found === null) return [];
    const rest = found[2]!, at = rest.startsWith(mark) ? 0 : rest.indexOf(` ${mark}`) + 1;
    if (at <= 0 && !rest.startsWith(mark)) return [];
    const owner = ownerOfSessionTokenV1(rest.slice(at + mark.length).split(/\s/u, 1)[0] ?? "");
    const first = rest.split(/\s+/u, 1)[0] ?? "";
    return owner === undefined || first === "" ? [] : [Object.freeze({ pid: Number(found[1]), program: programOf(first), owner })];
  });
}

/** 🪦️ The processes among `tagged` that are provably orphaned build processes: a swept program whose owning session does not exist any more. */
export const orphanedSessionProcessesV1 = (tagged: readonly TaggedSessionProcessV1[], alive: (pid: number) => boolean): readonly TaggedSessionProcessV1[] => tagged.filter((row) => row.pid > 1 && (OWNED_SESSION_POLICY_V1.sweepPrograms as readonly string[]).includes(row.program) && !alive(row.owner));

/** 💓️ Whether a process of this pid exists (one that cannot be signalled for lack of permission exists too). */
export function sessionPidAliveV1(pid: number): boolean {
  try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; }
}

/** 🗂️ The processes of this machine that carry a session token: `ps -E` on macOS, `/proc/<pid>/environ` on Linux, nothing elsewhere (a Windows tree ends through its job object). */
export function readTaggedSessionProcessesV1(platform: string = osPlatform()): Promise<readonly TaggedSessionProcessV1[]> {
  const mark = `${OWNED_SESSION_POLICY_V1.tokenVariable}=`;
  if (platform === "linux") {
    return Promise.resolve(readdirSync("/proc").flatMap((name) => {
      if (!/^\d+$/u.test(name)) return [];
      try {
        const token = readFileSync(`/proc/${name}/environ`, "utf8").split("\0").find((row) => row.startsWith(mark))?.slice(mark.length);
        const owner = token === undefined ? undefined : ownerOfSessionTokenV1(token);
        return owner === undefined ? [] : [{ pid: Number(name), program: programOf(readFileSync(`/proc/${name}/cmdline`, "utf8").split("\0")[0] ?? ""), owner }];
      } catch { return []; }
    }));
  }
  if (platform !== "darwin") return Promise.resolve([]);
  return new Promise((resolve) => execFile("ps", ["-A", "-ww", "-E", "-o", "pid=,command="], { encoding: "utf8", maxBuffer: 512 << 20, env: { ...process.env, LC_ALL: "C" } }, (error, stdout) => resolve(error ? [] : parseTaggedSessionRowsV1(stdout))));
}

/** 🗣️ The bilingual notice of one sweep, `<English> / <German>`. */
export function describeSessionSweepV1(ended: readonly TaggedSessionProcessV1[]): string {
  const limit = OWNED_SESSION_POLICY_V1.listedProcesses;
  const list = ended.slice(0, limit).map((row) => `${row.pid} ${row.program} (session ${row.owner})`).join("; ") + (ended.length > limit ? `; +${ended.length - limit}` : "");
  return (["en", "de"] as const).map((language) => schema.definitions.SessionTexts.const[language].swept.replace("{count}", String(ended.length)).replace("{list}", list)).join(" / ");
}

/** 🔌️ What the sweep observes and does: the tagged processes, liveness and the graceful end of a tree; a test replaces them. */
export type SessionSweepHostV1 = Readonly<{ tagged?: () => Promise<readonly TaggedSessionProcessV1[]>; alive?: (pid: number) => boolean; terminate?: (pid: number) => Promise<void>; report?: (text: string) => void }>;

/** 🧹️ Ends every orphaned build process of the machine (the tree of each, SIGTERM then SIGKILL after the grace of the termination policy) and answers the processes it ended. Only a process that carries a session token whose owner is gone is touched, never one by its program name alone. */
export async function sweepOrphanedSessionsV1(host: SessionSweepHostV1 = {}): Promise<readonly TaggedSessionProcessV1[]> {
  const found = orphanedSessionProcessesV1(await (host.tagged ?? readTaggedSessionProcessesV1)(), host.alive ?? sessionPidAliveV1);
  if (found.length === 0) return found;
  const terminate = host.terminate ?? ((pid: number) => terminateOwnedProcessTreeGracefullyV1(pid, { graceMilliseconds: TERMINATION_POLICY_V1.graceMilliseconds }));
  await Promise.all(found.map((row) => terminate(row.pid).catch(() => undefined)));
  (host.report ?? ((text: string) => { process.stderr.write(text + "\n"); }))(describeSessionSweepV1(found));
  return found;
}

/** ⏱️ Whether this machine is due a sweep, and marks it done: at most one per interval, decided by the mtime of a marker in the temporary directory (the marker of the native twin). */
export function sessionSweepDueV1(now: number = Date.now(), directory: string = join(tmpdir(), OWNED_SESSION_POLICY_V1.stateDirectory)): boolean {
  const marker = join(directory, "swept");
  try { if (now - statSync(marker).mtimeMs < OWNED_SESSION_POLICY_V1.sweepIntervalMilliseconds) return false; } catch {}
  try { mkdirSync(directory, { recursive: true }); writeFileSync(marker, String(process.pid)); return true; } catch { return false; }
}

/** 🔎️ Whether a command is one of the swept build programs (cargo, rustc, ...). */
export const ownedSweepProgramV1 = (command: string): boolean => (OWNED_SESSION_POLICY_V1.sweepPrograms as readonly string[]).includes(programOf(command).replace(/\.exe$/iu, ""));

/** 🚦️ Runs the throttled sweep before an owned swept program starts; a failure of the sweep never fails the command. */
export async function sweepBeforeOwnedCommandV1(command: string, host: SessionSweepHostV1 & Readonly<{ due?: () => boolean }> = {}): Promise<readonly TaggedSessionProcessV1[]> {
  if (!ownedSweepProgramV1(command) || !(host.due ?? sessionSweepDueV1)()) return [];
  return sweepOrphanedSessionsV1(host).catch(() => []);
}

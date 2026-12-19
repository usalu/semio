import { spawnSync } from "node:child_process";
import { readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { processPidExistsV1 } from "../../../🔖️identity/🟦️.ts";
import orphans from "../../🟨️bun/🪦️orphans/🧬️schema/🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const, tokenVariable = orphans.definitions.Protocol.const.tokenVariable;

/** 👤️ The owner row of a sandbox root: the pid and the start time the system reports for it, and the test run token it was born under (null outside a test run).
 * @see ./🧬️schema/🔣️.json */
export type SandboxOwnerV1 = Readonly<{ version: 1; pid: number; start: string | null; run: string | null }>;

/** 🎫️ The pid of the runner a test run token names (`<runner pid>-<uuid>`), or undefined for a token of another shape. */
export function testRunTokenRunnerV1(token: string | null | undefined): number | undefined {
  const match = /^([0-9]+)-/u.exec(token ?? "");
  return match === null ? undefined : Number(match[1]);
}

/** 🪪️ Names the start time the system reports for a process, so a recycled pid is never taken for the owner. */
export function processStartV1(pid: number): string | null {
  if (process.platform === "win32") return null;
  const run = spawnSync("/bin/ps", ["-o", "lstart=", "-p", String(pid)], { encoding: "utf8", env: { PATH: "/usr/bin:/bin", LC_ALL: "C" } });
  const text = run.status === 0 ? run.stdout.trim() : "";
  return text === "" ? null : text;
}

/** 🙋️ Writes the owner row of a sandbox root for the current process, registered with the test run token of its environment. */
export function writeSandboxOwnerV1(root: string, pid: number = process.pid, start: string | null = processStartV1(pid), run: string | null = process.env[tokenVariable] || null): SandboxOwnerV1 {
  const owner: SandboxOwnerV1 = { version: 1, pid, start, run };
  writeFileSync(join(root, protocol.owner), JSON.stringify(owner));
  return owner;
}

/** 📖️ Reads the owner row of a sandbox root; a bare pid number is an owner without a start time, anything else is no owner. */
export function readSandboxOwnerV1(root: string): SandboxOwnerV1 | undefined {
  let text: string;
  try { text = readFileSync(join(root, protocol.owner), "utf8").trim(); } catch { return undefined; }
  if (/^[0-9]+$/u.test(text)) return Number(text) > 0 ? { version: 1, pid: Number(text), start: null, run: null } : undefined;
  try {
    const row = JSON.parse(text) as Omit<SandboxOwnerV1, "run"> & { run?: string | null };
    return row.version === 1 && Number.isSafeInteger(row.pid) && row.pid > 0 && (row.start === null || typeof row.start === "string") && (row.run === undefined || row.run === null || typeof row.run === "string") ? { version: 1, pid: row.pid, start: row.start, run: row.run ?? null } : undefined;
  } catch { return undefined; }
}

/** ❤️ Tells whether the owner still runs: the pid exists, when a start time was recorded the process has that start time, and when a test run token was recorded the runner of that run still exists (a harness that died takes its run with it, whatever its orphaned children do). */
export function sandboxOwnerAliveV1(owner: SandboxOwnerV1, start: (pid: number) => string | null = processStartV1): boolean {
  const runner = testRunTokenRunnerV1(owner.run);
  if (runner !== undefined && !processPidExistsV1(runner)) return false;
  if (!processPidExistsV1(owner.pid)) return false;
  return owner.start === null || start(owner.pid) === owner.start;
}

/** 🫀️ Decides whether a sandbox still lives: its owner runs, or it has no owner row yet and is younger than the declared grace. Pure and language-agnostic. */
export function sandboxVerdictV1(owner: "alive" | "dead" | "none", ageMilliseconds: number, graceMilliseconds: number = protocol.ownerlessGraceMilliseconds): boolean {
  return owner === "none" ? ageMilliseconds <= graceMilliseconds : owner === "alive";
}

/** 🫀️ Tells whether the sandbox at a root still lives, reading its owner row and the age of its directory. */
export function sandboxRootAliveV1(root: string, now: number = Date.now(), start: (pid: number) => string | null = processStartV1): boolean {
  const owner = readSandboxOwnerV1(root);
  let age = Infinity;
  try { age = now - statSync(root).mtimeMs; } catch {}
  return sandboxVerdictV1(owner === undefined ? "none" : sandboxOwnerAliveV1(owner, start) ? "alive" : "dead", age);
}

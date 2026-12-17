import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { processPidExistsV1 } from "../../../🔖️identity/🟦️.ts";
import { sandboxParentsV1 } from "../📐️layout/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const protocol = schema.definitions.Protocol.const;

/** 👤️ The owner row of a sandbox root: the pid and the start time the system reports for it.
 * @see ./🧬️schema/🔣️.json */
export type SandboxOwnerV1 = Readonly<{ version: 1; pid: number; start: string | null }>;

/** 🧹️ What one sweep over sandbox parents removed and kept. */
export type SandboxSweepReportV1 = Readonly<{ removed: number; kept: number }>;

/** 🪪️ Names the start time the system reports for a process, so a recycled pid is never taken for the owner. */
export function processStartV1(pid: number): string | null {
  if (process.platform === "win32") return null;
  const run = spawnSync("/bin/ps", ["-o", "lstart=", "-p", String(pid)], { encoding: "utf8", env: { PATH: "/usr/bin:/bin", LC_ALL: "C" } });
  const text = run.status === 0 ? run.stdout.trim() : "";
  return text === "" ? null : text;
}

/** 🙋️ Writes the owner row of a sandbox root for the current process. */
export function writeSandboxOwnerV1(root: string, pid: number = process.pid, start: string | null = processStartV1(pid)): SandboxOwnerV1 {
  const owner: SandboxOwnerV1 = { version: 1, pid, start };
  writeFileSync(join(root, protocol.owner), JSON.stringify(owner));
  return owner;
}

/** 📖️ Reads the owner row of a sandbox root; a bare pid number is an owner without a start time, anything else is no owner. */
export function readSandboxOwnerV1(root: string): SandboxOwnerV1 | undefined {
  let text: string;
  try { text = readFileSync(join(root, protocol.owner), "utf8").trim(); } catch { return undefined; }
  if (/^[0-9]+$/u.test(text)) return Number(text) > 0 ? { version: 1, pid: Number(text), start: null } : undefined;
  try {
    const row = JSON.parse(text) as SandboxOwnerV1;
    return row.version === 1 && Number.isSafeInteger(row.pid) && row.pid > 0 && (row.start === null || typeof row.start === "string") ? row : undefined;
  } catch { return undefined; }
}

/** ❤️ Tells whether the owner still runs: the pid exists and, when a start time was recorded, the process has that start time. */
export function sandboxOwnerAliveV1(owner: SandboxOwnerV1, start: (pid: number) => string | null = processStartV1): boolean {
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

/** 🧹️ Removes the dead sandbox directories below the given parents; a live, young or foreign entry stays. */
export function sweepSandboxRootsV1(parents: readonly string[], alive: (root: string) => boolean = sandboxRootAliveV1): SandboxSweepReportV1 {
  let removed = 0, kept = 0;
  for (const parent of parents) {
    let names: string[];
    try { names = readdirSync(parent); } catch { continue; }
    for (const entry of names) {
      if (!new RegExp(protocol.sandboxName, "u").test(entry)) continue;
      const root = join(parent, entry);
      let real: string;
      try { real = realpathSync(root); } catch { continue; }
      if (dirname(real) !== realpathSync(parent) || alive(root)) { kept++; continue; }
      try { rmSync(real, { recursive: true, force: true, maxRetries: 3 }); removed++; } catch { kept++; }
    }
  }
  return { removed, kept };
}

/** 🌐️ Sweeps every directory the layout can place private repository roots in: the dead roots go, live and young ones stay. */
export function sweepSandboxParentsV1(options: Readonly<{ extra?: readonly string[]; parents?: ReturnType<typeof sandboxParentsV1>; alive?: (root: string) => boolean }> = {}): SandboxSweepReportV1 {
  return sweepSandboxRootsV1((options.parents ?? sandboxParentsV1({ extra: options.extra })).roots, options.alive);
}

/** 🪝️ Releases a sandbox root by removing its tree. */
export function releaseSandboxRootV1(root: string): boolean {
  let real = resolve(root);
  try { real = realpathSync(real); } catch {}
  rmSync(real, { recursive: true, force: true });
  return !existsSync(real);
}

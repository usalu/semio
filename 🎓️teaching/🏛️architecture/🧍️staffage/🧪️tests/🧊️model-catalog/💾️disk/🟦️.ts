/** 💾️ The disk a unit of the sweep needs, checked before it starts, and the faults that are not verdicts: a unit that runs out of disk, memory or time says nothing about its asset and is recorded as `not run`, to be repeated.
 *
 * @see ../🟦️.ts — the case that checks the room before every unit and records the faults
 * @see ../📒️ledger/🟦️.ts — the `not-run` record
 */
import { randomBytes } from "node:crypto";
import { readFileSync, readdirSync, rmSync, statSync, statfsSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** 🧱️ The work directories of a unit start with this name followed by the process id of its owner, `staffage-models-<pid>-<random>`. */
export const WORK_PREFIX = "staffage-models-";

/** 🏷️ The prefix of the work directories of this process. */
export const workPrefix = (pid = process.pid): string => `${WORK_PREFIX}${pid}-`;

const alive = (pid: number): boolean => {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
};

const CODES = new Set(["ENOSPC", "EDQUOT", "EMFILE", "ENFILE", "ENOMEM", "ETIMEDOUT"]);

/** 🚧️ Thrown when a unit cannot give a verdict for a reason of the machine: not enough free space before it starts, or code that changed while it ran. */
export class ResourceFault extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ResourceFault";
  }
}

/** 🔎️ Whether an error is a failure of the machine (no space, descriptors or memory, a deadline, an aborted run) and not a finding about an asset. */
export const isResourceFault = (error: unknown): boolean => {
  const fault = error as { code?: string; name?: string; message?: string } | null;
  return fault instanceof ResourceFault || CODES.has(fault?.code ?? "") || ["AbortError", "TimeoutError"].includes(fault?.name ?? "") || /no space left|out of memory|heap out of|the test-file policy|deadline/iu.test(fault?.message ?? "");
};

/** 📏️ The free bytes of the volume the work directories lie on. */
export const freeBytes = (directory = tmpdir()): number => {
  const stats = statfsSync(directory);
  return Number(stats.bavail) * Number(stats.bsize);
};

/** 🏷️ The reservation files of the units that run at once (several lanes share the volume): `staffage-reserve-<pid>-<random>`, holding the bytes the unit may keep. */
const RESERVE = /^staffage-reserve-(\d+)-/u;

/** 📌️ Reserves `bytes` of the volume for the unit of this process until the returned function is called; other lanes count it against their own free space. */
export function reserve(bytes: number, directory = tmpdir()): () => void {
  const path = join(directory, `staffage-reserve-${process.pid}-${randomBytes(4).toString("hex")}`);
  writeFileSync(path, String(bytes));
  return () => rmSync(path, { force: true });
}

/** 🤝️ The bytes the units of other live processes have reserved (a reservation of a dead process is removed). */
export function reservedByOthers(directory = tmpdir(), isAlive = alive): number {
  let total = 0;
  try {
    for (const entry of readdirSync(directory)) {
      const owner = RESERVE.exec(entry)?.[1];
      if (owner === undefined || Number(owner) === process.pid) continue;
      if (!isAlive(Number(owner))) rmSync(join(directory, entry), { force: true });
      else total += Number(readFileSync(join(directory, entry), "utf8")) || 0;
    }
  } catch {
    return total;
  }
  return total;
}

/** 🛡️ Refuses with a clear message, before anything is written, when `needed` bytes (the peak of the unit plus the reserve) are not free after what the other lanes have reserved. */
export function ensureRoom(unit: string, needed: number, directory = tmpdir(), free = freeBytes, reserved = reservedByOthers): void {
  const taken = reserved(directory);
  const available = free(directory) - taken;
  if (available < needed) throw new ResourceFault(`${unit} needs about ${Math.ceil(needed / 1e6)} MB in ${directory} and ${Math.floor(available / 1e6)} MB are free (${Math.floor(taken / 1e6)} MB reserved by other lanes): free the space (repo cache gc) and repeat the unit`);
}

/** 🧹️ Removes the work directories whose owning process is dead and that were untouched for `quietMs`: what a run killed by its deadline leaves behind; a directory of a running process is never touched, however old. Returns the bytes freed. */
export function clearStale(quietMs = 60_000, directory = tmpdir(), now = Date.now(), isAlive = alive): number {
  let freed = 0;
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const owner = entry.isDirectory() ? /^staffage-models-(\d+)-/u.exec(entry.name)?.[1] : undefined;
    if (owner === undefined || isAlive(Number(owner))) continue;
    const path = join(directory, entry.name);
    if (now - statSync(path).mtimeMs < quietMs) continue;
    freed += sizeOf(path);
    rmSync(path, { recursive: true, force: true });
  }
  return freed;
}

const sizeOf = (path: string): number => readdirSync(path, { withFileTypes: true }).reduce((sum, e) => sum + (e.isDirectory() ? sizeOf(join(path, e.name)) : statSync(join(path, e.name)).size), 0);

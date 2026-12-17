import { readdir, lstat } from "node:fs/promises";
import { join } from "node:path";
import { hostCapacityDirectoryV1 } from "../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";

/** 🎟️ Conservatively observes machine-wide work and detached setup without changing their ledgers. */
export async function jobsIdle(worktree: string, signal: AbortSignal): Promise<boolean> {
  try {
    signal.throwIfAborted();
    const directory = hostCapacityDirectoryV1();
    const [grants, queue] = await Promise.all([readdir(join(directory, "grants")), readdir(join(directory, "queue"))]);
    if ([...grants, ...queue].some((name) => name.endsWith(".json"))) return false;
    try {
      await lstat(join(worktree, ".cache", "f", "ready", "running.json"));
      return false;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") return false;
    }
    return !signal.aborted;
  } catch {
    return false;
  }
}

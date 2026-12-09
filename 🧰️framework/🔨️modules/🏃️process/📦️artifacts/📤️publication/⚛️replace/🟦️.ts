import { existsSync, mkdirSync, readdirSync, renameSync, rmSync } from "node:fs";
import { basename, dirname, join } from "node:path";

/** 🗂️ The filesystem operations of an in-place replacement, so a fake can stand in for the Windows branch. */
export type ReplaceFilesystemV1 = Readonly<{
  exists: (path: string) => boolean;
  rename: (from: string, to: string) => void;
  remove: (path: string) => void;
  list: (directory: string) => readonly string[];
  mkdir: (directory: string) => void;
}>;

/** 🌐️ The host operations of an in-place replacement. */
export type ReplaceHostV1 = Readonly<{ platform: string; pid: number; alive: (pid: number) => boolean; filesystem: ReplaceFilesystemV1 }>;

export const REAL_REPLACE_FILESYSTEM_V1: ReplaceFilesystemV1 = Object.freeze({
  exists: existsSync,
  rename: renameSync,
  remove: path => rmSync(path, { recursive: true, force: true }),
  list: directory => readdirSync(directory),
  mkdir: directory => void mkdirSync(directory, { recursive: true }),
});

/** 🧭️ The strategy of a platform: POSIX renames over the destination atomically; Windows renames a running executable but cannot overwrite or delete it, so it moves the old file aside to `<name>.<pid>.old` first. */
export function replaceStrategyV1(platform: string): "rename-over" | "move-aside" {
  return platform === "win32" ? "move-aside" : "rename-over";
}

/** 🧹️ Removes `<name>.<pid>.old` leftovers of the destination whose process is gone; a leftover still held by a live process (or undeletable) stays for the next publish. */
export function sweepAsideFilesV1(destination: string, host: ReplaceHostV1): void {
  const directory = dirname(destination), prefix = basename(destination) + ".";
  for (const entry of host.filesystem.list(directory)) {
    const match = entry.startsWith(prefix) ? /^(\d+)\.old$/.exec(entry.slice(prefix.length)) : null;
    if (!match || host.alive(Number(match[1]))) continue;
    try { host.filesystem.remove(join(directory, entry)); } catch { continue; }
  }
}

/** ⚛️ Puts `source` at `destination` so a reader sees the complete old or complete new file: one rename on POSIX; on Windows the old file moves aside to `<destination>.<pid>.old` (renaming a running executable is allowed), the new one is renamed in and the aside file is removed when possible, else swept on a later publish. */
export function replaceFileV1(source: string, destination: string, host: ReplaceHostV1): void {
  host.filesystem.mkdir(dirname(destination));
  if (replaceStrategyV1(host.platform) === "rename-over") { host.filesystem.rename(source, destination); return; }
  sweepAsideFilesV1(destination, host);
  const aside = `${destination}.${host.pid}.old`;
  const had = host.filesystem.exists(destination);
  if (had) host.filesystem.rename(destination, aside);
  try { host.filesystem.rename(source, destination); }
  catch (error) { if (had) host.filesystem.rename(aside, destination); throw error; }
  if (had) try { host.filesystem.remove(aside); } catch { return; }
}

/** 🫀️ Whether a process exists (signal 0). */
export function processAliveV1(pid: number): boolean {
  try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; }
}

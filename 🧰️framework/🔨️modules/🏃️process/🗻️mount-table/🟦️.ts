/** 🗻️ The one reading of the mount table: `read` with every row, or `unknown` with the reason. No caller may take a failed, slow, empty or cut-off reading for "not mounted".
 * @see ./🧬️schema/🔣️.json */
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type MountReasonV1 = "platform" | "failed" | "timeout" | "empty" | "cut-off" | "no-root" | "unresolved";
export type MountRowV1 = Readonly<{ device: string; path: string; type: string }>;
export type MountTableV1 = Readonly<{ kind: "read"; rows: readonly MountRowV1[] }> | Readonly<{ kind: "unknown"; reason: MountReasonV1 }>;
export type MountStateV1 = Readonly<{ kind: "mounted" }> | Readonly<{ kind: "not-mounted" }> | Readonly<{ kind: "unknown"; reason: MountReasonV1 }>;
export type MountsBelowV1 = Readonly<{ kind: "listed"; paths: readonly string[] }> | Readonly<{ kind: "unknown"; reason: MountReasonV1 }>;
export type MountRunV1 = Readonly<{ status: number | null; signal?: string | null; stdout?: string | null; error?: Readonly<{ code?: string }> }>;
export type MountCommandV1 = Readonly<{ program: string; args: readonly string[]; platform: string; milliseconds?: number }>;

const policy = schema.definitions.Policy.const;
const lines: Readonly<Record<string, RegExp>> = { darwin: /^(.+?) on (.+) \(([^(),]+)[^()]*\)$/u, linux: /^(.+?) on (.+) type (\S+) \([^()]*\)$/u };

/** 🪟️ The volumes of a `mountvol` listing and the folders each is mounted at; only the `\\?\Volume{…}\` lines and the paths under them are read, so the language of the help text does not matter.
 * @see https://learn.microsoft.com/windows-server/administration/windows-commands/mountvol */
function mountvolRowsV1(text: string): readonly MountRowV1[] | undefined {
  const rows: MountRowV1[] = [];
  let volume: string | undefined, answered = true;
  for (const line of text.split("\n").map(row => row.replace(/\r$/u, ""))) {
    const named = /^\s*(\\\\\?\\Volume\{[0-9a-fA-F-]{36}\}\\)\s*$/u.exec(line);
    if (named) { if (!answered) return undefined; volume = named[1]; answered = false; continue; }
    if (volume === undefined || !/^\s+\S/u.test(line)) continue;
    answered = true;
    const folder = /^\s+([A-Za-z]:\\.*?)\s*$/u.exec(line)?.[1];
    if (folder !== undefined) rows.push({ device: volume, path: folder.length > 3 ? folder.replace(/\\+$/u, "") : folder, type: "volume" });
  }
  return volume === undefined || !answered ? undefined : rows;
}

/** 🔑️ The spelling two paths are compared by: a drive path ignores case, the slash direction and a trailing slash. */
const keyOf = (path: string): string => /^[A-Za-z]:/u.test(path) ? path.normalize("NFC").replaceAll("\\", "/").replace(/\/+$/u, "").toLowerCase() : path.normalize("NFC");

/** ⚖️ Reads one finished `mount` or `mountvol` run. */
export function judgeMountTableV1(run: MountRunV1, platform: string): MountTableV1 {
  const unknown = (reason: MountReasonV1): MountTableV1 => ({ kind: "unknown", reason });
  const line = lines[platform];
  if (line === undefined && platform !== "win32") return unknown("platform");
  if (run.error?.code === "ETIMEDOUT" || (run.signal ?? null) !== null) return unknown("timeout");
  if (run.error !== undefined || run.status !== 0) return unknown("failed");
  const text = run.stdout ?? "";
  if (text === "") return unknown("empty");
  if (!text.endsWith("\n")) return unknown("cut-off");
  if (line === undefined) {
    const volumes = mountvolRowsV1(text);
    if (volumes === undefined) return unknown(text.includes("\\\\?\\Volume{") ? "cut-off" : "no-root");
    return volumes.some(row => /^[A-Za-z]:\\$/u.test(row.path)) ? { kind: "read", rows: volumes } : unknown("no-root");
  }
  const found = text.slice(0, -1).split("\n").map(row => line.exec(row));
  if (found.some(match => match === null)) return unknown("cut-off");
  const rows = found.map(match => ({ device: match![1]!, path: match![2]!, type: match![3]!.trim() }));
  return rows.some(row => row.path === "/") ? { kind: "read", rows } : unknown("no-root");
}

/** 📖️ Asks this machine for its mount table, bounded in time. */
export function readMountTableSyncV1(milliseconds: number = policy.milliseconds, command?: MountCommandV1): MountTableV1 {
  const program = (policy.programs as Readonly<Record<string, string>>)[process.platform];
  const asked = command ?? (program === undefined ? undefined : { program, args: [], platform: process.platform });
  if (asked === undefined) return { kind: "unknown", reason: "platform" };
  const run = spawnSync(asked.program, [...asked.args], { encoding: "utf8", timeout: asked.milliseconds ?? milliseconds, killSignal: "SIGKILL", maxBuffer: policy.maximumBytes, windowsHide: true });
  return judgeMountTableV1(run as MountRunV1, asked.platform);
}

/** 🧭️ `path` as the volume spells it. A missing tail is appended to its nearest existing parent; `undefined` when the volume does not answer. */
const resolvedOf = (path: string, real: (path: string) => string): string | undefined => {
  const rest: string[] = [];
  for (let at = path; ; ) {
    try { const found = real(at); return rest.length === 0 ? found : join(found, ...rest); } catch (error) {
      const code = (error as { code?: string }).code;
      if (code !== "ENOENT" && code !== "ENOTDIR") return undefined;
      const up = dirname(at);
      if (up === at) return path;
      rest.unshift(basename(at));
      at = up;
    }
  }
};

const spelled = (path: string, real: (path: string) => string): readonly string[] | undefined => {
  const resolved = resolvedOf(path, real);
  return resolved === undefined ? undefined : [...new Set([keyOf(path), keyOf(resolved)])];
};

/** 📌️ Whether a volume is mounted exactly at `path`, however the path is spelled. */
export function mountStateV1(table: MountTableV1, path: string, real: (path: string) => string = realpathSync.native): MountStateV1 {
  if (table.kind === "unknown") return table;
  const names = spelled(path, real);
  if (names === undefined) return { kind: "unknown", reason: "unresolved" };
  return { kind: table.rows.some(row => names.includes(keyOf(row.path))) ? "mounted" : "not-mounted" };
}

/** 🪆️ The mount points strictly inside `path`, deepest first. */
export function mountsBelowV1(table: MountTableV1, path: string, real: (path: string) => string = realpathSync.native): MountsBelowV1 {
  if (table.kind === "unknown") return table;
  const names = spelled(path, real);
  if (names === undefined) return { kind: "unknown", reason: "unresolved" };
  return { kind: "listed", paths: table.rows.map(row => row.path).filter(found => names.some(name => keyOf(found) !== name && keyOf(found).startsWith(`${name === "/" ? "" : name}/`))).sort((left, right) => right.length - left.length) };
}

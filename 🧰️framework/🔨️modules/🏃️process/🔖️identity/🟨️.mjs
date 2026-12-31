import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The tolerances of a process identity; the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const PROCESS_IDENTITY_POLICY_V1 = Object.freeze({...schema.definitions.Policy.const});

const POSIX_COLUMNS = "lstart=";
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** 🧮️ The creation time in ms of one `ps -o lstart=` text, `null` when it is not that shape. */
export function parsePosixProcessStartV1(text) {
  const found = /^\s*[A-Za-z]{3}\s+([A-Za-z]{3})\s+(\d{1,2})\s+(\d{2}):(\d{2}):(\d{2})\s+(\d{4})\s*$/u.exec(text);
  if (found === null) return null;
  const month = MONTHS.indexOf(found[1]);
  return month < 0 ? null : Date.UTC(Number(found[6]), month, Number(found[2]), Number(found[3]), Number(found[4]), Number(found[5]));
}

/** 🕰️ Converts the kernel timeval to the same epoch-millisecond identity as native Rust (twin of `darwinTimevalMillisecondsV1`). */
export function darwinTimevalMillisecondsV1(seconds, microseconds) {
  if (seconds <= 0n || microseconds < 0n || microseconds >= 1000000n) return undefined;
  const result = seconds * 1000n + microseconds / 1000n;
  return result <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(result) : undefined;
}

let darwinProcessInfo;
/** 🍎️ The creation time of a live process read from the kernel in microseconds of work (`proc_pidinfo(PROC_PIDTBSDINFO)` through the runtime's FFI, with millisecond precision), `undefined` when this is not macOS under Bun or the kernel does not name the process (another user's, gone): the caller then asks the process table. A spawned `ps` is a process launch that a busy host can hold for seconds, and the unit cache pays one in every unit before it starts.
 * @see https://developer.apple.com/documentation/kernel/proc_bsdinfo */
export function readDarwinProcessStartV1(pid, platform = process.platform) {
  if (platform !== "darwin" || process.platform !== "darwin" || !process.versions.bun) return undefined;
  if (darwinProcessInfo === undefined) {
    try {
      const {dlopen, FFIType, ptr} = createRequire(import.meta.url)("bun:ffi");
      const lib = dlopen("libproc.dylib", {proc_pidinfo: {args: [FFIType.i32, FFIType.i32, FFIType.u64, FFIType.ptr, FFIType.i32], returns: FFIType.i32}});
      darwinProcessInfo = (target) => {
        const buffer = new Uint8Array(136);
        if (lib.symbols.proc_pidinfo(target, 3, 0n, ptr(buffer), 136) !== 136) return undefined;
        const view = new DataView(buffer.buffer);
        if (view.getUint32(12, true) !== target || view.getUint32(4, true) === 5) return undefined;
        return darwinTimevalMillisecondsV1(view.getBigUint64(120, true), view.getBigUint64(128, true));
      };
    } catch { darwinProcessInfo = null; }
  }
  try { return darwinProcessInfo?.(pid); } catch { return undefined; }
}

/** 🕰️ Reads the creation time of one process from the operating system (plain-JavaScript twin of `readProcessStartV1`). */
export function readProcessStartV1(pid, platform = process.platform) {
  const id = Math.trunc(pid);
  if (!Number.isInteger(id) || id < 1) return "gone";
  const timeout = PROCESS_IDENTITY_POLICY_V1.readTimeoutMilliseconds;
  try {
    if (platform === "win32") {
      const run = spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", `$p = Get-CimInstance Win32_Process -Filter 'ProcessId=${id}'; if ($null -eq $p -or $null -eq $p.CreationDate) { 'gone' } else { ([DateTimeOffset]$p.CreationDate).ToUnixTimeMilliseconds() }`], {encoding: "utf8", windowsHide: true, timeout});
      if (run.status !== 0) return "unknown";
      const text = String(run.stdout).trim();
      if (text === "gone") return "gone";
      const value = Number(text);
      return Number.isFinite(value) && value > 0 ? value : "unknown";
    }
    const native = readDarwinProcessStartV1(id, platform);
    if (native !== undefined) return native;
    const run = spawnSync("ps", ["-p", String(id), "-o", POSIX_COLUMNS], {encoding: "utf8", timeout, env: {...process.env, LC_ALL: "C", TZ: "UTC0"}});
    if (run.error !== undefined || run.status === null) return "unknown";
    const row = String(run.stdout).split("\n").map(parsePosixProcessStartV1).find(value => value !== null);
    if (row !== undefined && row !== null) return row;
    return run.status === 1 && String(run.stderr).trim() === "" ? "gone" : "unknown";
  } catch {
    return "unknown";
  }
}

/** 🪪️ The identity of a live process now, `undefined` when it is gone or cannot be read. */
export function processIdentityOfV1(pid, read = readProcessStartV1, platform = process.platform) {
  const start = read(pid, platform);
  return typeof start === "number" ? {pid, startMs: start} : undefined;
}

/** 🧾️ A persisted holder record is not valid. */
export class ProcessIdentityRecordErrorV1 extends Error {
  constructor(where) {
    super(`${where}: a holder record needs pid and startMs (integers >= 1); a pid alone does not name a process / ein Halter-Eintrag braucht pid und startMs (ganze Zahlen >= 1), eine pid allein benennt keinen Prozess`);
    this.name = "ProcessIdentityRecordErrorV1";
  }
}

/** 🧾️ A schema-valid holder identity has a positive creation time. */
export function requireProcessIdentityV1(value, where) {
  if (value === null || typeof value !== "object" || !Number.isSafeInteger(value.pid) || value.pid < 1 || (!Number.isSafeInteger(value.startMs) || value.startMs < 1)) throw new ProcessIdentityRecordErrorV1(where);
  return {pid: value.pid, startMs: value.startMs};
}

/** 🧾️ The identity a transient record names, `undefined` when it names none. */
export function parseProcessIdentityV1(value) {
  if (value === null || typeof value !== "object" || !Number.isSafeInteger(value.pid) || value.pid < 1 || (value.startMs !== undefined && (!Number.isSafeInteger(value.startMs) || value.startMs < 0))) return undefined;
  return {pid: value.pid, startMs: value.startMs ?? 0};
}

/** ⚖️ The pure verdict of a recorded identity against one read of its pid. */
export function processIdentityVerdictV1(recorded, seen, toleranceMs = PROCESS_IDENTITY_POLICY_V1.toleranceMilliseconds) {
  const identity = parseProcessIdentityV1(recorded);
  if (identity === undefined) throw new ProcessIdentityRecordErrorV1("processIdentityVerdictV1");
  if (identity.startMs === 0) return "unknown";
  if (seen === "gone") return "gone";
  if (seen === "unknown") return "unknown";
  return Math.abs(seen - identity.startMs) <= toleranceMs ? "same" : "reused";
}

/** 🔍️ Whether the recorded holder is gone or replaced; an unreadable table never frees. */
export function processIdentityDeadV1(recorded, read = readProcessStartV1, platform = process.platform, toleranceMs) {
  const verdict = processIdentityVerdictV1(recorded, read(recorded.pid, platform), toleranceMs);
  return verdict === "gone" || verdict === "reused";
}

/** 🫀️ Whether a pid exists in the process table; for a process this caller spawned itself or a persisted pid without creation time.
 * @see ./🟦️.ts */
export function processPidExistsV1(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error?.code === "EPERM";
  }
}

/** 🫀️ Whether the holder a persisted record names by `pid` and an optional `startMs` still lives (twin of `processRecordAliveV1`). */
export function processRecordAliveV1(pid, startMs, world) {
  if (!Number.isSafeInteger(pid) || pid < 1) return false;
  const holder = {pid, startMs: Number.isSafeInteger(startMs) && startMs > 0 ? startMs : 0};
  return world === undefined ? processHolderAliveV1(holder) : observedHolderAliveV1(holder, world);
}

/** 🧟️ Whether a `ps` or `/proc` state names a process that has ended (twin of `endedProcessStateV1`). */
const endedProcessStateV1 = (state, platform) => platform !== "win32" && state !== undefined && (state.startsWith("Z") || (platform === "darwin" && state.startsWith("?") && state.includes("E")));

/** 👁️ Observes a pid of this host (twin of `observeProcessV1`). */
function observeProcessV1(pid, platform) {
  if (platform === "linux" && process.platform === "linux") {
    let state;
    try { const stat = readFileSync(`/proc/${pid}/stat`, "utf8"); state = stat.charAt(stat.lastIndexOf(")") + 2); } catch { state = undefined; }
    return {start: readProcessStartV1(pid, platform), state};
  }
  if (platform !== "darwin" || readDarwinProcessStartV1(pid, platform) !== undefined) return {start: readProcessStartV1(pid, platform)};
  const run = spawnSync("ps", ["-p", String(pid), "-o", "state="], {encoding: "utf8", timeout: PROCESS_IDENTITY_POLICY_V1.readTimeoutMilliseconds, env: {...process.env, LC_ALL: "C"}});
  return {start: readProcessStartV1(pid, platform), state: run.status === 0 ? String(run.stdout).trim() : undefined};
}

/** 🫀️ The verdict of one world on a recorded holder (twin of `observedHolderAliveV1`). */
function observedHolderAliveV1(holder, world) {
  if (holder.startMs === 0) return true;
  if (world.exists?.(holder.pid) === false) return false;
  const key = `${holder.pid}:${holder.startMs}`, now = world.now?.(), hit = aliveMemo.get(key);
  if (now !== undefined && hit !== undefined && now - hit < ALIVE_MEMO_MILLISECONDS) return true;
  const seen = world.observe?.(holder.pid) ?? {start: world.read?.(holder.pid) ?? "unknown", state: world.state?.(holder.pid)};
  const verdict = processIdentityVerdictV1(holder, seen.start), alive = !endedProcessStateV1(seen.state, world.platform) && verdict !== "gone" && verdict !== "reused";
  if (!alive) aliveMemo.delete(key);
  else if (now !== undefined) {
    if (aliveMemo.size > 512) aliveMemo.clear();
    aliveMemo.set(key, now);
  }
  return alive;
}

const aliveMemo = new Map();
const ALIVE_MEMO_MILLISECONDS = 2000;

/** 🫀️ Whether the holder named by a persisted record still lives (twin of `processHolderAliveV1`). */
export function processHolderAliveV1(holder, read = readProcessStartV1, platform = process.platform) {
  const identity = parseProcessIdentityV1(holder);
  if (identity === undefined) throw new ProcessIdentityRecordErrorV1("processHolderAliveV1");
  if (identity.startMs === 0) return true;
  if (read === readProcessStartV1) return observedHolderAliveV1(identity, {platform, exists: processPidExistsV1, now: Date.now, observe: id => observeProcessV1(id, platform)});
  return !processIdentityDeadV1(identity, read, platform);
}

/** 🪪️ The identity of the process `pid` now; throws when it is gone or unreadable. */
export function processIdentityForPidV1(pid) {
  if (pid === process.pid) return ownProcessIdentityV1();
  const found = processIdentityOfV1(pid);
  if (found === undefined) throw new ProcessIdentityRecordErrorV1(`process ${pid} is gone or unreadable`);
  return found;
}

let own;

/** 🪪️ The identity of this process for the records it writes. */
export function ownProcessIdentityV1() {
  if (own !== undefined && own.pid === process.pid) return own;
  const read = readProcessStartV1(process.pid);
  own = {pid: process.pid, startMs: typeof read === "number" ? read : Math.round(Date.now() - process.uptime() * 1000)};
  return own;
}

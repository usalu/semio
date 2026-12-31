import {processPidExistsV1,processPidLivenessV1} from "./🫀️pid-existence/🟦️.ts";
export {processPidExistsV1} from "./🫀️pid-existence/🟦️.ts";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {readWindowsProcessStartNativeV1} from "../🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type: "json"};

/** 📐️ The tolerances of a process identity.
 * @see ./🧬️schema/🔣️.json */
export const PROCESS_IDENTITY_POLICY_V1 = schema.definitions.Policy.const;

/** 🔖️ A process named by pid and creation time in milliseconds since the epoch as reported by the operating system. */
export type ProcessIdentityV1 = Readonly<{pid: number; startMs: number}>;

/** 👁️ A record observation whose zero birth indicates an unknown identity. */
export type ProcessIdentityObservationV1 = Readonly<{pid: number; startMs: number}>;

/** ⚖️ The verdict on a recorded identity: the same process, gone, another process with the reused pid, or not readable now. */
export type ProcessIdentityVerdictV1 = "same" | "gone" | "reused" | "unknown";

/** 👁️ What one read of a pid found: its creation time, that it does not exist, or that the table could not be read. */
export type ProcessStartReadV1 = number | "gone" | "unknown";

/** 🔌️ Replaces the operating system read in a test. */
export type ProcessStartReaderV1 = (pid: number, platform: NodeJS.Platform) => ProcessStartReadV1;

const POSIX_COLUMNS = "lstart=";

/** 🧮️ The creation time in ms of one `ps -o lstart=` text (`Wed Nov 25 17:25:10 2026`, read in UTC), `null` when it is not that shape. */
export function parsePosixProcessStartV1(text: string): number | null {
  const found = /^\s*[A-Za-z]{3}\s+([A-Za-z]{3})\s+(\d{1,2})\s+(\d{2}):(\d{2}):(\d{2})\s+(\d{4})\s*$/u.exec(text);
  if (found === null) return null;
  const month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].indexOf(found[1]!);
  return month < 0 ? null : Date.UTC(Number(found[6]), month, Number(found[2]), Number(found[3]), Number(found[4]), Number(found[5]));
}

/** 🕰️ Converts the kernel timeval to the same epoch-millisecond identity as native Rust. */
export function darwinTimevalMillisecondsV1(seconds:bigint,microseconds:bigint):number|undefined{
 if(seconds<=0n||microseconds<0n||microseconds>=1000000n)return undefined;
 const result=seconds*1000n+microseconds/1000n;return result<=BigInt(Number.MAX_SAFE_INTEGER)?Number(result):undefined;
}

let darwinBootInfo:(()=>number|undefined)|null|undefined;
/** 🥾️ Reads macOS kern.boottime with the same timeval precision as the native grant owner. */
export function readDarwinBootTimeV1(platform:NodeJS.Platform=process.platform):number|undefined{
 if(platform!=="darwin"||process.platform!=="darwin"||!process.versions.bun)return undefined;
 if(darwinBootInfo===undefined){
  try{
   const {dlopen,FFIType,ptr}=createRequire(import.meta.url)("bun:ffi");
   const lib=dlopen("/usr/lib/libSystem.B.dylib",{sysctlbyname:{args:[FFIType.ptr,FFIType.ptr,FFIType.ptr,FFIType.ptr,FFIType.u64],returns:FFIType.i32}});
   darwinBootInfo=()=>{const name=Buffer.from("kern.boottime\0"),value=new Uint8Array(16),size=new BigUint64Array([16n]);if(lib.symbols.sysctlbyname(ptr(name),ptr(value),ptr(size),null,0n)!==0||size[0]!==16n)return undefined;const view=new DataView(value.buffer);return darwinTimevalMillisecondsV1(view.getBigInt64(0,true),BigInt(view.getInt32(8,true)));};
  }catch{darwinBootInfo=null;}
 }
 try{return darwinBootInfo?.();}catch{return undefined;}
}

let darwinBootSessionInfo:(()=>string|undefined)|null|undefined;
/** 🆔️ The identity of the running boot session, `undefined` where none is readable (Windows, macOS without Bun): equal between the processes of one boot, different after every reboot, unmoved by the wall clock.
 * @see ./🧬️schema/🔣️.json `BootSession` */
export function readBootSessionV1(platform:NodeJS.Platform=process.platform):string|undefined{
 if(platform!==process.platform)return undefined;
 const identity=(text:string|undefined):string|undefined=>{const value=text?.trim().toLowerCase();return value!==undefined&&new RegExp(schema.definitions.BootSession.pattern,"u").test(value)?value:undefined;};
 try{
  if(platform==="linux")return identity(readFileSync("/proc/sys/kernel/random/boot_id","utf8"));
  if(platform!=="darwin"||!process.versions.bun)return undefined;
  if(darwinBootSessionInfo===undefined){
   try{
    const {dlopen,FFIType,ptr}=createRequire(import.meta.url)("bun:ffi");
    const lib=dlopen("/usr/lib/libSystem.B.dylib",{sysctlbyname:{args:[FFIType.ptr,FFIType.ptr,FFIType.ptr,FFIType.ptr,FFIType.u64],returns:FFIType.i32}});
    darwinBootSessionInfo=()=>{const name=Buffer.from("kern.bootsessionuuid\0"),value=new Uint8Array(64),size=new BigUint64Array([64n]);if(lib.symbols.sysctlbyname(ptr(name),ptr(value),ptr(size),null,0n)!==0||size[0]!<1n||size[0]!>64n)return undefined;return Buffer.from(value.subarray(0,Number(size[0])-1)).toString("ascii");};
   }catch{darwinBootSessionInfo=null;}
  }
  return identity(darwinBootSessionInfo?.());
 }catch{return undefined;}
}

let darwinProcessInfo: ((pid: number) => number | undefined) | null | undefined;
/** 🍎️ The creation time of a live process read from the kernel in microseconds of work (`proc_pidinfo(PROC_PIDTBSDINFO)` through the runtime's FFI, with millisecond precision), `undefined` when this is not macOS under Bun or the kernel does not name the process (another user's, gone): the caller then asks the process table. A spawned `ps` is a process launch that a busy host can hold for seconds, and the unit cache pays one in every unit before it starts.
 * @see https://developer.apple.com/documentation/kernel/proc_bsdinfo */
export function readDarwinProcessStartV1(pid: number, platform: NodeJS.Platform = process.platform): number | undefined {
  if (platform !== "darwin" || process.platform !== "darwin" || !process.versions.bun) return undefined;
  if (darwinProcessInfo === undefined) {
    try {
      const {dlopen, FFIType, ptr} = createRequire(import.meta.url)("bun:ffi");
      const lib = dlopen("libproc.dylib", {proc_pidinfo: {args: [FFIType.i32, FFIType.i32, FFIType.u64, FFIType.ptr, FFIType.i32], returns: FFIType.i32}});
      darwinProcessInfo = (target: number): number | undefined => {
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

/** 🕰️ Reads the creation time of one process from the operating system: Windows asks `Win32_Process.CreationDate` (the creation FILETIME), macOS and Linux ask `ps -o lstart=` with the C locale in UTC.
 * @see https://learn.microsoft.com/windows/win32/cimwin32prov/win32-process */
export function readProcessStartV1(pid: number, platform: NodeJS.Platform = process.platform): ProcessStartReadV1 {
  const id = Math.trunc(pid);
  if (!Number.isInteger(id) || id < 1) return "gone";
  const timeout = PROCESS_IDENTITY_POLICY_V1.readTimeoutMilliseconds;
  try {
    if (platform === "win32") {
      const native = readWindowsProcessStartNativeV1(id);
      if (native !== undefined) return native;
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
export function processIdentityOfV1(pid: number, read: ProcessStartReaderV1 = readProcessStartV1, platform: NodeJS.Platform = process.platform): ProcessIdentityV1 | undefined {
  const start = read(pid, platform);
  return typeof start === "number" ? {pid, startMs: start} : undefined;
}

/** 🧾️ A persisted record of a holder is not valid: the process has no creation time (a pid alone never names a process). */
export class ProcessIdentityRecordErrorV1 extends Error {
  constructor(where: string) {
    super(`${where}: a holder record needs pid and startMs (integers >= 1); a pid alone does not name a process / ein Halter-Eintrag braucht pid und startMs (ganze Zahlen >= 1), eine pid allein benennt keinen Prozess`);
    this.name = "ProcessIdentityRecordErrorV1";
  }
}

/** 🧾️ A schema-valid holder identity has a positive creation time. */
export function requireProcessIdentityV1(value: unknown, where: string): ProcessIdentityV1 {
  const row = value as {pid?: unknown; startMs?: unknown} | null | undefined;
  if (row === null || typeof row !== "object" || !Number.isSafeInteger(row.pid) || (row.pid as number) < 1 || !Number.isSafeInteger(row.startMs) || (row.startMs as number) < 1) throw new ProcessIdentityRecordErrorV1(where);
  return {pid: row.pid as number, startMs: row.startMs as number};
}

/** 🧾️ An incomplete observation retains an unknown birth for conservative liveness. */
export function parseProcessIdentityV1(value: unknown): ProcessIdentityObservationV1 | undefined {
  const row = value as {pid?: unknown; startMs?: unknown} | null | undefined;
  if (row === null || typeof row !== "object" || !Number.isSafeInteger(row.pid) || (row.pid as number) < 1 || (row.startMs !== undefined && (!Number.isSafeInteger(row.startMs) || (row.startMs as number) < 0))) return undefined;
  return {pid: row.pid as number, startMs: (row.startMs as number | undefined) ?? 0};
}

/** ⚖️ The pure verdict of a recorded identity against what one read of its pid found: a pid that exists with a creation time further than the tolerance from the recorded one is another process (a reused pid) and its holder is dead. A record without a creation time has an unknown verdict.
 * @see ./🧪️tests/🟦️.ts */
export function processIdentityVerdictV1(recorded: Readonly<{pid: number; startMs: number}>, seen: ProcessStartReadV1, toleranceMs: number = PROCESS_IDENTITY_POLICY_V1.toleranceMilliseconds): ProcessIdentityVerdictV1 {
  const identity = parseProcessIdentityV1(recorded);
  if (identity === undefined) throw new ProcessIdentityRecordErrorV1("processIdentityVerdictV1");
  if (identity.startMs === 0) return "unknown";
  if (seen === "gone") return "gone";
  if (seen === "unknown") return "unknown";
  return Math.abs(seen - identity.startMs) <= toleranceMs ? "same" : "reused";
}

/** 🔍️ Whether the holder named by `recorded` is dead for the purpose of freeing its resource: gone or another process now; an unreadable table never frees. */
export function processIdentityDeadV1(recorded: Readonly<{pid: number; startMs: number}>, read: ProcessStartReaderV1 = readProcessStartV1, platform: NodeJS.Platform = process.platform, toleranceMs?: number): boolean {
  const verdict = processIdentityVerdictV1(recorded, read(recorded.pid, platform), toleranceMs);
  return verdict === "gone" || verdict === "reused";
}

/** 📌️ The identity a process spawned by `spawnedMs` has, pinned from its first observation: the table row of `pid` whose creation time lies between the tolerance before the spawn and `spawnGraceMilliseconds` after it (the clock is read before the operating system creates the process, and a loaded machine creates it late), `undefined` when the row is outside that window and so cannot be the process that was spawned. */
export function pinSpawnedProcessV1(spawned: Readonly<{pid: number; spawnedMs: number}>, rowStartMs: number | undefined, policy: Readonly<{toleranceMilliseconds: number; spawnGraceMilliseconds: number}> = PROCESS_IDENTITY_POLICY_V1): ProcessIdentityV1 | undefined {
  if (rowStartMs === undefined || !Number.isFinite(rowStartMs)) return undefined;
  return rowStartMs >= spawned.spawnedMs - policy.toleranceMilliseconds && rowStartMs <= spawned.spawnedMs + policy.spawnGraceMilliseconds ? {pid: spawned.pid, startMs: Math.round(rowStartMs)} : undefined;
}

/** 🫀️ Whether the holder named by a persisted record still lives: its pid exists and the process now at the pid was created within the tolerance of the recorded `startMs`; a pid reused by another process is dead, an unreadable table counts as alive (never frees a resource). A missing creation time remains unknown and cannot release the holder. */
export function processHolderAliveV1(holder: Readonly<{pid: number; startMs: number}>, read: ProcessStartReaderV1 = readProcessStartV1, platform: NodeJS.Platform = process.platform): boolean {
  const identity = parseProcessIdentityV1(holder);
  if (identity === undefined) throw new ProcessIdentityRecordErrorV1("processHolderAliveV1");
  if (identity.startMs === 0) return true;
  if (read === readProcessStartV1) return observedHolderAliveV1(identity, {platform, exists: processPidExistsV1, now: Date.now, observe: id => observeProcessV1(id, platform)});
  return !processIdentityDeadV1(identity, read, platform);
}

/** 🫀️ Whether the holder a persisted record names by `pid` and an optional `startMs` still lives: an unavailable creation time remains conservatively live, a pid that is not a positive integer is dead, never an error. A process that only waits to be reaped (a zombie) holds nothing and is dead. The form for readers of records that may predate `startMs` (live daemons keep writing the old shape until their restart).
 * @see ./🧪️tests/🧟️zombie-grant/🟦️.ts */
export function processRecordAliveV1(pid: unknown, startMs?: unknown, world?: ProcessLivenessWorldV1): boolean {
  if (!Number.isSafeInteger(pid) || (pid as number) < 1) return false;
  const holder = {pid: pid as number, startMs: Number.isSafeInteger(startMs) && (startMs as number) > 0 ? (startMs as number) : 0};
  return world === undefined ? processHolderAliveV1(holder) : observedHolderAliveV1(holder, world);
}

const aliveMemo = new Map<string, number>();
const ALIVE_MEMO_MILLISECONDS = 2000;

/** 👁️ One observation of a pid: its creation time and, where the operating system names one, its process state. */
export type ProcessObservationV1 = Readonly<{start: ProcessStartReadV1; state?: string}>;

/** 🌍️ What a liveness question reads from its host: the whole observation at once (`observe`) or the creation time and the state apart; a world without `now` caches nothing. */
export type ProcessLivenessWorldV1 = Readonly<{platform: NodeJS.Platform; exists?: (pid: number) => boolean; now?: () => number; observe?: (pid: number) => ProcessObservationV1; read?: (pid: number) => ProcessStartReadV1; state?: (pid: number) => string | undefined}>;

/** 🧟️ Whether a `ps` or `/proc` state names a process that has ended: `Z`, and on macOS also the unnamed state of an exiting one. */
const endedProcessStateV1 = (state: string | undefined, platform: NodeJS.Platform): boolean => platform !== "win32" && state !== undefined && (state.startsWith("Z") || (platform === "darwin" && state.startsWith("?") && state.includes("E")));

/** 👁️ Observes a pid of this host; macOS asks the process table for the state only when the kernel does not name a live process. */
function observeProcessV1(pid: number, platform: NodeJS.Platform): ProcessObservationV1 {
  if (platform === "linux" && process.platform === "linux") {
    let state: string | undefined;
    try { const stat = readFileSync(`/proc/${pid}/stat`, "utf8"); state = stat.charAt(stat.lastIndexOf(")") + 2); } catch { state = undefined; }
    return {start: readProcessStartV1(pid, platform), state};
  }
  if (platform !== "darwin" || readDarwinProcessStartV1(pid, platform) !== undefined) return {start: readProcessStartV1(pid, platform)};
  const run = spawnSync("ps", ["-p", String(pid), "-o", "state="], {encoding: "utf8", timeout: PROCESS_IDENTITY_POLICY_V1.readTimeoutMilliseconds, env: {...process.env, LC_ALL: "C"}});
  return {start: readProcessStartV1(pid, platform), state: run.status === 0 ? String(run.stdout).trim() : undefined};
}

/** 🫀️ The verdict of one world on a recorded holder; only a live verdict is remembered, for the memo window. */
function observedHolderAliveV1(holder: Readonly<{pid: number; startMs: number}>, world: ProcessLivenessWorldV1): boolean {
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

/** 🪪️ The identity of the process `pid` now, for a holder record written on behalf of that process (this one or a spawned child): this process answers from its cached identity, any other is read from the process table; throws when it is gone or unreadable. */
export function processIdentityForPidV1(pid: number): ProcessIdentityV1 {
  if (pid === process.pid) return ownProcessIdentityV1();
  const found = processIdentityOfV1(pid);
  if (found === undefined) throw new ProcessIdentityRecordErrorV1(`process ${pid} is gone or unreadable`);
  return found;
}

let own: ProcessIdentityV1 | undefined;

/** 🪪️ The identity of this process for the records it writes: the creation time the operating system reports, else the instant this runtime started (`process.uptime()`), read once. */
export function ownProcessIdentityV1(): ProcessIdentityV1 {
  if (own !== undefined && own.pid === process.pid) return own;
  const read = readProcessStartV1(process.pid);
  const startMs = typeof read === "number" ? read : Math.round(Date.now() - process.uptime() * 1000);
  own = {pid: process.pid, startMs};
  return own;
}

/** 🪦️ Whether the process at `pid` has certainly ended: the table has no such pid, or the process only waits to be reaped (on macOS also the unnamed state of an exiting one). A probe that cannot tell is no end. A pid is an identity only for its own parent before the reap; every other caller compares the creation time as well. */
export function processPidEndedV1(pid: number, platform: NodeJS.Platform = process.platform): boolean {
  const liveness = processPidLivenessV1(pid);
  if (liveness !== "present") return liveness === "absent";
  if (platform === "win32") return false;
  if (platform === "linux") { try { return /\) Z [^)]*$/u.test(readFileSync(`/proc/${pid}/stat`, "utf8")); } catch { return false; } }
  if (platform === "darwin" && readDarwinProcessStartV1(pid, platform) !== undefined) return false;
  const run = spawnSync("ps", ["-p", String(pid), "-o", "state="], {encoding: "utf8", timeout: PROCESS_IDENTITY_POLICY_V1.readTimeoutMilliseconds, env: {...process.env, LC_ALL: "C"}});
  const state = run.status === 0 ? String(run.stdout).trim() : "";
  return state.startsWith("Z") || (platform === "darwin" && state.startsWith("?") && state.includes("E"));
}

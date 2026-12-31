/** 🧮️ The creation time in ms of one `ps -o lstart=` text, `null` when it is not that shape. */
/** 🕰️ Converts the kernel timeval to the same epoch-millisecond identity as native Rust (twin of `darwinTimevalMillisecondsV1`). */
export function darwinTimevalMillisecondsV1(seconds: bigint, microseconds: bigint): number | undefined;
export function parsePosixProcessStartV1(text: string): number | null;
/** 🍎️ The creation time of a live process read from the kernel in microseconds of work (`proc_pidinfo(PROC_PIDTBSDINFO)` through the runtime's FFI, whole seconds like `ps -o lstart=`), `undefined` when this is not macOS under Bun or the kernel does not name the process (another user's, gone): the caller then asks the process table. A spawned `ps` is a process launch that a busy host can hold for seconds, and the unit cache pays one in every unit before it starts.
 * @see https://developer.apple.com/documentation/kernel/proc_bsdinfo */
export function readDarwinProcessStartV1(pid: any, platform?: NodeJS.Platform): any;
/** 🕰️ Reads the creation time of one process from the operating system (plain-JavaScript twin of `readProcessStartV1`). */
export function readProcessStartV1(pid: any, platform?: NodeJS.Platform): any;
/** 🪪️ The identity of a live process now, `undefined` when it is gone or cannot be read. */
export function processIdentityOfV1(pid: any, read?: typeof readProcessStartV1, platform?: NodeJS.Platform): {
    pid: any;
    startMs: number;
};
/** 🧾️ A schema-valid holder identity has a positive creation time. */
export function requireProcessIdentityV1(value: any, where: any): {
    pid: any;
    startMs: any;
};
/** 🧾️ The identity a transient record names, `undefined` when it names none. */
export function parseProcessIdentityV1(value: any): {
    pid: number;
    startMs: number;
} | undefined;
/** ⚖️ The pure verdict of a recorded identity against one read of its pid. */
export function processIdentityVerdictV1(recorded: any, seen: any, toleranceMs?: number): "same" | "gone" | "unknown" | "reused";
/** 🔍️ Whether the recorded holder is gone or replaced; an unreadable table never frees. */
export function processIdentityDeadV1(recorded: any, read?: typeof readProcessStartV1, platform?: NodeJS.Platform, toleranceMs?: number): boolean;
/** 🫀️ Whether a pid exists in the process table; for a process this caller spawned itself or a persisted pid without creation time.
 * @see ./🟦️.ts */
export function processPidExistsV1(pid: any): boolean;
/** 🫀️ Whether the holder a persisted record names by `pid` and an optional `startMs` still lives (twin of `processRecordAliveV1`). */
export function processRecordAliveV1(pid: any, startMs: any, world?: import("./🟦️.ts").ProcessLivenessWorldV1): boolean;
/** 🫀️ Whether the holder named by a persisted record still lives (twin of `processHolderAliveV1`). */
export function processHolderAliveV1(holder: any, read?: typeof readProcessStartV1, platform?: NodeJS.Platform): boolean;
/** 🪪️ The identity of the process `pid` now; throws when it is gone or unreadable. */
export function processIdentityForPidV1(pid: any): any;
/** 🪪️ The identity of this process for the records it writes. */
export function ownProcessIdentityV1(): any;
/** 📐️ The tolerances of a process identity; the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const PROCESS_IDENTITY_POLICY_V1: Readonly<{
    version: number;
    toleranceMilliseconds: number;
    spawnGraceMilliseconds: number;
    readTimeoutMilliseconds: number;
}>;
/** 🧾️ A persisted holder record is not valid. */
export class ProcessIdentityRecordErrorV1 extends Error {
    constructor(where: any);
}

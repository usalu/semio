/** 🕰️ Reads precise native birth data, or unknown. */
export function readCleanupProcessStartV1(pid: number, platform?: NodeJS.Platform): number | "gone" | "unknown";
/** 🌳️ Reads the parent table of the operating system as pid-to-parent pairs. */
export function readProcessTableV1(platform?: NodeJS.Platform, run?: typeof spawnSync): number[][];
/** 🧬️ Collects every transitive descendant of one root from a parent table. */
export function descendantsOfV1(root: any, table: any): Set<any>;
/** 👁️ Records verified birth identities of descendants. */
export function watchDescendantsV1(root?: number, intervalMilliseconds?: number, read?: typeof readProcessTableV1, readStart?: ProcessStartReaderV1): { seen: Map<number, ProcessIdentityV1>; sample: () => void; stop: () => void };
/** 🪪️ Returns only descendants with matching birth identities. */
export function liveDescendantsV1(seen: Map<number, ProcessIdentityV1>, readStart?: ProcessStartReaderV1, platform?: NodeJS.Platform): number[];
/** 🔪️ Cancels verified descendants. */
export function cancelDescendantsV1(seen: Map<number, ProcessIdentityV1>, graceMilliseconds?: number, readStart?: ProcessStartReaderV1, platform?: NodeJS.Platform, end?: (pid: number, signal: string) => void): Promise<number[]>;
/** 🚨️ Never swallows a failed owner task: prints task, child status and signal, the thrown error with its causes, and cancels descendants that outlive the task. */
export function surfaceOwnerFailureV1(context: any, { result, error, watcher, grace }: {
    result: any;
    error: any;
    watcher: any;
    grace: any;
}): Promise<void>;
import { spawnSync } from "node:child_process";
import type { ProcessIdentityV1, ProcessStartReaderV1 } from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

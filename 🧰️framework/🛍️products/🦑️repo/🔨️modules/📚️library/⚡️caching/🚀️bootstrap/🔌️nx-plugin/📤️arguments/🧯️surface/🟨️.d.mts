/** 🌳️ Reads the parent table of the operating system as pid-to-parent pairs. */
export function readProcessTableV1(platform?: NodeJS.Platform, run?: typeof spawnSync): number[][];
/** 🧬️ Collects every transitive descendant of one root from a parent table. */
export function descendantsOfV1(root: any, table: any): Set<any>;
/** 👁️ Remembers every descendant of this task while it runs, because an orphan is reparented and no longer reaches its task through the parent table. */
export function watchDescendantsV1(root?: number, intervalMilliseconds?: number, read?: typeof readProcessTableV1): {
    seen: Set<any>;
    sample: () => void;
    stop: () => void;
};
/** 🔪️ Cancels the live ones of the remembered descendants, then force-ends the rest, and returns those still alive. */
export function cancelDescendantsV1(seen: any, graceMilliseconds?: number, exists?: typeof processPidExistsV1, platform?: NodeJS.Platform, run?: typeof spawnSync): Promise<any[]>;
/** 🚨️ Never swallows a failed owner task: prints task, child status and signal, the thrown error with its causes, and cancels descendants that outlive the task. */
export function surfaceOwnerFailureV1(context: any, { result, error, watcher, grace }: {
    result: any;
    error: any;
    watcher: any;
    grace: any;
}): Promise<void>;
import { spawnSync } from "node:child_process";
import { processPidExistsV1 } from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

import { lstatSync, readdirSync } from "node:fs";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { readRunOwnerV1, removableRunEntriesV1, runOwnerStateV1, warmRunNameV1, type RunOwnerStateV1 } from "../../🏃️run-owner/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import type { StorageRetireOutcomeV1 } from "../🟦️.ts";

const minimumAgeMilliseconds = schema.definitions.Policy.const.staleRunMinimumAgeMilliseconds;

/** 🔭️ What the gate knows of one run directory below `components/runs`: its name, the milliseconds since anything below it was written and the state its owner record gives it. */
export type StaleRunFactV1 = Readonly<{ name: string; ageMs: number; state: RunOwnerStateV1 }>;

/** ✂️ What retiring does to one stale run: `trim` a proven ended or dead run to its report folder and owner record. */
export type StaleRunActionV1 = Readonly<{ name: string; action: "trim" }>;

/** 🧹️ Decides which run directories are stale under storage pressure: a name that is no warm run stays, the current generation stays, a live or unknown owner stays whatever its age, a directory written within the declared age stays; a proven ended or dead run is trimmed to its report. Pure and language-agnostic.
 * @see ../🧬️schema/🔣️.json */
export function staleRunActionsV1(facts: readonly StaleRunFactV1[], current: ReadonlySet<string>, minimumAgeMs: number = minimumAgeMilliseconds): readonly StaleRunActionV1[] {
  return Object.freeze([...facts].sort((left, right) => (left.name < right.name ? -1 : left.name > right.name ? 1 : 0))
    .filter((row) => warmRunNameV1(row.name) && !current.has(row.name) && row.state === "settled" && row.ageMs >= minimumAgeMs)
    .map((row) => Object.freeze({ name: row.name, action: "trim" as const })));
}

function newestWriteMs(path: string): number {
  const modified = (entry: string): number => { try { return lstatSync(entry).mtimeMs; } catch { return 0; } };
  const names = (entry: string): string[] => { try { return readdirSync(entry); } catch { return []; } };
  let newest = modified(path);
  for (const name of names(path)) { const child = join(path, name); newest = Math.max(newest, modified(child)); for (const leaf of names(child)) newest = Math.max(newest, modified(join(child, leaf))); }
  return newest;
}

function treeBytes(path: string): number {
  try {
    const info = lstatSync(path);
    return info.isDirectory() ? readdirSync(path).reduce((sum, name) => sum + treeBytes(join(path, name)), 0) : info.blocks * 512;
  } catch { return 0; }
}

const factOf = (runs: string, name: string, nowMs: number): StaleRunFactV1 => ({ name, ageMs: Math.max(0, nowMs - newestWriteMs(join(runs, name))), state: runOwnerStateV1(readRunOwnerV1(join(runs, name))) });

/** 🧹️ Retires the stale warm runs below `runs` (`<cache>/runs`) except the `current` generations, trimming proven ended or dead runs to their report while preserving unknown owners; a run whose state or last write changed since it was read stays, so a run that starts or writes meanwhile is never touched. Cancellable between runs; returns the runs handled and the bytes they held.
 * @see ../🧬️schema/🔣️.json */
export async function retireStaleRunsV1(runs: string, current: readonly string[], nowMs: number = Date.now(), signal?: AbortSignal): Promise<StorageRetireOutcomeV1> {
  signal?.throwIfAborted();
  let names: string[];
  try { names = readdirSync(runs); } catch { return { runs: 0, freedBytes: 0 }; }
  const facts = names.map((name) => factOf(runs, name, nowMs));
  let handled = 0, freedBytes = 0;
  for (const { name } of staleRunActionsV1(facts, new Set(current))) {
    signal?.throwIfAborted();
    const before = facts.find((row) => row.name === name)!, now = factOf(runs, name, nowMs);
    if (now.state !== before.state || now.state === "live" || Math.abs(now.ageMs - before.ageMs) >= 1) continue;
    const path = join(runs, name), targets = removableRunEntriesV1(path).map((entry) => join(path, entry));
    if (targets.length === 0) continue;
    for (const target of targets) { freedBytes += treeBytes(target); await rm(target, { recursive: true, force: true, maxRetries: 3 }); }
    handled++;
  }
  return Object.freeze({ runs: handled, freedBytes });
}

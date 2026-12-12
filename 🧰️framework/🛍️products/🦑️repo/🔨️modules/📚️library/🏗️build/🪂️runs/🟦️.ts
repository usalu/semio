import {closeSync, openSync, readFileSync, readSync, renameSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readProcessStartV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {runsDirectoryV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import type {DetachedProgressV1} from "./📶️progress/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type DetachedOwnerV1 = Readonly<{agent:string; session:string}>;
export type DetachedRunRecordV1 = Readonly<{
 version:1; id:string; owner:DetachedOwnerV1; command:"run"|"capacity run"; startedAtMs:number;
 state:"starting"|"running"|"finished"|"cancelled"|"lost"; pid:number|null; processStartMs:number|null;
 finishedAtMs:number|null; exitCode:number|null;
}>;
export type DetachedRunProgressRowV1 = DetachedProgressV1 & Readonly<{atMs:number}>;

let recordContract: ReturnType<typeof compileJsonSchemaSubset> | undefined;
const idPattern = new RegExp(schema.definitions.Id.pattern, "u");

export const isDetachedRunIdV1 = (id: string): boolean => idPattern.test(id);
export const DETACHED_START_TIMEOUT_MS_V1 = 30_000;
export const detachedRunsDirectoryV1 = (root: string): string => join(runsDirectoryV1(root), "detached");
export const detachedRunFilesV1 = (directory: string) => ({
 directory, record:join(directory,"run.json"), log:join(directory,"output.log"),
 progress:join(directory,"progress.jsonl"), cancel:join(directory,"cancel"),
});

/** 📋️ Reads the portable status record against the same schema as the fixture oracle. */
export function readDetachedRunValueV1(value: unknown): DetachedRunRecordV1 | undefined {
 recordContract ??= compileJsonSchemaSubset(schema);
 if (recordContract.validate(value).length === 0) return value as DetachedRunRecordV1;
}

export function writeDetachedRunRecordV1(file: string, record: DetachedRunRecordV1): void {
 const pending = file+"."+process.pid+".tmp";
 writeFileSync(pending, JSON.stringify(record)+"\n", {mode:0o600});
 renameSync(pending, file);
}

export function readDetachedRunRecordV1(file: string): DetachedRunRecordV1 | undefined {
 try { return readDetachedRunValueV1(JSON.parse(readFileSync(file,"utf8"))); } catch {}
}

/** 🔐️ Authorizes cancellation only for a matching agent and session, or explicit force. */
export function canCancelDetachedRunV1(owner: DetachedOwnerV1, actor: DetachedOwnerV1, force: boolean): boolean {
 return force || (owner.agent === actor.agent && owner.session === actor.session);
}

/** 🔭️ Rechecks the record after loss detection to allow a concurrent terminal write to win. */
export function projectDetachedRunV1(record: DetachedRunRecordV1, file: string): DetachedRunRecordV1 {
 if (record.exitCode !== null) return record;
 const seen = record.pid === null ? null : readProcessStartV1(record.pid);
 const lost = seen === null ? Date.now()-record.startedAtMs >= DETACHED_START_TIMEOUT_MS_V1
  : seen === "gone" || typeof seen === "number" && record.processStartMs !== null && seen !== record.processStartMs;
 if (!lost) return record;
 const latest = readDetachedRunRecordV1(file);
 if (latest?.id === record.id && (latest.exitCode !== null || latest.pid !== record.pid)) return latest;
 return {...record, state:"lost", exitCode:1};
}

/** 📖️ Reads a bounded chunk from a growing byte stream, preserving incomplete UTF-8 and unfinished lines. */
export function detachedRunLinesV1(file: string, delimiter: RegExp = /\n/u) {
 let offset = 0, pending = "";
 const bytes = Buffer.allocUnsafe(64*1024);
 const decoder = new TextDecoder();
 return (consume: (line: string) => void, end = false, chunks = 16): void => {
  const fd = openSync(file, "r");
  try {
   for (let count = 0; count < chunks; count++) {
    const size = readSync(fd, bytes, 0, bytes.length, offset);
    offset += size;
    const complete = end && size === 0;
    const lines = (pending+decoder.decode(bytes.subarray(0,size),{stream:!complete})).split(delimiter);
    pending = lines.pop()!.slice(-4096);
    for (const line of lines) if (line) consume(line);
    if (complete && pending) { consume(pending); pending = ""; }
    if (size === 0 || !end && size < bytes.length) break;
   }
  } finally { closeSync(fd); }
 };
}

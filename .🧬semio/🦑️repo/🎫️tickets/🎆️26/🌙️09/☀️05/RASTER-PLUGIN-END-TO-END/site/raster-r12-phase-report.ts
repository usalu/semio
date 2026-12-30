/** 🧮️ Compare bounded phase records from the pinned R12 acceptance artifact. */
import { open } from "node:fs/promises";
import { RASTER_LARGE_PHASES_V1 } from "./raster-r12-phases.ts";
const receipt = "0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9";
const limit = 2 * 1024 * 1024;
const intervals = {
  fixturePreparationMs: ["baselineRevision", "largeFixtureReady"],
  firstImportVisibleMs: ["resizeApproved", "firstImageVisible"],
  firstRevisionWaitMs: ["firstImageVisible", "firstRevision"],
  secondImportVisibleMs: ["secondFileGiven", "secondImageVisible"],
  secondRevisionWaitMs: ["secondImageVisible", "secondRevision"],
  initialExportMs: ["initialExportStart", "initialExportDone"],
  actionDispatchMs: ["actionStart", "actionDispatched"],
  actionVisibleMs: ["actionStart", "editVisible"],
  editRevisionWaitMs: ["editVisible", "editRevision"],
  editExportMs: ["editExportStart", "editExportDone"],
  undoVisibleMs: ["undoStart", "undoVisible"],
  undoExportMs: ["undoExportStart", "undoExportDone"],
  redoVisibleMs: ["redoStart", "redoVisible"],
  redoExportMs: ["redoExportStart", "redoExportDone"],
  reloadCommitMs: ["reloadStart", "reloadCommit"],
  shellMountMs: ["reloadCommit", "shellMounted"],
  restoreMs: ["shellMounted", "restored"],
  reopenExportMs: ["reopenExportStart", "reopenExportDone"],
} as const;
type Intervals = Record<keyof typeof intervals, number>;
export function compareRasterR12LogV1(log: string) {
  if (Buffer.byteLength(log) > limit) throw new Error("Raw log exceeds 2 MiB");
  const lines = log.split(/\r?\n/u);
  const identities = lines.filter((line) => line.startsWith("RASTER_R12_IDENTITY_V1 "));
  const records = lines.filter((line) => line.startsWith("RASTER_PHASE_V1 "));
  if (identities.length !== 2 || records.length !== 2) throw new Error("Expected exactly two identities and two phase records");
  for (const line of identities) {
    if (line.length > 4096 || JSON.parse(line.slice("RASTER_R12_IDENTITY_V1 ".length)).receiptSha256 !== receipt) throw new Error("Artifact identity mismatch");
  }
  const rows = new Map<string, Intervals>();
  for (const line of records) {
    if (line.length > 4096) throw new Error("Phase record exceeds 4 KiB");
    const record = JSON.parse(line.slice("RASTER_PHASE_V1 ".length));
    if (record.version !== 1 || record.complete !== true || !["Flatten Image", "Merge Down"].includes(record.command) || rows.has(record.command) || !Array.isArray(record.marks) || record.marks.length !== RASTER_LARGE_PHASES_V1.length) throw new Error("Invalid phase record");
    const marks = new Map<string, number>();
    let last = -1;
    for (let i = 0; i < RASTER_LARGE_PHASES_V1.length; i++) {
      const entry = record.marks[i];
      if (!Array.isArray(entry) || entry.length !== 2 || entry[0] !== RASTER_LARGE_PHASES_V1[i] || typeof entry[1] !== "number" || !Number.isFinite(entry[1]) || entry[1] < last) throw new Error("Invalid phase marks");
      last = entry[1];
      marks.set(entry[0], entry[1]);
    }
    rows.set(record.command, Object.fromEntries(Object.entries(intervals).map(([name, [start, end]]) => [name, Math.round((marks.get(end)! - marks.get(start)!) * 100) / 100])) as Intervals);
  }
  const flatten = rows.get("Flatten Image")!;
  const merge = rows.get("Merge Down")!;
  const difference = Object.fromEntries(Object.keys(intervals).map((name) => [name, Math.round((merge[name as keyof Intervals] - flatten[name as keyof Intervals]) * 100) / 100])) as Intervals;
  return { version: 1, receiptSha256: receipt, flatten, merge, difference };
}
if (import.meta.main) {
  const path = process.argv[2];
  if (!path || process.argv.length !== 3) throw new Error("Usage: raster-r12-phase-report.ts RAW_LOG");
  const file = await open(path, "r");
  try {
    const info = await file.stat();
    if (info.size > limit) throw new Error("Raw log exceeds 2 MiB");
    const buffer = Buffer.alloc(limit + 1);
    const { bytesRead } = await file.read(buffer, 0, buffer.length, 0);
    if (bytesRead > limit) throw new Error("Raw log exceeds 2 MiB");
    const line = "RASTER_PHASE_COMPARISON_V1 " + JSON.stringify(compareRasterR12LogV1(buffer.subarray(0, bytesRead).toString("utf8")));
    if (Buffer.byteLength(line) > 4096) throw new Error("Comparison exceeds 4 KiB");
    console.log(line);
  } finally { await file.close(); }
}

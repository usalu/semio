/** ⏱️ Bounded wall-clock marks for the ticket-only R12 large-edit comparison. */
export const RASTER_LARGE_PHASES_V1 = [
  "begin", "emptyReady", "baselineRevision", "largeFixtureReady", "firstFileGiven", "resizeApproved", "firstImageVisible", "firstRevision", "secondFixtureReady", "secondFileGiven", "secondImageVisible", "secondRevision", "initialExportStart", "initialExportDone", "actionStart", "actionDispatched", "editVisible", "editRevision", "editExportStart", "editExportDone", "editCompared", "undoStart", "undoVisible", "undoExportStart", "undoExportDone", "redoStart", "redoVisible", "redoExportStart", "redoExportDone", "reloadStart", "reloadCommit", "shellMounted", "restored", "reopenExportStart", "reopenExportDone", "verified",
] as const;
export type RasterLargePhaseV1 = typeof RASTER_LARGE_PHASES_V1[number];

/** 📏️ At most one 4 KiB numeric record per scenario, including partial records on failure. */
export function createRasterLargeTimingV1(enabled: boolean, command: "Flatten Image" | "Merge Down", clock: () => number = () => performance.now(), sink: (line: string) => void = console.log): Readonly<{ mark(phase: RasterLargePhaseV1): void; finish(complete: boolean): void }> {
  const start = enabled ? clock() : 0;
  const marks: [RasterLargePhaseV1, number][] = [];
  let previous = -1;
  let finished = false;
  return {
    mark(phase) {
      if (!enabled) return;
      if (finished) throw new Error("Raster phase record is already finished");
      const index = RASTER_LARGE_PHASES_V1.indexOf(phase);
      if (index <= previous) throw new Error("Raster phase markers are out of order");
      const elapsed = Math.round((clock() - start) * 100) / 100;
      if (!Number.isFinite(elapsed) || elapsed < 0 || (marks.length && elapsed < marks[marks.length - 1]![1])) throw new Error("Raster phase clock is not monotonic");
      previous = index;
      marks.push([phase, elapsed]);
    },
    finish(complete) {
      if (!enabled || finished) return;
      finished = true;
      if (complete && marks.length !== RASTER_LARGE_PHASES_V1.length) throw new Error("Raster phase record is incomplete");
      const line = "RASTER_PHASE_V1 " + JSON.stringify({ version: 1, command, complete, marks });
      if (Buffer.byteLength(line) > 4096) throw new Error("Raster phase record exceeds its limit");
      sink(line);
    },
  };
}

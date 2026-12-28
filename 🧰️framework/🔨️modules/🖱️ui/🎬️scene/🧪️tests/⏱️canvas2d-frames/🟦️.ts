/** ⏱️ Host frame cost of a chunked canvas picture: taking the arrived chunks, folding the overlay and reading the records.
 * Run with `SEMIO_BENCH=1`; it prints the p95 of every gesture. */
import { expect, test } from "bun:test";

import fixture from "../🧫️fixtures/⏱️canvas2d-frames/🔣️.json";
import { canvas2dFoldedLayersJson, canvas2dLayerRecords, rememberCanvas2dLayerChunks } from "../../🛤️lanes/🟦️.ts";

const record = (index: number, x: number, replaces = false) => JSON.stringify({ id: `layer-${index}`, transform: [1, 0, 0, 1, x, index], segments: [{ kind: "move", to: [0, 0] }, { kind: "line", to: [8, 0] }, { kind: "line", to: [8, 8] }, { kind: "close" }], fill: [0, 0, 0, 1], ...(replaces ? { replaces: true } : {}) });

function chunked(records: readonly string[]): string[] {
  const chunks: string[] = [];
  let open = "[";
  records.forEach((text, index) => {
    open += index + 1 < records.length ? `${text},` : `${text}]`;
    if (open.length >= fixture.chunkCapacity / 2 || index + 1 === records.length) { chunks.push(open); open = ""; }
  });
  return chunks;
}

test.skipIf(!process.env["SEMIO_BENCH"])("a one-layer drag stays within the frame budget", () => {
  const report: Record<string, number | string>[] = [];
  for (const layers of fixture.layers) {
    const still = chunked(Array.from({ length: layers }, (_, index) => record(index, 0)));
    const base = still.join("");
    rememberCanvas2dLayerChunks(base, still);
    const overlays: Record<string, (frame: number) => string> = {
      pan: (frame) => `[{"id":"meta","role":"meta","x":${frame}}]`,
      zoom: (frame) => `[{"id":"meta","role":"meta","zoom":${frame}}]`,
      dragOne: (frame) => `[${record(layers >> 1, frame, true)}]`,
      dragAll: (frame) => `[${Array.from({ length: layers }, (_, index) => record(index, frame, true)).join(",")}]`,
      selectAll: (frame) => `[{"id":"overlay:selection-bounds","overlay":true,"frame":${frame}}]`,
    };
    for (const [gesture, overlay] of Object.entries(overlays)) {
      const samples = Array.from({ length: fixture.samples }, (_, frame) => {
        const wire = overlay(frame);
        const start = performance.now();
        const records = canvas2dLayerRecords(canvas2dFoldedLayersJson(base, wire));
        const spent = performance.now() - start;
        expect(records.length).toBeGreaterThanOrEqual(layers);
        return spent;
      }).sort((left, right) => left - right);
      const p95 = samples[Math.min(samples.length - 1, Math.floor(samples.length * 0.95))]!;
      report.push({ layers, gesture, p95 });
      if (layers === fixture.budget.layers && gesture === fixture.budget.gesture) expect(p95).toBeLessThanOrEqual(fixture.budget.frameMs);
    }
  }
  console.table(report);
});

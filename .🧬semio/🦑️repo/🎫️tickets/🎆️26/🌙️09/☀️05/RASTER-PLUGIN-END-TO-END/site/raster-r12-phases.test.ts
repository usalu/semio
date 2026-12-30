/** ⏱️ Bounded, monotonic phase records never contain document data. */
import { describe, expect, test } from "bun:test";
import { createRasterLargeTimingV1, RASTER_LARGE_PHASES_V1 } from "./raster-r12-phases.ts";

describe("large Raster phase record", () => {
  test("keeps ordered numeric marks with bounded failed output", () => {
    const ticks = [100, 101.25, 104.5];
    const lines: string[] = [];
    const timing = createRasterLargeTimingV1(true, "Flatten Image", () => ticks.shift()!, line => lines.push(line));
    timing.mark("begin");
    timing.mark("emptyReady");
    timing.finish(false);
    expect(lines).toHaveLength(1);
    expect(Buffer.byteLength(lines[0]!)).toBeLessThanOrEqual(4096);
    expect(JSON.parse(lines[0]!.slice("RASTER_PHASE_V1 ".length))).toEqual({ version: 1, command: "Flatten Image", complete: false, marks: [["begin", 1.25], ["emptyReady", 4.5]] });
    timing.finish(false);
    expect(lines).toHaveLength(1);
  });
  test("rejects duplicate or out of order marks", () => {
    const timing = createRasterLargeTimingV1(true, "Merge Down", () => 1, () => {});
    timing.mark("emptyReady");
    expect(() => timing.mark("begin")).toThrow();
  });
  test("requires every anchor for a successful record and does nothing when disabled", () => {
    const lines: string[] = [];
    const disabled = createRasterLargeTimingV1(false, "Merge Down", () => { throw Error("unused"); }, line => lines.push(line));
    disabled.mark("begin");
    disabled.finish(true);
    expect(lines).toHaveLength(0);
    const timing = createRasterLargeTimingV1(true, "Merge Down", () => 5, line => lines.push(line));
    for (const phase of RASTER_LARGE_PHASES_V1) timing.mark(phase);
    timing.finish(true);
    expect(JSON.parse(lines[0]!.slice("RASTER_PHASE_V1 ".length)).marks).toHaveLength(RASTER_LARGE_PHASES_V1.length);
    expect(Buffer.byteLength(lines[0]!)).toBeLessThanOrEqual(4096);
  });
});

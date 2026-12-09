import { describe, expect, it } from "vitest";
import { camLatency, zoomEffect, zoomRatios, zoomReturn } from "./cam-probe.mjs";

const shot = (n, rms, bbox) => ({ n, rms, bbox });

describe("zoom metric", () => {
  it("sees the zoom the spread alone missed: coverage 15617 to 18822 with a saturated spread", () => {
    const a = shot(15617, 400, [100, 100, 900, 800]), b = shot(18822, 404, [90, 95, 910, 805]);
    expect(b.rms / a.rms).toBeCloseTo(1.01, 2);
    expect(zoomEffect(a, b)).toBeGreaterThan(1.05);
  });
  it("sees a zoom out and returns 1 for an unchanged structure", () => {
    expect(zoomEffect(shot(9000, 300, [0, 0, 600, 600]), shot(4000, 200, [100, 100, 500, 500]))).toBeLessThan(0.95);
    const same = shot(5000, 250, [0, 0, 500, 500]);
    expect(zoomEffect(same, same)).toBe(1);
    expect(zoomReturn(same, same)).toBe(1);
  });
  it("judges the return by the middle ratio, so one outlier pixel cannot fail it", () => {
    const a = shot(5000, 250, [0, 0, 500, 500]), back = shot(5010, 251, [0, 0, 900, 500]);
    expect(Math.abs(zoomReturn(a, back) - 1)).toBeLessThan(0.15);
  });
  it("orders the ratios from the one nearest 1 to the one farthest from it and tolerates missing parts", () => {
    const rs = zoomRatios(shot(100, 10, null), shot(400, 15, null));
    expect(rs).toHaveLength(2);
    expect(Math.abs(Math.log(rs[0]))).toBeLessThanOrEqual(Math.abs(Math.log(rs[1])));
    expect(zoomEffect(shot(0, null, null), shot(0, null, null))).toBe(1);
  });
});

describe("camera latency", () => {
  it("reads input to paint submit and to the next animation frame", () => {
    expect(camLatency({ input: 100, paint: 106, frame: 122 })).toEqual({ submitMs: 6, frameMs: 22 });
  });
  it("is null until all three marks exist and never negative", () => {
    expect(camLatency({ input: 100, paint: null, frame: null })).toBeNull();
    expect(camLatency({ input: null, paint: 1, frame: 2 })).toBeNull();
    expect(camLatency({ input: 100, paint: 99, frame: 99 })).toEqual({ submitMs: 0, frameMs: 0 });
  });
});

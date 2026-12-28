/** 🎨️ Integration scenarios for selection cancellation and clip scheduling. @see ./🥒️.feature */
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Asset, EvaluationQuery } from "@teaching/staffage";
import walkerDocument from "../../../../🧫️fixtures/🚶️reference-walker/🔣️.json";
import { StaffageClock } from "../../🔨️modules/⏱️clock/🧱️core/🟦️.ts";
import { depictionOptions, figureFrame, inlineSvg, sceneExtent } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { createDetailWorker, type DetailInput, type DetailResult, type DetailWorker } from "../../🔨️modules/🧮️pipeline/🏁️detail/🟦️.ts";
import { useDetailDrawing } from "../../🔨️modules/🎛️viewer/🎨️drawing/🟦️.ts";

vi.mock("../../🔨️modules/🧮️pipeline/🏁️detail/🟦️.ts", () => ({ createDetailWorker: vi.fn() }));
const walker = walkerDocument as unknown as Asset;
const request = { view: "dark-line", style: "realistic", viewpoint: "elevation", scale: { denominator: 100 }, language: "en" } as const;
const options = depictionOptions(request);
const makeInput = (query: EvaluationQuery): DetailInput => ({ query, anchorOptions: options, activeOptions: options, figureOptions: options, flowing: false });

type Job = { readonly query: EvaluationQuery; readonly signal?: AbortSignal; readonly finish: () => void };
const jobs: Job[] = [];

beforeEach(() => {
  vi.mocked(createDetailWorker).mockImplementation(() => ({
    release: vi.fn(),
    request: (({ query }, signal) => new Promise<DetailResult>((resolve) => {
      jobs.push({
        query,
        ...(signal === undefined ? {} : { signal }),
        finish: () => {
          const { state, scene, thermal, structure } = figureFrame(walker, query, request);
          const window = sceneExtent(scene);
          resolve({ query, anchor: window, active: window, scene, markup: inlineSvg(scene), loads: state.loads, thermal, structure });
        },
      });
    })) satisfies DetailWorker["request"],
  }));
});

afterEach(() => {
  cleanup();
  jobs.length = 0;
  vi.clearAllMocks();
});

describe("🎨️ detail drawing", () => {
  it("keeps the previous drawing, ignores late replies, and retries the current selection", async () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, playing: false });
    const poses = walker.poses.slice(0, 3).map(({ id }) => makeInput({ kind: "pose", pose: id }));
    const { result, rerender } = renderHook(({ input }) => useDetailDrawing(walker, input, clock), { initialProps: { input: poses[0]! } });
    await act(async () => jobs[0]!.finish());
    expect(result.current.drawing?.result.query).toEqual(poses[0]!.query);
    rerender({ input: poses[1]! });
    rerender({ input: poses[2]! });
    expect(jobs[1]!.signal?.aborted).toBe(true);
    await act(async () => jobs[1]!.finish());
    expect(result.current.drawing?.result.query).toEqual(poses[0]!.query);
    act(() => result.current.cancel());
    expect(jobs[2]!.signal?.aborted).toBe(true);
    expect(result.current.status?.kind).toBe("cancelled");
    await act(async () => jobs[2]!.finish());
    expect(result.current.drawing?.result.query).toEqual(poses[0]!.query);
    act(() => result.current.retry());
    await act(async () => jobs[3]!.finish());
    expect(result.current.drawing?.result.query).toEqual(poses[2]!.query);
    expect(result.current.status?.kind).toBe("ready");
    clock.dispose();
  });

  it("skips intermediate clock ticks while a drawing is in flight", async () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, playing: false });
    const query = { kind: "clip", clip: walker.presentation.defaultClip, timeS: 0 } as const;
    const input = makeInput(query);
    const { result } = renderHook(() => useDetailDrawing(walker, input, clock));
    act(() => {
      clock.seek(0.1);
      clock.seek(0.3);
    });
    expect(jobs.map((job) => job.query)).toEqual([query]);
    await act(async () => jobs[0]!.finish());
    expect(result.current.drawing).toBeNull();
    expect(jobs.map((job) => job.query)).toEqual([query, { ...query, timeS: 0.3 }]);
    await act(async () => jobs[1]!.finish());
    expect(result.current.drawing?.result.query).toEqual({ ...query, timeS: 0.3 });
    clock.dispose();
  });
});

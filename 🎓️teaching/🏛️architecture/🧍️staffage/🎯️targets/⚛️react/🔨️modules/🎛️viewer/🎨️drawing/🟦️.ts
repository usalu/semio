/** 🎨️ Schedules the detail drawing, keeping one worker request in flight as the clock advances. */
import { useEffect, useMemo, useRef, useState } from "react";
import type { Asset, EvaluationQuery, PlanarViewpoint } from "@teaching/staffage";
import { frameTime, type StaffageClock } from "../../⏱️clock/🧱️core/🟦️.ts";
import { unionFrame } from "../../🌊️flow/🟦️.ts";
import { frameInlineSvg, queryAt } from "../../🧮️pipeline/🟦️.ts";
import { createDetailWorker, type DetailInput, type DetailResult } from "../../🧮️pipeline/🏁️detail/🟦️.ts";
import { createSheetWorker, type SheetInput, type SheetResult } from "../../🧮️pipeline/🏁️detail/sheet.ts";
import { failedViewpoint, SHEET_ORDER, threeViewLayout, type ViewResolution } from "../../🔭️viewpoints/🟦️.ts";

type Request = { readonly query: EvaluationQuery };
type WorkerLease<Input, Result> = {
  readonly request: (input: Input, signal?: AbortSignal, onProgress?: (done: number, total: number) => void) => Promise<Result>;
  readonly release: () => void;
};
type Drawing<Input, Result> = {
  readonly asset: Asset;
  readonly input: Input;
  readonly result: Result;
};

type Status = { readonly kind: "pending"; readonly done: number; readonly total: number }
  | { readonly kind: "ready" | "cancelled" | "unsupported" }
  | { readonly kind: "error"; readonly reason: string };

const pending: Status = { kind: "pending", done: 0, total: 1 };

function useDrawingWorker<Input extends Request, Result>(asset: Asset, input: Input | null, clock: StaffageClock, createWorker: (asset: Asset) => WorkerLease<Input, Result> | null) {
  const [drawn, setDrawn] = useState<Drawing<Input, Result> | null>(null);
  const [job, setJob] = useState<{ readonly input: Input; readonly status: Status } | null>(null);
  const [attempt, setAttempt] = useState(0);
  const cancel = useRef<(() => void) | null>(null);
  const lease = useRef<WorkerLease<Input, Result> | null>(null);
  const enabled = input !== null;

  useEffect(() => () => {
    lease.current?.release();
    lease.current = null;
  }, [asset, enabled]);

  useEffect(() => {
    if (input === null) return;
    const worker = lease.current ?? createWorker(asset);
    if (worker === null) {
      setJob({ input, status: { kind: "unsupported" } });
      return;
    }
    lease.current = worker;

    const controller = new AbortController();
    const { signal } = controller;
    let working = false;
    let completed = false;
    let requestedTime: number | null | undefined;
    let unsubscribe: (() => void) | undefined;
    const stop = (discard = false): void => {
      unsubscribe?.();
      controller.abort();
      if (working || discard) {
        worker.release();
        if (lease.current === worker) lease.current = null;
      }
    };
    const setStatus = (status: Status): void => setJob({ input, status });
    const time = (): number | null => input.query.kind === "clip" ? frameTime(clock.state) : null;
    const draw = async (query: EvaluationQuery, at: number | null): Promise<void> => {
      working = true;
      const report = !completed || !clock.state.playing;
      if (report) setStatus(pending);
      try {
        const result = await worker.request({ ...input, query }, signal, (done, total) => {
          if (!signal.aborted && report) setStatus({ kind: "pending", done, total });
        });
        if (signal.aborted) return;
        if (at === time() || clock.state.playing) {
          setDrawn({ asset, input, result });
          if (report) setStatus({ kind: "ready" });
          completed = true;
        }
      } catch (error) {
        if (signal.aborted) return;
        setStatus({ kind: "error", reason: error instanceof Error ? error.message : String(error) });
        stop(true);
      } finally {
        working = false;
        schedule();
      }
    };
    const schedule = (): void => {
      if (working || signal.aborted) return;
      const at = time();
      if (at === requestedTime) return;
      requestedTime = at;
      void draw(queryAt(input.query, at), at);
    };
    cancel.current = () => {
      stop(true);
      if (input.query.kind === "clip") clock.pause();
      setStatus({ kind: "cancelled" });
    };
    if (input.query.kind === "clip") unsubscribe = clock.subscribe(schedule);
    schedule();
    return () => {
      cancel.current = null;
      stop();
    };
  }, [asset, input, clock, attempt, createWorker]);

  return {
    drawing: input !== null && drawn?.asset === asset ? drawn : null,
    status: input === null ? null : job?.input === input ? job.status : pending,
    cancel: () => cancel.current?.(),
    retry: () => setAttempt((previous) => previous + 1),
  };
}

/** 🪄️ Requests the newest single view after each completed draw and releases superseded selections. */
export function useDetailDrawing(asset: Asset, input: DetailInput | null, clock: StaffageClock) {
  const { drawing, ...work } = useDrawingWorker<DetailInput, DetailResult>(asset, input, clock, createDetailWorker);
  const framed = useMemo(() => {
    if (drawing === null) return null;
    const result = drawing.result;
    const active = unionFrame(result.anchor, result.active);
    const markup = frameInlineSvg(result.markup, result.scene, active);
    return { ...drawing, result: { ...result, active, markup } };
  }, [drawing]);
  return { ...work, drawing: framed };
}

/** 🧭️ A sheet request with the viewer's preflight availability for every cell. */
export type SheetDrawingInput = SheetInput & { readonly resolutions: Readonly<Record<PlanarViewpoint, ViewResolution>> };

function createSheetDrawingWorker(asset: Asset): WorkerLease<SheetDrawingInput, SheetResult> | null {
  const worker = createSheetWorker(asset);
  return worker === null ? null : {
    request: ({ resolutions: _resolutions, ...input }, signal, onProgress) => worker.request(input, signal, onProgress),
    release: worker.release,
  };
}

/** 📐️ Requests a complete sheet at one clock time and aligns the available drawings on the same paper. */
export function useSheetDrawing(asset: Asset, input: SheetDrawingInput | null, clock: StaffageClock) {
  const { drawing, ...work } = useDrawingWorker(asset, input, clock, createSheetDrawingWorker);
  const framed = useMemo(() => {
    if (drawing === null) return null;
    const { input, result } = drawing;
    const resolutions = { ...input.resolutions };
    const frames: Record<PlanarViewpoint, DetailResult["active"] | null> = { plan: null, elevation: null, front: null };
    for (const viewpoint of SHEET_ORDER) {
      const cell = result.cells[viewpoint];
      if (cell?.kind === "ready") frames[viewpoint] = unionFrame(cell.anchor, cell.active);
      if (cell?.kind === "failed") resolutions[viewpoint] = failedViewpoint(viewpoint, cell.missing, cell.error);
    }
    const layout = threeViewLayout(frames);
    const framedCell = (viewpoint: PlanarViewpoint) => {
      const cell = result.cells[viewpoint];
      return cell?.kind === "ready" ? { ...cell, markup: frameInlineSvg(cell.markup, cell.scene, layout.cells[viewpoint].frame) } : cell;
    };
    const cells = { plan: framedCell("plan"), elevation: framedCell("elevation"), front: framedCell("front") };
    return { ...drawing, result: { ...result, cells }, sheet: { layout, resolutions } };
  }, [drawing]);
  return { ...work, drawing: framed };
}

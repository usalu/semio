import type { Asset, DepictionOptions, DrawingScene, EvaluationQuery, EvaluatedState, PlanarViewpoint, StructuralResult, Styling, ThermalField } from "@teaching/staffage";
import { packedAsset, type PackedAsset } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { detailWindow, type DetailSample } from "./🟦️.ts";
import type { SceneFrame } from "../🟦️.ts";

/** 🎛️ Settings for one available cell of a shared instant. */
export type SheetCellInput = { readonly anchorOptions: DepictionOptions; readonly activeOptions: DepictionOptions; readonly figureOptions: DepictionOptions };
/** 📥️ A sheet request with explicitly unavailable cells. */
export type SheetInput = { readonly query: EvaluationQuery; readonly cells: Readonly<Record<PlanarViewpoint, SheetCellInput | null>>; readonly styling?: Styling; readonly flowing: boolean };
export type SheetCell = { readonly kind: "ready"; readonly anchor: SceneFrame; readonly active: SceneFrame; readonly scene: DrawingScene; readonly markup: string } | { readonly kind: "failed"; readonly error: string; readonly missing: boolean } | null;
export type SheetResult = { readonly query: EvaluationQuery; readonly cells: Readonly<Record<PlanarViewpoint, SheetCell>>; readonly loads: EvaluatedState["loads"]; readonly thermal: ThermalField; readonly structure: StructuralResult };
export type SheetRawCell = { readonly kind: "ready"; readonly anchorSamples: readonly DetailSample[]; readonly activeSamples: readonly DetailSample[]; readonly scene: DrawingScene; readonly markup: string } | { readonly kind: "failed"; readonly error: string; readonly missing: boolean } | null;
export type SheetPayload = Omit<SheetResult, "cells"> & { readonly cells: Readonly<Record<PlanarViewpoint, SheetRawCell>> };
export type SheetMessage = { readonly asset?: Asset; readonly packed?: PackedAsset; readonly input: SheetInput };
export type SheetReply = { readonly kind: "progress"; readonly done: number; readonly total: number } | { readonly kind: "result"; readonly payload: SheetPayload } | { readonly kind: "error"; readonly error: string };
export type SheetWorker = { readonly request: (input: SheetInput, signal?: AbortSignal, onProgress?: (done: number, total: number) => void) => Promise<SheetResult>; readonly release: () => void };

/** 🧵️ Starts a dedicated cancellable sheet worker. */
export function createSheetWorker(asset: Asset): SheetWorker | null {
  if (typeof Worker !== "function") return null;
  let worker: Worker;
  try { worker = new Worker(new URL("./sheet-worker.ts", import.meta.url), { type: "module" }); } catch { return null; }
  let alive = true, shipped = false;
  let pending: ((error: Error) => void) | undefined;
  let detach: (() => void) | undefined;
  const release = (): void => { if (!alive) return; alive = false; worker.terminate(); detach?.(); detach = undefined; pending?.(new DOMException("Cancelled", "AbortError")); pending = undefined; };
  return { release, request: (input, signal, onProgress) => new Promise((resolve, reject) => {
    if (!alive || pending !== undefined || signal?.aborted) { reject(new DOMException("Cancelled", "AbortError")); return; }
    pending = reject;
    const abort = (): void => release();
    signal?.addEventListener("abort", abort, { once: true });
    detach = () => signal?.removeEventListener("abort", abort);
    const finish = (): void => { detach?.(); detach = undefined; pending = undefined; };
    worker.onmessage = ({ data }: MessageEvent<SheetReply>) => {
      if (data.kind === "progress") { onProgress?.(data.done, data.total); return; }
      finish();
      if (data.kind === "error") { reject(new Error(data.error)); return; }
      const cells = {} as Record<PlanarViewpoint, SheetCell>;
      for (const view of ["elevation", "front", "plan"] as const) {
        const cell = data.payload.cells[view];
        cells[view] = cell === null || cell.kind === "failed" ? cell : { kind: "ready", anchor: detailWindow(cell.anchorSamples), active: detailWindow(cell.activeSamples), scene: cell.scene, markup: cell.markup };
      }
      resolve({ ...data.payload, cells });
    };
    worker.onerror = event => { finish(); reject(new Error(event.message)); release(); };
    const packed = shipped ? undefined : packedAsset(asset);
    try { worker.postMessage({ ...(shipped ? {} : packed === undefined ? { asset } : { packed }), input } satisfies SheetMessage); shipped = true; }
    catch (error) { finish(); reject(error); release(); }
  }) };
}

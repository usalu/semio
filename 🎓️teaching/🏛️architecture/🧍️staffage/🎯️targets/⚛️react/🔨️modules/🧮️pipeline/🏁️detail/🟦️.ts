import type { Asset, DepictionOptions, DrawingScene, EvaluationQuery, StructuralResult, Styling, ThermalField, EvaluatedState } from "@teaching/staffage";
import { packedAsset, type PackedAsset } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { sceneExtent, type SceneFrame } from "../🟦️.ts";
import { unionFrame } from "../../🌊️flow/🟦️.ts";

/** 🎛️ The independent framing and figure settings for one detail generation. */
export type DetailInput = { readonly query: EvaluationQuery; readonly anchorOptions: DepictionOptions; readonly activeOptions: DepictionOptions; readonly figureOptions: DepictionOptions; readonly styling?: Styling; readonly flowing: boolean };
/** 🪟️ A sample carries only the scene texts needed for the document font measurement. */
export type DetailSample = { readonly scene: DrawingScene; readonly flow?: SceneFrame };
/** 🖼️ A completed detail drawing and its analysis. */
export type DetailResult = { readonly query: EvaluationQuery; readonly anchor: SceneFrame; readonly active: SceneFrame; readonly scene: DrawingScene; readonly markup: string; readonly loads: EvaluatedState["loads"]; readonly thermal: ThermalField; readonly structure: StructuralResult };
export type DetailPayload = Omit<DetailResult, "anchor" | "active"> & { readonly anchorSamples?: readonly DetailSample[]; readonly activeSamples?: readonly DetailSample[] };
export type DetailMessage = { readonly kind: "start"; readonly asset?: Asset; readonly packed?: PackedAsset; readonly input: DetailInput };
export type DetailReply = { readonly kind: "progress"; readonly done: number; readonly total: number } | { readonly kind: "result"; readonly payload: DetailPayload } | { readonly kind: "error"; readonly error: string };

/** 📏️ Resolves sampled text with the browser document fonts and unions their paper windows. */
export function detailWindow(samples: readonly DetailSample[]): SceneFrame {
  return samples.map(({ scene, flow }) => flow === undefined ? sceneExtent(scene) : unionFrame(sceneExtent(scene), flow)).reduce(unionFrame);
}

/** 🧵️ A dedicated cancellable worker. Aborting a request terminates the worker. */
export type DetailWorker = { readonly request: (input: DetailInput, signal?: AbortSignal, onProgress?: (done: number, total: number) => void) => Promise<DetailResult>; readonly release: () => void };

/** 🏭️ Creates the worker holding an asset for a single detail request. */
export function createDetailWorker(asset: Asset): DetailWorker | null {
  if (typeof Worker !== "function") return null;
  let worker: Worker;
  try { worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" }); } catch { return null; }
  let rejectPending: ((reason: Error) => void) | undefined;
  let detach: (() => void) | undefined;
  let alive = true;
  let shipped = false;
  let samples: { anchor: readonly DetailSample[]; active: readonly DetailSample[] } | undefined;
  const release = (): void => {
    if (!alive) return;
    alive = false;
    worker.terminate();
    detach?.();
    detach = undefined;
    rejectPending?.(new DOMException("Cancelled", "AbortError"));
    rejectPending = undefined;
  };
  return {
    release,
    request: (input, signal, onProgress) => new Promise((resolve, reject) => {
      if (!alive || rejectPending !== undefined || signal?.aborted) { reject(new DOMException("Cancelled", "AbortError")); return; }
      rejectPending = reject;
      const abort = (): void => release();
      signal?.addEventListener("abort", abort, { once: true });
      detach = () => signal?.removeEventListener("abort", abort);
      const finish = (): void => { detach?.(); detach = undefined; rejectPending = undefined; };
      worker.onmessage = ({ data }: MessageEvent<DetailReply>) => {
        if (data.kind === "progress") { onProgress?.(data.done, data.total); return; }
        finish();
        if (data.kind === "error") { reject(new Error(data.error)); return; }
        const { anchorSamples, activeSamples, ...result } = data.payload;
        if (anchorSamples !== undefined && activeSamples !== undefined) samples = { anchor: anchorSamples, active: activeSamples };
        if (samples === undefined) { reject(new Error("Detail worker omitted framing samples")); release(); return; }
        resolve({ ...result, anchor: detailWindow(samples.anchor), active: detailWindow(samples.active) });
      };
      worker.onerror = event => { finish(); reject(new Error(event.message)); release(); };
      const packed = shipped ? undefined : packedAsset(asset);
      try { worker.postMessage({ kind: "start", ...(shipped ? {} : packed === undefined ? { asset } : { packed }), input } satisfies DetailMessage); shipped = true; }
      catch (error) { finish(); reject(error); release(); }
    }),
  };
}

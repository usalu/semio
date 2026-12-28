/** 📦️ Browser-safe export of a composed playground model, with work in a cancellable worker. */
import type { ModelDocument } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { ModelExportRange } from "./⚙️encode/🟦️.ts";

/** 📤️ The animated scene formats supported by the playground. */
export type PlaygroundModelFormat = "glb" | "fbx" | "json";

/** 🎛️ Scene and material variant to export, plus progress and cancellation. */
export type PlaygroundModelExportOptions = { readonly scene?: string; readonly variant?: string; readonly stillTimeS?: number; readonly range?: ModelExportRange; readonly signal?: AbortSignal; readonly progress?: (fraction: number) => void };

/** 📦️ Encodes a composed playground scene without blocking the browser's main thread. */
export function exportPlaygroundModel(document: ModelDocument, format: PlaygroundModelFormat, options: PlaygroundModelExportOptions = {}): Promise<Blob> {
  return new Promise((resolve, reject) => {
    if (options.signal?.aborted) { reject(options.signal.reason ?? new DOMException("Aborted", "AbortError")); return; }
    let worker: Worker;
    try { worker = new Worker(new URL("./🧵️worker/🟦️.ts", import.meta.url), { type: "module" }); }
    catch (error) { reject(error); return; }
    const finish = (): void => { options.signal?.removeEventListener("abort", abort); worker.terminate(); };
    const abort = (): void => { finish(); reject(options.signal?.reason ?? new DOMException("Aborted", "AbortError")); };
    options.signal?.addEventListener("abort", abort, { once: true });
    worker.onmessage = (event: MessageEvent<{ readonly type: "progress"; readonly fraction: number } | { readonly type: "done"; readonly bytes: ArrayBuffer } | { readonly type: "error"; readonly message: string }>) => {
      const message = event.data;
      if (message.type === "progress") { options.progress?.(message.fraction); return; }
      finish();
      if (message.type === "error") reject(new Error(message.message));
      else resolve(new Blob([message.bytes], { type: format === "glb" ? "model/gltf-binary" : format === "fbx" ? "application/octet-stream" : "application/json" }));
    };
    worker.onerror = (event) => { finish(); reject(new Error(event.message)); };
    try { worker.postMessage({ document, format, scene: options.scene, variant: options.variant, stillTimeS: options.stillTimeS, range: options.range }); }
    catch (error) { finish(); reject(error); }
  });
}

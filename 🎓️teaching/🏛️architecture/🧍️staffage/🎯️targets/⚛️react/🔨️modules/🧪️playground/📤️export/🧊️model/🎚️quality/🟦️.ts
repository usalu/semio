/** 🎚️ Fine playground model export in a cancellable worker. */
import type { PlaygroundPreparation } from "../../../🧊️model/🏭️prepare/🟦️.ts";
import type { PlaygroundModelExportOptions } from "../🟦️.ts";

/** 📦️ Prepares and exports a composition at fine curved-geometry quality. */
export function exportFinePlaygroundModel(source: PlaygroundPreparation, format: "glb" | "fbx", options: PlaygroundModelExportOptions = {}): Promise<Blob> {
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
      else resolve(new Blob([message.bytes], { type: format === "glb" ? "model/gltf-binary" : "application/octet-stream" }));
    };
    worker.onerror = (event) => { finish(); reject(new Error(event.message)); };
    try { worker.postMessage({ source, format, scene: options.scene, variant: options.variant, stillTimeS: options.stillTimeS, range: options.range }); }
    catch (error) { finish(); reject(error); }
  });
}

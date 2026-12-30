/** 🎛️ Banded, cancellable execution of a filter over a pool of workers. */
import type { Pixels } from "./doc.ts";
import type { Filter, Job, Name } from "./worker.ts";

export type Running = { result: Promise<Pixels>; cancel: () => void };

export function runFilter(filter: Filter, source: Pixels, width: number, height: number, selection: Uint8Array | undefined, progress: (done: number) => void): Running {
  const spatial = filter.engine === "edit" && (filter.operation.kind === "blur" || filter.operation.kind === "sharpen");
  const margin = spatial ? 17 : 0;
  const band = Math.max(1, Math.min(256, Math.ceil(height / 4)));
  const count = Math.ceil(height / band);
  const out = new Uint8ClampedArray(source.length);
  const workers: Worker[] = [];
  let next = 0, finished = 0, stopped = false, fail: (reason: unknown) => void = () => {};
  const stop = () => {
    stopped = true;
    workers.forEach(w => w.terminate());
  };
  const result = new Promise<Pixels>((resolve, reject) => {
    fail = reject;
    const feed = (worker: Worker) => {
      if (stopped || next >= count) return;
      const index = next++, y0 = index * band, y1 = Math.min(height, y0 + band);
      const top = Math.max(0, y0 - margin), bottom = Math.min(height, y1 + margin);
      const pixels = new Uint8Array(source.slice(top * width * 4, bottom * width * 4).buffer);
      const job: Job = { kind: "filter", filter, width, height: bottom - top, top, pixels, selection: selection?.slice(top * width, bottom * width) };
      worker.onmessage = event => {
        if (event.data.error) return (stop(), reject(new Error(event.data.error)));
        out.set((event.data.pixels as Uint8Array).subarray((y0 - top) * width * 4, (y1 - top) * width * 4), y0 * width * 4);
        progress(++finished / count);
        if (finished === count) (stop(), resolve(out));
        else feed(worker);
      };
      worker.postMessage(job, [pixels.buffer]);
    };
    for (let i = 0; i < Math.min(count, 4, navigator.hardwareConcurrency || 2); i++) {
      const worker = new Worker("worker.js");
      worker.onerror = event => (stop(), reject(new Error(event.message)));
      workers.push(worker);
      feed(worker);
    }
  });
  return { result, cancel: () => (stop(), fail(new DOMException("cancelled", "AbortError"))) };
}

export type Task<T> = { result: Promise<T>; cancel: () => void };

export function runOperation<T>(name: Name, args: unknown[], progress: (done: number) => void = () => {}): Task<T> {
  const worker = new Worker("worker.js");
  let fail: (reason: unknown) => void = () => {};
  const result = new Promise<T>((resolve, reject) => {
    fail = reject;
    worker.onerror = event => (worker.terminate(), reject(new Error(event.message)));
    worker.onmessage = event => {
      if (event.data.progress !== undefined) return progress(event.data.progress);
      worker.terminate();
      if (event.data.error) reject(new Error(event.data.error));
      else resolve(event.data.result as T);
    };
    worker.postMessage({ kind: "operation", name, args });
  });
  return { result, cancel: () => (worker.terminate(), fail(new DOMException("cancelled", "AbortError"))) };
}

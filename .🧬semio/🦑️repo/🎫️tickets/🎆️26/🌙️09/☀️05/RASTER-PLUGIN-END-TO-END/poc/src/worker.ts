/** 🧵️ Worker for filter bands and whole-buffer pixel operations. */
import { editImage, type PixelOperation } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { applyEffect, type Effect } from "../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import * as pixelOps from "./ops.ts";
import { decodeProject, encodeProject } from "./project.ts";

const ops = { ...pixelOps, encodeProject, decodeProject };

export type Filter = { engine: "edit"; operation: PixelOperation } | { engine: "effect"; effect: Effect };
export type FilterJob = { kind: "filter"; filter: Filter; width: number; height: number; top: number; pixels: Uint8Array<ArrayBuffer>; selection?: Uint8Array<ArrayBuffer> };
export type Name = "extend" | "fill" | "clear" | "lift" | "moveSelection" | "select" | "morph" | "rearrange" | "resize" | "flatten" | "transform" | "contentBounds" | "render" | "invertBytes" | "encodeProject" | "decodeProject";
export type OperationJob = { kind: "operation"; name: Name; args: unknown[] };
export type Job = FilterJob | OperationJob;

const scope = self as unknown as Worker;
const PROGRESS = "progress";
function buffers(value: unknown, out = new Set<ArrayBuffer>()): Set<ArrayBuffer> {
  if (ArrayBuffer.isView(value)) out.add(value.buffer as ArrayBuffer);
  else if (value && typeof value === "object") Object.values(value).forEach(item => buffers(item, out));
  return out;
}

self.onmessage = async (event: MessageEvent<Job>) => {
  const job = event.data;
  try {
    if (job.kind === "operation") {
      const report = (done: number) => scope.postMessage({ progress: done });
      const args = job.args.map(value => (value === PROGRESS ? report : value));
      const result = await (ops[job.name] as (...all: unknown[]) => unknown)(...args);
      return scope.postMessage({ result }, [...buffers(result)]);
    }
    const { filter, width, height, top, pixels, selection } = job;
    const out = filter.engine === "edit" ? (await editImage({ width, height, pixels }, filter.operation, { selection, chunkPixels: 65536 })).pixels : applyEffect(filter.effect, { x: 0, y: top, width, height }, pixels, selection);
    scope.postMessage({ pixels: out }, [out.buffer as ArrayBuffer]);
  } catch (error) {
    scope.postMessage({ error: String(error) });
  }
};

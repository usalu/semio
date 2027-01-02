import { requestFileSelectionV1 } from "../../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { PICKED_FILE_CONTENT_PROBE_MAXIMUM_BYTES_V1, readPickedFileHeadV1, type PickedFileContentProbeV1, type PickedFileFormatCatalogPortV1, type PickedFileTransportRefusalV1 } from "../../../🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import type { BrowserFrameDroppedFile, BrowserFramePickedFile } from "../🚚️browser-frame-transport/📋️contract/🟦️.ts";

/** 🛬️ How many OS files the page holds for the Worker at once; the oldest is released first. */
export const WGPU_PICKED_FILE_CAPACITY = 64;

/** 📏️ The widest range one read answers, so a base64 reply stays a small host-io frame. */
export const WGPU_PICKED_FILE_RANGE_MAX_BYTES = 1024 * 1024;

type PickedPreparationProgress = Readonly<{ sequence: number; completed: number; total: number }>;
type PickedPreparation = {
  controller: AbortController;
  frame: PickedPreparationProgress | null;
  wake: (() => void) | null;
};
type PreparePickedFile = NonNullable<PickedFileFormatCatalogPortV1["preparePickedFile"]>;

/** 🗂️ The page's table of OS files taken from a drop or a pick: the Worker names a file by token, the `File` never crosses. */
export type WgpuPickedFiles = Readonly<{
  hold: (file: File) => BrowserFramePickedFile;
  pick: (accept: string, signal?: AbortSignal) => Promise<BrowserFramePickedFile | null>;
  pickMany: (accept: string, signal?: AbortSignal) => Promise<readonly BrowserFramePickedFile[]>;
  read: (token: number, start: number, end: number, signal?: AbortSignal) => Promise<Uint8Array>;
  probe: (token: number, probe: PickedFileContentProbeV1, signal?: AbortSignal) => Promise<string | null>;
  prepare: (token: number, prepare: PreparePickedFile, signal?: AbortSignal) => Promise<BrowserFramePickedFile | PickedFileTransportRefusalV1 | null>;
  observePreparation: (token: number, after: number, signal?: AbortSignal) => Promise<PickedPreparationProgress | null>;
  take: (token: number) => File;
  release: (token: number) => void;
}>;

/** 🛬️ Opens the page's table of picked files; a token is never reused, and a read of a released or unknown token is refused. */
export function createWgpuPickedFiles(): WgpuPickedFiles {
  const held = new Map<number, File>();
  const originals = new Map<number, File>();
  const preparing = new Map<number, PickedPreparation>();
  const describe = (token: number, file: File): BrowserFramePickedFile => ({ token, name: file.name, size: file.size, mime: file.type });
  const retirePreparation = (token: number, job: PickedPreparation): void => {
    if (preparing.get(token) !== job) return;
    preparing.delete(token);
    const wake = job.wake;
    job.wake = null;
    wake?.();
  };
  const release = (token: number): void => {
    held.delete(token);
    originals.delete(token);
    const job = preparing.get(token);
    if (job !== undefined) {
      retirePreparation(token, job);
      job.controller.abort();
    }
  };
  let next = 1;
  const hold = (file: File): BrowserFramePickedFile => {
    const token = next++;
    held.set(token, file);
    if (held.size > WGPU_PICKED_FILE_CAPACITY) release(held.keys().next().value as number);
    return describe(token, file);
  };
  const pickSelection = async (accept: string, multiple: boolean, signal?: AbortSignal): Promise<readonly File[]> => {
    const files = await requestFileSelectionV1(accept, multiple, signal);
    if (signal?.aborted) return [];
    if (files.length > WGPU_PICKED_FILE_CAPACITY) throw new Error("wgpu-picked-files.capacity");
    return files;
  };
  return {
    hold,
    pick: async (accept, signal) => {
      const files = await pickSelection(accept, false, signal);
      if (signal?.aborted || files[0] === undefined) return null;
      return hold(files[0]);
    },
    pickMany: async (accept, signal) => {
      const files = await pickSelection(accept, true, signal);
      if (signal?.aborted) return [];
      return files.map(hold);
    },
    read: async (token, start, end, signal) => {
      signal?.throwIfAborted();
      const file = held.get(token);
      if (file === undefined || preparing.has(token)) throw new Error("wgpu-picked-files.unknown-token");
      if (!Number.isSafeInteger(start) || !Number.isSafeInteger(end) || start < 0 || end < start || end - start > WGPU_PICKED_FILE_RANGE_MAX_BYTES) throw new Error("wgpu-picked-files.range");
      const bytes = await file.slice(start, end).arrayBuffer();
      signal?.throwIfAborted();
      if (held.get(token) !== file || preparing.has(token)) throw new Error("wgpu-picked-files.unknown-token");
      return new Uint8Array(bytes);
    },
    probe: async (token, probe, signal = new AbortController().signal) => {
      signal.throwIfAborted();
      const file = held.get(token);
      if (file === undefined || preparing.has(token)) throw new Error("wgpu-picked-files.unknown-token");
      if (!Number.isSafeInteger(probe.headBytes) || probe.headBytes <= 0 || probe.headBytes > PICKED_FILE_CONTENT_PROBE_MAXIMUM_BYTES_V1) {
        throw new Error("wgpu-picked-files.probe-extent");
      }
      const head = await readPickedFileHeadV1(file, probe.headBytes, signal);
      signal.throwIfAborted();
      if (held.get(token) !== file || preparing.has(token)) throw new Error("wgpu-picked-files.unknown-token");
      const inspected = await probe.inspect(head, signal);
      signal.throwIfAborted();
      if (held.get(token) !== file || preparing.has(token)) throw new Error("wgpu-picked-files.unknown-token");
      return inspected;
    },
    prepare: async (token, prepare, signal) => {
      signal?.throwIfAborted();
      const original = held.get(token);
      if (original === undefined) throw new Error("wgpu-picked-files.unknown-token");
      if (originals.has(token) || preparing.has(token)) throw new Error("wgpu-picked-files.preparation-already-owned");
      if (originals.size !== 0 || preparing.size !== 0) throw new Error("wgpu-picked-files.preparation-busy");
      const job: PickedPreparation = { controller: new AbortController(), frame: null, wake: null };
      const abort = () => job.controller.abort(signal?.reason);
      signal?.addEventListener("abort", abort, { once: true });
      preparing.set(token, job);
      try {
        const effective = await prepare(original, job.controller.signal, (completed, total) => {
          if (job.controller.signal.aborted || preparing.get(token) !== job) return;
          job.frame = { sequence: (job.frame?.sequence ?? 0) + 1, completed, total };
          const wake = job.wake;
          job.wake = null;
          wake?.();
        });
        job.controller.signal.throwIfAborted();
        if (held.get(token) !== original || preparing.get(token) !== job) throw new Error("wgpu-picked-files.unknown-token");
        if (effective === null || !(effective instanceof File)) return effective;
        if (effective !== original) {
          originals.set(token, original);
          held.set(token, effective);
        }
        return describe(token, effective);
      } finally {
        signal?.removeEventListener("abort", abort);
        retirePreparation(token, job);
      }
    },
    observePreparation: async (token, after, signal) => {
      signal?.throwIfAborted();
      if (!Number.isSafeInteger(after) || after < 0) throw new Error("wgpu-picked-files.preparation-progress");
      const job = preparing.get(token);
      if (job === undefined) return null;
      if ((job.frame?.sequence ?? 0) <= after) {
        if (job.wake !== null) throw new Error("wgpu-picked-files.preparation-observer");
        await new Promise<void>((resolve, reject) => {
          const done = () => {
            signal?.removeEventListener("abort", abort);
            if (job.wake === wake) job.wake = null;
          };
          const abort = () => { done(); reject(signal?.reason); };
          const wake = () => { done(); resolve(); };
          job.wake = wake;
          signal?.addEventListener("abort", abort, { once: true });
        });
      }
      signal?.throwIfAborted();
      return preparing.get(token) === job && (job.frame?.sequence ?? 0) > after ? job.frame : null;
    },
    take: (token) => {
      const file = held.get(token);
      if (file === undefined || preparing.has(token)) throw new Error("wgpu-picked-files.unknown-token");
      release(token);
      return file;
    },
    release,
  };
}

/** 🎯️ Holds every file of one drop with its point relative to the canvas `origin`, the shape `semioWgpuHostFileDrop` reads. */
export function holdDroppedFilesV1(pickedFiles: WgpuPickedFiles, files: readonly File[], client: Readonly<{ x: number; y: number }>, origin: Readonly<{ left: number; top: number }>): BrowserFrameDroppedFile[] {
  return files.map((file) => ({ ...pickedFiles.hold(file), at: [client.x - origin.left, client.y - origin.top] }));
}

/** 🧭️ The Open file format catalog as the Worker reads it: every claim with its owner dialect, each revision's content check and every package claim, the product port's answers flattened into one JSON document. */
export function wgpuFormatClaimsJson(catalog: PickedFileFormatCatalogPortV1 | undefined): string {
  const owned = (kindId: string) => ({ kindId, artifactRef: catalog?.artifactRefOf(kindId) ?? null, package: catalog?.packageOf?.(kindId) ?? null });
  const formats = (catalog?.descriptors() ?? []).map((claim) => ({
    ...claim,
    ...owned(claim.kindId),
    ...(catalog?.probeOf?.(claim.kindId) === undefined ? {} : { hostProbe: true }),
    revisions: (catalog?.revisionsOf?.(claim.kindId) ?? []).map((revision) => ({ ...owned(revision.kindId), window: revision.window, contains: revision.contains })),
  }));
  const transportExtensions = catalog?.preparePickedFile === undefined ? undefined : catalog.transportExtensions;
  return JSON.stringify({ formats, ...(transportExtensions === undefined ? {} : { transportExtensions }) });
}

import { worldMeshProgressEvents, type WorldMeshDownload } from "../⏳️mesh-loading/📏️progress/🟦️.ts";

export type MeshTransfer = { readonly body: ArrayBuffer; readonly baseUrl: string; readonly mediaType: string };
/** 🚫️ A completed HTTP response that cannot supply a mesh. */
export class WorldMeshHttpStatusError extends Error {
  readonly status: number;
  constructor(status: number) { super(`Mesh request failed (${status})`); this.status = status; }
}
type Pending<T> = { readonly controller: AbortController; readonly result: Promise<T> };

/** 🔗️ Resolves the HTTP cache key independently of the relative or absolute spelling in the scene. */
export function httpWorldMeshUrl(url: string, base: string): string | undefined {
  try {
    const target = new URL(url, base);
    if (target.protocol === "http:" || target.protocol === "https:") {
      target.hash = "";
      return target.href;
    }
  } catch {
    return undefined;
  }
}

/** 🛰️ Shares in-flight mesh work and cancels it after its final release. */
export function ownedWorldMeshRequests<T>(
  start: (url: string, signal: AbortSignal) => Promise<T>,
  abandon: (url: string) => void = () => {},
) {
  const owners = new Map<string, number>();
  const pending = new Map<string, Pending<T>>();
  const retain = (url: string) => {
    owners.set(url, (owners.get(url) ?? 0) + 1);
    let active = true;
    return () => {
      if (!active) return;
      active = false;
      const count = owners.get(url)!;
      if (count > 1) {
        owners.set(url, count - 1);
        return;
      }
      owners.delete(url);
      const entry = pending.get(url);
      if (!entry) return;
      queueMicrotask(() => {
        if (owners.has(url) || pending.get(url) !== entry) return;
        pending.delete(url);
        abandon(url);
        entry.controller.abort();
      });
    };
  };
  const load = (url: string): Promise<T> => {
    const existing = pending.get(url);
    if (existing) return existing.result;
    const controller = new AbortController();
    const result = Promise.resolve().then(() => {
      controller.signal.throwIfAborted();
      return start(url, controller.signal);
    }).finally(() => {
      if (pending.get(url)?.controller === controller) pending.delete(url);
    });
    pending.set(url, { controller, result });
    return result;
  };
  return { retain, load };
}


function knownMeshLength(response: Response): number | undefined {
  const coding = response.headers.get("content-encoding");
  if (response.type !== "basic" && response.type !== "default") return undefined;
  if (coding && coding.trim().toLowerCase() !== "identity") return undefined;
  const length = response.headers.get("content-length");
  if (!length || !/^\d+$/u.test(length)) return undefined;
  const bytes = Number(length);
  return Number.isSafeInteger(bytes) && bytes > 0 ? bytes : undefined;
}

const MESH_BUFFER_RESERVE_LIMIT = 128 * 1024 * 1024;
const MESH_BUFFER_GROWTH_BYTES = 256 * 1024;

function reserveMeshBuffer(limit: number): ArrayBuffer | undefined {
  if (limit > MESH_BUFFER_RESERVE_LIMIT || typeof ArrayBuffer.prototype.transferToFixedLength !== "function") return undefined;
  try {
    const buffer = new ArrayBuffer(0, { maxByteLength: limit });
    return buffer.resizable ? buffer : undefined;
  } catch {
    return undefined;
  }
}

async function readMeasuredBody(
  body: ReadableStream<Uint8Array>,
  total: number,
  report: (read: number) => void,
): Promise<ArrayBuffer> {
  const reader = body.getReader();
  let buffer = reserveMeshBuffer(total);
  const chunks: Uint8Array[] = [];
  let length = 0;
  try {
    while (true) {
      const result = await reader.read();
      if (result.done) break;
      const next = length + result.value.byteLength;
      if (buffer && next <= total) {
        if (next > buffer.byteLength) {
          buffer.resize(Math.min(total, Math.ceil(next / MESH_BUFFER_GROWTH_BYTES) * MESH_BUFFER_GROWTH_BYTES));
        }
        new Uint8Array(buffer).set(result.value, length);
      } else {
        if (buffer) {
          chunks.push(new Uint8Array(buffer, 0, length));
          buffer = undefined;
        }
        chunks.push(result.value);
      }
      length = next;
      report(length);
    }
    if (buffer) return buffer.transferToFixedLength(length);
    const combined = new Uint8Array(length);
    let position = 0;
    for (const chunk of chunks) {
      combined.set(chunk, position);
      position += chunk.byteLength;
    }
    return combined.buffer;
  } catch (error) {
    await reader.cancel(error).catch(() => undefined);
    throw error;
  } finally { reader.releaseLock(); }
}

/** 📦️ Fetches a mesh body through a shared HTTP request and measures known identity transfers. */
export function worldHttpMeshTransfers(abandon?: (url: string) => void, request: typeof fetch = globalThis.fetch) {
  const active = new Map<string, { key: string; read: number; total: number }>();
  const owned = ownedWorldMeshRequests(async (url, signal): Promise<MeshTransfer> => {
    const response = await request(url, { signal });
    signal.throwIfAborted();
    if (!response.ok) {
      void response.body?.cancel().catch(() => undefined);
      throw new WorldMeshHttpStatusError(response.status);
    }
    const total = knownMeshLength(response);
    let body: ArrayBuffer;
    if (total && response.body) {
      const progress = { key: url, read: 0, total };
      active.set(url, progress);
      worldMeshProgressEvents.update();
      try {
        body = await readMeasuredBody(response.body, total, read => {
          progress.read = read;
          worldMeshProgressEvents.update();
        });
      } finally {
        if (active.get(url) === progress) active.delete(url);
        worldMeshProgressEvents.update();
      }
    } else {
      body = await response.arrayBuffer();
    }
    signal.throwIfAborted();
    return { body, baseUrl: new URL(".", response.url || url).href, mediaType: response.headers.get("content-type") ?? "" };
  }, abandon);
  return { ...owned, progress: (url: string): WorldMeshDownload | undefined => active.get(url) };
}

/** 🎟️ Reads one shared resource only while its parent operation wants the result. */
export async function readWorldMeshDependency(
  transfers: ReturnType<typeof worldHttpMeshTransfers>,
  url: string,
  signal: AbortSignal,
): Promise<MeshTransfer> {
  signal.throwIfAborted();
  const release = transfers.retain(url);
  const stopped = Promise.withResolvers<never>();
  const cancel = () => stopped.reject(signal.reason);
  signal.addEventListener("abort", cancel, { once: true });
  try {
    return await Promise.race([transfers.load(url), stopped.promise]);
  } finally {
    signal.removeEventListener("abort", cancel);
    release();
  }
}

/** 🧊️ Shared short-lived, versioned compressed core transfers between a page and its workers. A caller supplying `verifiedLength` must provide a stream that fails unless it ends at that exact length. */
export function createTransientCoreCacheV1(origin: string, storage?: CacheStorage) {
  const name = "semio-transient-gzip-cores-v1", lifetime = 30 * 60_000, timeout = 30_000;
  const eligible = (url: string): boolean => {
    try { const parsed = new URL(url); return parsed.origin === origin && parsed.pathname.endsWith(".wasm.gz.bin") && parsed.searchParams.has("v") && !parsed.searchParams.has("h"); }
    catch { return false; }
  };
  const bounded = async <T>(work: Promise<T>, fallback: T): Promise<T> => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    try { return await Promise.race([work, new Promise<T>((resolve) => { timer = setTimeout(() => resolve(fallback), 5_000); })]); }
    finally { if (timer !== undefined) clearTimeout(timer); }
  };
  const open = async (): Promise<Cache | null> => { try { const available = storage ?? globalThis.caches; return available ? await bounded(available.open(name), null) : null; } catch { return null; } };
  const read = async (url: string): Promise<Response | undefined> => {
    if (!eligible(url)) return undefined;
    try {
      const cache = await open(), response = cache ? await bounded(cache.match(url), undefined) : undefined;
      if (!response) return undefined;
      if (Number(response.headers.get("x-semio-expires")) > Date.now()) return response;
      if (cache) await bounded(cache.delete(url), false);
    } catch {}
    return undefined;
  };
  const remove = async (url: string): Promise<void> => {
    if (!eligible(url)) return;
    try { const cache = await open(); if (cache) await bounded(cache.delete(url), false); } catch {}
  };
  const write = async (url: string, response: Response, signal: AbortSignal, progress: (bytes: number) => void, verifiedLength?: number): Promise<boolean> => {
    if (!eligible(url) || !response.ok || !response.body) return false;
    const cache = await open();
    if (!cache) return false;
    signal.throwIfAborted();
    void (async () => { try { for (const key of await cache.keys()) { const entry = await cache.match(key); if (entry && Number(entry.headers.get("x-semio-expires")) <= Date.now()) await cache.delete(key); } } catch {} })();
    const abort = new AbortController();
    let timer = setTimeout(() => abort.abort(), timeout);
    const reset = () => { clearTimeout(timer); timer = setTimeout(() => abort.abort(), timeout); };
    const combined = AbortSignal.any([signal, abort.signal]);
    try {
      const stream = response.body.pipeThrough(new TransformStream<Uint8Array, Uint8Array>({ transform(chunk, controller) { if (!combined.aborted) { reset(); progress(chunk.byteLength); controller.enqueue(chunk); } } }), { signal: combined });
      const headers = { "content-type": "application/octet-stream", "x-semio-expires": String(Date.now() + lifetime), ...verifiedLength !== undefined && Number.isSafeInteger(verifiedLength) && verifiedLength >= 0 ? { "x-semio-verified-length": String(verifiedLength) } : {} };
      const written = cache.put(url, new Response(stream, { headers })).then(() => true, () => false);
      void written.then((success) => { if (success && combined.aborted) void cache.delete(url).catch(() => undefined); });
      const stopped = new Promise<false>((resolve) => { if (combined.aborted) resolve(false); else combined.addEventListener("abort", () => resolve(false), { once: true }); });
      const result = await Promise.race([written, stopped]);
      signal.throwIfAborted();
      if (!result) abort.abort();
      return result;
    } finally { clearTimeout(timer); }
  };
  return { read, write, remove };
}

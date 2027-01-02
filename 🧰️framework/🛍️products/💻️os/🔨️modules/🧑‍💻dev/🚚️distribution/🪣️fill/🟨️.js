const RELEASE_CONTENT_TYPES_V1 = { html: "text/html; charset=utf-8", js: "text/javascript; charset=utf-8", mjs: "text/javascript; charset=utf-8", css: "text/css; charset=utf-8", json: "application/json", wasm: "application/wasm", svg: "image/svg+xml", png: "image/png", mp4: "video/mp4", glb: "model/gltf-binary", ico: "image/x-icon", woff: "font/woff", woff2: "font/woff2", otf: "font/otf", webmanifest: "application/manifest+json", ttf: "font/ttf", txt: "text/plain; charset=utf-8" };
const releaseContentTypeV1 = path => RELEASE_CONTENT_TYPES_V1[path.split(".").pop()] ?? "application/octet-stream";

const RELEASE_ALIAS_HTTP_FAILURES_V1 = new Set([404, 408, 410, 500, 502, 503, 504]);
class ReleaseAliasFailure extends Error {}

/**
 * 📄️ Release inventory fields the transfer reads.
 * @typedef {{ readonly path: string, readonly bytes: number, readonly sha256: string, readonly content?: { readonly bytes: number, readonly sha256: string } }} FillFile
 */
/**
 * 🫧️ A new response body for each consumer.
 * @typedef {(path?: string) => Response} FreshResponse
 */
/**
 * 🛫️ One transfer shared by its current subscribers.
 * @typedef {{ path: string, abort: AbortController, priority: string, run: (signal: AbortSignal) => Promise<FreshResponse | void>, listeners: Set<{ progress(bytes: number): void, available(factory: FreshResponse): void }>, promise: Promise<FreshResponse | void> | null, available?: FreshResponse }} FillFlight
 */

/** 📍️ Addresses the bytes actually verified, in the cache shared by release generations. */
const releaseBodyKeyV1 = (base, representation) => new URL(`__semio/${representation.sha256}/${representation.bytes}`, base).href;

/** 📚️ Finds only a cached representation explicitly admitted by this release file. */
const matchReleaseBodyV1 = (store, base, file, signal) => {
  const primary = store.match(releaseBodyKeyV1(base, file));
  return file.content ? primary.then(response => response ?? (signal?.aborted ? undefined : store.match(releaseBodyKeyV1(base, file.content)))) : primary;
};

/**
 * 🪣️ Fills a release inventory with resumable, cancellable transfers and progress in inventory bytes.
 * The available callback receives a fresh-body factory before cache publication, and the verified callback follows publication.
 * @template {FillFile} File
 * @param {{ readonly files: readonly File[] }} release
 * @param {{
 *   store: { match(key: string): Promise<Response | undefined>, put(key: string, response: Response, fresh: FreshResponse): Promise<void> },
 *   base: string | URL,
 *   signal?: AbortSignal,
 *   progress?: (step: { done: number, total: number, path: string }) => void,
 *   fetchFile?: (url: string, options: RequestInit & { signal: AbortSignal }) => Promise<Response>,
 *   lanes?: number,
 *   priority?: RequestInit["priority"],
 *   largestFirst?: boolean,
 *   flights?: Map<string, Map<string, FillFlight>>,
 *   onAvailable?: (file: File, fresh: FreshResponse) => void,
 *   onVerified?: (file: File, fresh: FreshResponse) => void
 * }} options
 */
export async function fillReleaseV1(release, { store, base, signal, progress, fetchFile = fetch, lanes = 4, priority = "auto", largestFirst = false, flights, onAvailable, onVerified }) {
  const total = release.files.reduce((sum, file) => sum + file.bytes, 0);
  let done = 0;
  const hex = async bytes => [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
  const identity = file => [releaseBodyKeyV1(base, file), file.content ? releaseBodyKeyV1(base, file.content) : null];
  const aliases = new Map();
  for (const file of release.files) {
    const id = JSON.stringify(identity(file));
    const group = aliases.get(id);
    if (group) group.push(file);
    else aliases.set(id, [file]);
  }
  const queue = [...aliases.values()];
  if (largestFirst) queue.sort((a, b) => b[0].bytes - a[0].bytes);
  const controller = new AbortController();
  const stop = controller.signal;
  const abortReason = source => source.reason === undefined ? new DOMException("Aborted", "AbortError") : source.reason;
  const relay = () => controller.abort(abortReason(signal));
  const checkAbort = source => { if (source.aborted) throw abortReason(source); };
  const waitForResponse = async (open, signal) => {
    let cancel;
    try {
      return await new Promise((resolve, reject) => {
        cancel = () => reject(abortReason(signal));
        signal.addEventListener("abort", cancel, { once: true });
        checkAbort(signal);
        Promise.resolve(open()).then(response => {
          if (signal.aborted) void response?.body?.cancel().catch(() => undefined);
          else resolve(response);
        }, reject);
      });
    } finally { signal.removeEventListener("abort", cancel); }
  };
  const transferBytes = async (file, stop, report) => {
    const controller = new AbortController(), signal = controller.signal;
    let idle;
    const touch = () => {
      clearTimeout(idle);
      idle = setTimeout(() => controller.abort(new ReleaseAliasFailure("release.transfer-idle " + file.path)), 30000);
    };
    const relayAbort = () => controller.abort(abortReason(stop));
    stop.addEventListener("abort", relayAbort, { once: true });
    if (stop.aborted) relayAbort();
    try {
      const url = new URL(file.path.split("/").map(encodeURIComponent).join("/"), base).href;
      touch();
      const response = await waitForResponse(() => fetchFile(url, { cache: "no-cache", signal, priority }), signal);
      if (!response.ok || !response.body) {
        void response.body?.cancel().catch(() => undefined);
        const Failure = RELEASE_ALIAS_HTTP_FAILURES_V1.has(response.status) ? ReleaseAliasFailure : Error;
        throw new Failure("release.fetch-failed " + response.status + " " + file.path);
      }
      touch();
      const reader = response.body.getReader();
      const cancel = () => { void reader.cancel(signal.reason).catch(() => undefined); };
      signal.addEventListener("abort", cancel, { once: true });
      if (signal.aborted) cancel();
      try {
        const alternate = file.content?.bytes ?? file.bytes;
        const limit = Math.max(file.bytes, alternate);
        let buffer = new Uint8Array(Math.min(file.bytes, alternate)), length = 0;
        for (let next = await reader.read(); !next.done; next = await reader.read()) {
          checkAbort(signal);
          if (next.value.byteLength === 0) continue;
          touch();
          const end = length + next.value.byteLength;
          if (end > limit) throw new ReleaseAliasFailure("release.digest-mismatch " + file.path);
          if (end > buffer.byteLength) {
            const larger = new Uint8Array(limit);
            larger.set(buffer.subarray(0, length));
            buffer = larger;
          }
          buffer.set(next.value, length);
          length = end;
          report(file, length);
        }
        checkAbort(signal);
        if (length !== file.bytes && length !== file.content?.bytes) throw new ReleaseAliasFailure("release.digest-mismatch " + file.path);
        return buffer.subarray(0, length);
      } catch (error) {
        if (!signal.aborted) void reader.cancel().catch(() => undefined);
        throw error;
      } finally {
        signal.removeEventListener("abort", cancel);
        reader.releaseLock();
      }
    } catch (error) {
      checkAbort(signal);
      throw error;
    } finally {
      clearTimeout(idle);
      stop.removeEventListener("abort", relayAbort);
    }
  };
  const download = async (file, stop, report, available) => {
    checkAbort(stop);
    const cached = await waitForResponse(() => matchReleaseBodyV1(store, base, file, stop), stop);
    void cached?.body?.cancel().catch(() => undefined);
    checkAbort(stop);
    if (cached) return report(file, file.bytes);
    const bytes = await transferBytes(file, stop, report);
    const length = bytes.byteLength, digest = await hex(bytes);
    const representation = length === file.bytes && digest === file.sha256 ? file
      : file.content && length === file.content.bytes && digest === file.content.sha256 ? file.content : undefined;
    if (!representation) throw new ReleaseAliasFailure("release.digest-mismatch " + file.path);
    checkAbort(stop);
    const snapshot = new Blob([bytes]);
    const verifiedResponse = (path = file.path) => new Response(snapshot, { headers: { "content-type": releaseContentTypeV1(path) } });
    available(verifiedResponse);
    await store.put(releaseBodyKeyV1(base, representation), verifiedResponse(), verifiedResponse);
    checkAbort(stop);
    report(file, file.bytes);
    return verifiedResponse;
  };
  const one = async (file, report) => {
    const available = factory => onAvailable?.(file, factory);
    if (!flights) return download(file, stop, report, available);
    checkAbort(stop);
    const id = JSON.stringify(identity(file));
    let group = flights.get(id);
    if (!group) flights.set(id, group = new Map());
    const forget = owned => {
      if (group.get(owned.path) === owned) group.delete(owned.path);
      if (group.size === 0 && flights.get(id) === group) flights.delete(id);
    };
    let entry = group.get(file.path);
    if (!entry) {
      for (const candidate of group.values()) {
        if (candidate.available) { entry = candidate; break; }
      }
    }
    const run = owned => signal => download(file, signal, (_file, bytes) => {
      for (const listener of [...owned.listeners]) listener.progress(bytes);
    }, factory => {
      owned.available = factory;
      for (const listener of [...owned.listeners]) listener.available(factory);
    });
    if (!entry) {
      entry = { path: file.path, abort: new AbortController(), priority, run: undefined, listeners: new Set(), promise: null, available: undefined };
      const owned = entry;
      owned.run = run(owned);
      group.set(file.path, owned);
      owned.promise = Promise.resolve().then(async () => {
        for (;;) {
          const controller = owned.abort, transfer = owned.run;
          try { return await transfer(controller.signal); }
          catch (error) { if (controller === owned.abort) throw error; }
        }
      }).finally(() => forget(owned));
    } else if (entry.path === file.path && !entry.available && entry.priority === "low" && priority !== "low") {
      const previous = entry.abort;
      entry.abort = new AbortController();
      entry.priority = priority;
      entry.run = run(entry);
      previous.abort();
    }
    const owned = entry;
    return new Promise((resolve, reject) => {
      let finished = false;
      const listener = {
        progress(bytes) { try { report(file, bytes); } catch (error) { finish(error); } },
        available(factory) { try { available(() => factory(file.path)); } catch (error) { finish(error); } },
      };
      const finish = (error, verified) => {
        if (finished) return;
        finished = true;
        stop.removeEventListener("abort", cancel);
        owned.listeners.delete(listener);
        if (!owned.listeners.size && group.get(owned.path) === owned) { forget(owned); owned.abort.abort(); }
        if (error === undefined) resolve(verified && (() => verified(file.path))); else reject(error);
      };
      const cancel = () => finish(abortReason(stop));
      owned.listeners.add(listener);
      stop.addEventListener("abort", cancel, { once: true });
      if (stop.aborted) cancel();
      else if (owned.available) listener.available(owned.available);
      owned.promise.then(verified => finish(undefined, verified), error => finish(error));
    });
  };
  const fillGroup = async group => {
    let highWater = 0;
    const report = (file, bytes) => {
      const completed = Math.min(bytes, file.bytes);
      if (completed > highWater) {
        done += (completed - highWater) * group.length;
        highWater = completed;
      }
      progress?.({ done, total, path: file.path });
    };
    for (const [index, file] of group.entries()) {
      try {
        const verified = await one(file, report);
        checkAbort(stop);
        if (verified) onVerified?.(file, verified);
        return;
      } catch (error) {
        checkAbort(stop);
        if (!(error instanceof ReleaseAliasFailure) || index === group.length - 1) throw error;
      }
    }
  };
  let nextGroup = 0;
  const lane = async () => {
    while (nextGroup < queue.length) await fillGroup(queue[nextGroup++]);
  };
  signal?.addEventListener("abort", relay, { once: true });
  if (signal?.aborted) relay();
  try {
    await Promise.all(Array.from({ length: lanes }, lane));
    checkAbort(stop);
  } catch (error) {
    controller.abort(error);
    throw error;
  } finally {
    signal?.removeEventListener("abort", relay);
  }
  return { total };
}

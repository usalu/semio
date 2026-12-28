/** 📥️ Loads a packed core: verified parts from Cache Storage or the network, several at a time and resumed where a connection broke, one gzip stream in part order, streaming compilation, progress and cancel on a broadcast channel.
 * @see ../🧬️schema/🔣️.json
 * @see ../🟦️.ts */
export const PACKED_LOAD_SCOPE_PREFIX = "semio-packed:";

export type PackedPartV1 = { readonly path: string; readonly bytes: number; readonly sha256: string };
export type PackedFileV1 = { readonly path: string; readonly bytes: number; readonly sha256: string; readonly encoding: "gzip"; readonly encodedBytes: number; readonly parts: readonly PackedPartV1[] };
export type PackedLoadStage = "loading" | "unpacking" | "preparing" | "ready" | "failed" | "cancelled";
export type PackedLoadCode = "missing" | "corrupt" | "incomplete" | "network" | "insecure" | "compile" | "cancelled";
export type PackedLoadEvent = { readonly kind: "load"; readonly file: string; readonly stage: PackedLoadStage; readonly loadedBytes: number; readonly totalBytes: number; readonly unpackedBytes: number; readonly sizeBytes: number; readonly code?: PackedLoadCode; readonly part?: string };
export type PackedLoadCommand = { readonly kind: "cancel" };
export type PackedLoaderPolicyV1 = { readonly manifestFile: string; readonly manifestSchema: string; readonly channel: string; readonly cachePrefix: string; readonly parallelParts: number; readonly attempts: number; readonly retryDelayMs: number; readonly stallMs: number; readonly cacheReadMs: number };

/** 🧊️ The loader of one realm; `load` answers `null` when the build's manifest does not list the URL. Where `compile` refuses a sound stream,
 * `collected` gets the whole core as one buffer, filled by a second pass over the parts (from the cache where there is one).
 * Self-contained on purpose: the generated shard worker embeds this function's source text. */
export function createPackedCoreLoaderV1(policy: PackedLoaderPolicyV1, scope?: string, assetRoot = "/") {
  const running = new Set<AbortController>();
  let channel: BroadcastChannel | undefined, writes = 0, pruning = false;
  const manifests = new Map<string, ReturnType<typeof readManifest>>();

  function fault(code: PackedLoadCode, part?: string, cause?: unknown) {
    return Object.assign(new Error("packed-core." + code + (part ? ": " + part : ""), { cause }), { code, part });
  }

  async function readManifest(url: URL) {
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    const signal = AbortSignal.timeout(policy.stallMs);
    const response = await fetch(url.href, { cache: "no-cache", signal }).catch((error) => {
      throw fault("network", policy.manifestFile, error);
    });
    if (response.status === 404) return null;
    if (!response.ok) throw fault("network", policy.manifestFile);
    if (!(response.headers.get("content-type") ?? "").includes("json")) return null;
    const value = await response.json().catch((error) => {
      throw fault(error instanceof SyntaxError ? "corrupt" : "network", policy.manifestFile, error);
    });
    if (value?.schema !== policy.manifestSchema || !Array.isArray(value.files)) throw fault("corrupt", policy.manifestFile);
    return value.files as readonly PackedFileV1[];
  }

  function interruptible<T>(work: Promise<T>, signal: AbortSignal, timeout?: number): Promise<T> {
    return new Promise<T>((resolve, reject) => {
      let timer: ReturnType<typeof setTimeout> | undefined;
      const finish = () => { signal.removeEventListener("abort", abort); if (timer !== undefined) clearTimeout(timer); };
      const abort = () => { finish(); reject(signal.reason); };
      if (signal.aborted) { void work.catch(() => undefined); abort(); return; }
      signal.addEventListener("abort", abort, { once: true });
      if (timeout !== undefined) timer = setTimeout(() => { finish(); reject(new Error("cache timeout")); }, timeout);
      work.then((value) => { finish(); resolve(value); }, (error) => { finish(); reject(error); });
    });
  }

  async function verified(bytes: Uint8Array, part: PackedPartV1) {
    if (!globalThis.crypto?.subtle) throw fault("insecure", part.path);
    const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes as Uint8Array<ArrayBuffer>));
    return Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("") === part.sha256;
  }

  function listen() {
    if (channel || !scope || typeof BroadcastChannel !== "function") return;
    channel = new BroadcastChannel(policy.channel + ":" + scope);
    channel.onmessage = (event: MessageEvent) => { if (event.data?.kind === "cancel") for (const controller of running) controller.abort(); };
  }

  async function compileEntry<Module>(base: URL, entry: PackedFileV1, controller: AbortController, compile: (response: Response) => Promise<Module>, collected?: (bytes: Uint8Array) => Promise<Module>): Promise<Module> {
    const { signal } = controller;
    let cacheUsable = true;
    const optional = async <T>(work: Promise<T>): Promise<T | undefined> => {
      try { return await interruptible(work, signal, Math.min(policy.stallMs, policy.cacheReadMs)); }
      catch (error) { signal.throwIfAborted(); cacheUsable = false; return undefined; }
    };
    let cache: Cache | undefined;
    let stage: PackedLoadStage = "loading", loadedBytes = 0, unpackedBytes = 0, reportedAt = 0, failure: unknown;
    const report = (force: boolean, code?: PackedLoadCode, part?: string) => {
      if ((signal.aborted && stage !== "cancelled") || (!force && Date.now() - reportedAt < 100)) return;
      reportedAt = Date.now();
      channel?.postMessage({ kind: "load", file: entry.path, stage, loadedBytes, totalBytes: entry.encodedBytes, unpackedBytes, sizeBytes: entry.bytes, code, part } satisfies PackedLoadEvent);
    };
    const unpack = async <Result>(use: (unpacked: ReadableStream<Uint8Array>) => Promise<Result>): Promise<Result> => {
      const halt = new AbortController(), stopped = halt.signal, drop = () => halt.abort();
      signal.addEventListener("abort", drop);
      stage = "loading";
      loadedBytes = unpackedBytes = 0;
      failure = undefined;
      const pause = (milliseconds: number) => new Promise<void>((resolve, reject) => {
        const wake = () => { clearTimeout(timer); reject(stopped.reason); };
        const timer = setTimeout(() => { stopped.removeEventListener("abort", wake); resolve(); }, milliseconds);
        stopped.addEventListener("abort", wake, { once: true });
      });
      const readPart = async (part: PackedPartV1): Promise<Uint8Array> => {
        const url = new URL(part.path.split("/").map(encodeURIComponent).join("/"), base);
        url.searchParams.set("h", part.sha256.slice(0, 32));
        const cacheKey = new URL("/" + policy.cachePrefix + encodeURIComponent(part.sha256), base).href;
        const hit = cache && cacheUsable ? await optional(cache.match(cacheKey)) : undefined;
        if (hit) {
          const held = await optional(hit.arrayBuffer());
          if (held?.byteLength === part.bytes) {
            const kept = new Uint8Array(held);
            if (await verified(kept, part)) { loadedBytes += kept.length; report(false); return kept; }
          }

        }
        const bytes = new Uint8Array(part.bytes);
        let filled = 0, reached = 0, idle = 0, refetched = false;
        const restart = () => { loadedBytes -= filled; filled = 0; };
        for (;;) {
          stopped.throwIfAborted();
          const attempt = new AbortController(), drop = () => attempt.abort();
          stopped.addEventListener("abort", drop);
          let stall = setTimeout(drop, policy.stallMs), overflow = false, status = 0, broken: unknown;
          try {
            const response = await fetch(url.href, { signal: attempt.signal, cache: filled ? "no-store" : refetched ? "reload" : "default", headers: filled ? { Range: `bytes=${filled}-` } : {} });
            status = response.status;
            if (response.status === 404) throw fault("missing", part.path);
            if (response.status === 206 ? !response.headers.get("content-range")?.startsWith(`bytes ${filled}-`) : response.status !== 200) { restart(); throw new Error("status " + response.status); }
            if (response.status === 200) restart();
            const reader = response.body!.getReader();
            for (let read = await reader.read(); !read.done; read = await reader.read()) {
              clearTimeout(stall);
              stall = setTimeout(drop, policy.stallMs);
              if (filled + read.value.length > part.bytes) { overflow = true; await reader.cancel(); break; }
              bytes.set(read.value, filled);
              filled += read.value.length;
              loadedBytes += read.value.length;
              report(false);
            }
          } catch (error) {
            stopped.throwIfAborted();
            if ((error as { code?: string }).code === "missing") throw error;
            broken = status === 416 ? undefined : error;
          } finally {
            clearTimeout(stall);
            stopped.removeEventListener("abort", drop);
          }
          if (overflow || filled === part.bytes) {
            if (!overflow && await verified(bytes, part)) {
              if (cache && cacheUsable && writes < policy.parallelParts) {
                writes += 1;
                void cache.put(cacheKey, new Response(bytes)).catch(() => undefined).finally(() => { writes -= 1; });
              }
              return bytes;
            }
            if (refetched) throw fault("corrupt", part.path);
            refetched = true;
            restart();
            reached = 0;
            continue;
          }
          if (filled > reached) { reached = filled; idle = 0; }
          else if ((idle += 1) >= policy.attempts) throw fault(broken ? "network" : "incomplete", part.path, broken);
          await pause(policy.retryDelayMs * 2 ** idle);
        }
      };
      report(true);
      const ahead: Promise<Uint8Array>[] = [];
      let next = 0;
      const packed = new ReadableStream<Uint8Array>({
        async pull(stream) {
          try {
            signal.throwIfAborted();
            while (next < entry.parts.length && ahead.length < policy.parallelParts) {
              const read = readPart(entry.parts[next++]!);
              read.catch(() => undefined);
              ahead.push(read);
            }
            if (!ahead.length) { stage = "unpacking"; report(true); stream.close(); return; }
            stream.enqueue(await ahead.shift()!);
          } catch (error) {
            failure = error;
            throw error;
          }
        },
      }, { highWaterMark: 0 });
      const unpacked = packed.pipeThrough(new DecompressionStream("gzip") as unknown as ReadableWritablePair<Uint8Array, Uint8Array>).pipeThrough(new TransformStream<Uint8Array, Uint8Array>({
        transform(chunk, stream) {
          if (chunk.byteLength > entry.bytes - unpackedBytes) throw (failure = fault("corrupt", entry.path));
          unpackedBytes += chunk.byteLength;
          report(false);
          stream.enqueue(chunk);
        },
        flush() {
          if (unpackedBytes !== entry.bytes) throw (failure = fault("corrupt", entry.path));
          stage = "preparing";
          report(true);
        },
      }));
      try {
        return await interruptible(use(unpacked), signal);
      } finally {
        halt.abort();
        signal.removeEventListener("abort", drop);
      }
    };
    const collect = async (unpacked: ReadableStream<Uint8Array>) => {
      const bytes = new Uint8Array(entry.bytes), reader = unpacked.getReader();
      let filled = 0;
      for (let read = await reader.read(); !read.done; read = await reader.read()) {
        if (filled + read.value.length > bytes.length) throw (failure = fault("corrupt", entry.path));
        bytes.set(read.value, filled);
        filled += read.value.length;
      }
      return bytes;
    };
    try {
      cache = typeof caches === "undefined" ? undefined : await optional(caches.open(policy.cachePrefix + entry.sha256));
      let module: Module;
      try {
        module = await unpack((unpacked) => compile(new Response(unpacked, { headers: { "Content-Type": "application/wasm" } })));
      } catch (error) {
        if (!collected || failure || signal.aborted) throw error;
        module = await interruptible(collected(await unpack(collect)), signal);
      }
      signal.throwIfAborted();
      stage = "ready";
      report(true);
      return module;
    } catch (error) {
      const found = signal.aborted ? fault("cancelled") : ((failure ?? error) as { code?: PackedLoadCode; part?: string });
      const typed = found.code ? (found as ReturnType<typeof fault>) : fault("compile", undefined, found);
      stage = typed.code === "cancelled" ? "cancelled" : "failed";
      report(true, typed.code, typed.part);
      throw typed;
    }
  }

  async function prune(files: readonly PackedFileV1[]) {
    if (typeof caches === "undefined") return;
    const kept = new Set(files.map((file) => policy.cachePrefix + file.sha256));
    for (const name of await caches.keys()) if (name.startsWith(policy.cachePrefix) && !kept.has(name)) await caches.delete(name);
  }

  return {
    async load<Module>(coreUrl: string, compile: (response: Response) => Promise<Module>, collected?: (bytes: Uint8Array) => Promise<Module>): Promise<Module | null> {
      const core = new URL(coreUrl), base = new URL(assetRoot, core);
      const directory = decodeURIComponent(base.pathname), path = decodeURIComponent(core.pathname);
      if (!path.startsWith(directory)) return null;
      const relativePath = path.slice(directory.length);
      listen();
      const controller = new AbortController();
      running.add(controller);
      let started = false, entry: PackedFileV1 | undefined;
      try {
        const url = new URL(policy.manifestFile, base), key = url.href;
        let manifest = manifests.get(key);
        if (!manifest) {
          manifest = readManifest(url).catch((error) => { manifests.delete(key); throw error; });
          manifests.set(key, manifest);
        }
        const files = await interruptible(manifest, controller.signal);
        if (!files) return null;
        entry = files.find((file) => file.path === relativePath);
        if (!entry) return null;
        const found = entry;
        const run = () => { started = true; return compileEntry(url, found, controller, compile, collected); };
        const unguarded = (refusal: unknown) => (!controller.signal.aborted && (refusal as { name?: string }).name === "SecurityError" ? run() : Promise.reject(refusal));
        channel?.postMessage({ kind: "load", file: entry.path, stage: "loading", loadedBytes: 0, totalBytes: entry.encodedBytes, unpackedBytes: 0, sizeBytes: entry.bytes } satisfies PackedLoadEvent);
        const module = typeof navigator !== "undefined" && navigator.locks ? await (navigator.locks.request(policy.cachePrefix + entry.sha256, { signal: controller.signal }, run) as Promise<Module>).catch(unguarded) : await run();
        if (!pruning) {
          pruning = true;
          void prune(files).catch(() => undefined).finally(() => { pruning = false; });
        }
        return module;
      } catch (error) {
        if (!started && controller.signal.aborted) {
          if (entry) channel?.postMessage({ kind: "load", file: entry.path, stage: "cancelled", loadedBytes: 0, totalBytes: entry.encodedBytes, unpackedBytes: 0, sizeBytes: entry.bytes, code: "cancelled" } satisfies PackedLoadEvent);
          throw fault("cancelled");
        }
        if (!entry && error instanceof Error && "code" in error && (error.code === "network" || error.code === "corrupt")) {
          channel?.postMessage({ kind: "load", file: relativePath, stage: "failed", loadedBytes: 0, totalBytes: 0, unpackedBytes: 0, sizeBytes: 0, code: error.code, part: policy.manifestFile } satisfies PackedLoadEvent);
        }
        throw error;
      } finally {
        running.delete(controller);
      }
    },
    close(): void { channel?.close(); },
  };
}

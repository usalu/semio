export function createShardCoreWriteOwner({ maxBytes = 64 * 1024 * 1024, maxEntryBytes = 48 * 1024 * 1024, maxEntries = 4, maxChunks = 2048, schedule = task => setTimeout(task, 0) } = {}) {
  let bytes = 0, entries = 0, running = false, scheduled = false;
  const queue = [], idleWaiters = [];
  const notifyIdle = () => { if (!running && !scheduled && queue.length === 0 && entries === 0) while (idleWaiters.length) idleWaiters.shift()(); };
  const pump = () => {
    if (running || scheduled || queue.length === 0) return;
    scheduled = true;
    try { schedule(async () => {
      scheduled = false;
      if (running) return;
      const task = queue.shift();
      if (!task) { notifyIdle(); return; }
      running = true;
      try {
        if (!task.signal?.aborted) {
          const chunks = task.chunks;
          let index = 0;
          const body = new ReadableStream({
            pull(controller) { if (index < chunks.length) controller.enqueue(chunks[index++]); else controller.close(); },
          });
          await task.cache.put(task.url, new Response(body, { status: task.status, statusText: task.statusText, headers: task.headers }));
          const keys = await task.cache.keys();
          const excess = Math.max(0, keys.length - 4);
          const protectedUrls = new Set([task.url, ...queue.map(item => item.url)]);
          const candidates = keys.filter(key => !protectedUrls.has(key.url)).slice(0, excess);
          for (const key of candidates) await task.cache.delete(key);
        }
      } catch {} finally {
        bytes -= task.size;
        entries--;
        running = false;
        pump();
        notifyIdle();
      }
    }); } catch {
      scheduled = false;
      for (const task of queue.splice(0)) { bytes -= task.size; entries--; task.chunks.length = 0; }
      notifyIdle();
    }
  };
  return {
    capture(url, cache, response, signal) {
      const declared = Number(response.headers.get('content-length'));
      if (signal?.aborted || entries >= maxEntries || !Number.isSafeInteger(declared) || declared <= 0 || declared > maxEntryBytes || declared > maxBytes || !response.body) return;
      entries++;
      let held = 0, active = true;
      const chunks = [];
      const release = () => {
        if (!active) return;
        active = false;
        chunks.length = 0;
        bytes -= held;
        held = 0;
        entries--;
        notifyIdle();
      };
      const transformed = response.body.pipeThrough(new TransformStream({
        transform(chunk, controller) {
          if (active) {
            if (!(chunk instanceof Uint8Array) || signal?.aborted || chunks.length >= maxChunks || held + chunk.byteLength > declared || held + chunk.byteLength > maxEntryBytes || bytes + chunk.byteLength > maxBytes) release();
            else {
              const amount = chunk.byteLength;
              bytes += amount;
              held += amount;
              try { chunks.push(new Uint8Array(chunk)); } catch { release(); }
            }
          }
          controller.enqueue(chunk);
        },
      }));
      const stream = new Response(transformed, { status: response.status, statusText: response.statusText, headers: response.headers });
      return {
        response: stream,
        abort: release,
        commit() {
          if (!active) return;
          if (signal?.aborted || held !== declared) { release(); return; }
          active = false;
          queue.push({ url, cache, signal, size: held, chunks, status: response.status, statusText: response.statusText, headers: response.headers });
          pump();
        },
      };
    },
    idle() { return !running && !scheduled && queue.length === 0 && entries === 0 ? Promise.resolve() : new Promise(resolve => idleWaiters.push(resolve)); },
    snapshot() { return { bytes, entries, queued: queue.length, running, scheduled }; },
  };
}

export async function compileShardCoreDetached(url, origin, owner, fetchCore = globalThis.fetch, openCache = () => globalThis.caches.open('semio-component-cores-v1'), compileCore = defaultCompile, signal) {
  const hasNoStore = header => {
    if (!header) return false;
    let start = 0, quoted = false, escaped = false;
    for (let index = 0; index <= header.length; index++) {
      const character = header[index];
      if (index === header.length || (character === ',' && !quoted)) {
        const item = header.slice(start, index).trim(), equals = item.indexOf('=');
        if ((equals < 0 ? item : item.slice(0, equals)).trim().toLowerCase() === 'no-store') return true;
        start = index + 1;
        continue;
      }
      if (escaped) { escaped = false; continue; }
      if (quoted && character === '\\') { escaped = true; continue; }
      if (character === '"') quoted = !quoted;
    }
    return false;
  };
  const core = new URL(url);
  const revision = core.searchParams.get('h');
  const revisioned = revision !== null && /^[a-f0-9]{32}$/u.test(revision);
  const cache = revisioned && core.origin === origin ? await openCache().catch(() => undefined) : undefined;
  const cached = await cache?.match(url).catch(() => undefined);
  if (cached && !hasNoStore(cached.headers.get('cache-control'))) {
    try { return await compileCore(cached, core, url); } catch { await cache?.delete(url).catch(() => false); }
  } else if (cached) void cached.body?.cancel().catch(() => {});
  const response = await fetchCore(url, { cache: cached ? 'reload' : revisioned ? 'force-cache' : 'default' });
  const capture = cache && response.ok && !response.redirected && (response.type === 'basic' || response.type === 'default') && !hasNoStore(response.headers.get('cache-control')) ? owner.capture(url, cache, response, signal) : undefined;
  try {
    const module = await compileCore(capture?.response ?? response, core, url);
    capture?.commit();
    return module;
  } catch (error) {
    capture?.abort();
    throw error;
  }
}

export function defaultCompile(response, core, url) {
  if (!response.ok || !response.body) throw new Error('Component core fetch failed (' + response.status + '): ' + url);
  if (!core.pathname.endsWith('.wasm.gz.bin')) return WebAssembly.compileStreaming(response);
  const bytes = response.body.pipeThrough(new DecompressionStream('gzip'));
  return WebAssembly.compileStreaming(new Response(bytes, { headers: { 'Content-Type': 'application/wasm' } }));
}

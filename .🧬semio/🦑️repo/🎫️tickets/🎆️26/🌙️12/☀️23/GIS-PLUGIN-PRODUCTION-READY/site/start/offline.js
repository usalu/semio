/** 🛟 Keeps the site usable without a connection. Versioned bundles are served from cache when available. Other requests go to the network first, with cache fallback for connection failures and temporary server errors. A visited page can open from cache while the origin is slow. FILES is filled in when the site is assembled. https://developer.mozilla.org/docs/Web/API/Service_Worker_API */
const FILES = new Set([]);
const CACHE = "semio-gis-offline";
const PAGE_NETWORK_WAIT_MS = 1500;
const PAGE_BACKGROUND_REFRESH_MS = 15000;
const MAX_PREVIOUS_ASSETS = 128;
const VERSIONED_ASSET = /^\/assets\/(?:entry|chunk|asset)-[A-Za-z0-9_-]{8}\.[a-z0-9]+$/;
const TEMPORARY_FAILURES = new Set([500, 502, 503, 504]);

function own(url) {
  try {
    const { origin, pathname } = new URL(url, location.origin);
    if (origin !== location.origin) return;
    const decoded = decodeURIComponent(pathname);
    const directory = decoded.endsWith("/index.html") ? decoded.slice(0, -"index.html".length) : decoded + "/";
    if (FILES.has(directory)) return encodeURI(directory);
    if (FILES.has(decoded)) return encodeURI(decoded);
  } catch {
    return;
  }
}

const mark = (response) => response?.headers.get("etag") ?? response?.headers.get("last-modified") ?? "";

const writes = new Map();

/** 📥️ Serializes writes while requests overlap and keeps the newest successful network copy. */
function cacheWriter(path, prefetch = false) {
  let state = writes.get(path);
  if (!state) {
    state = { users: 0, order: 0, committed: 0, tail: Promise.resolve() };
    writes.set(path, state);
  }
  state.users += 1;
  const order = ++state.order;
  let pending;
  return {
    keep(response) {
      pending = state.tail.then(async () => {
        const cache = await caches.open(CACHE);
        const known = await cache.match(path);
        if (order < state.committed || (prefetch && known) || (known && mark(known) && mark(known) === mark(response))) {
          void response.body?.cancel().catch(() => undefined);
        } else {
          await cache.put(path, response);
        }
        if (!prefetch) state.committed = Math.max(state.committed, order);
      }).catch(() => undefined);
      state.tail = pending;
    },
    async close() {
      await pending;
      state.users -= 1;
      if (state.users === 0) writes.delete(path);
    },
  };
}

addEventListener("install", () => skipWaiting());
addEventListener("activate", (event) => event.waitUntil((async () => {
  const cache = await caches.open(CACHE);
  const previous = [];
  for (const request of await cache.keys()) {
    if (own(request.url)) continue;
    if (VERSIONED_ASSET.test(new URL(request.url).pathname)) previous.push(request);
    else await cache.delete(request);
  }
  for (const request of previous.slice(0, Math.max(0, previous.length - MAX_PREVIOUS_ASSETS))) {
    await cache.delete(request);
  }
  await clients.claim();
})()));

addEventListener("fetch", (event) => {
  const request = event.request;
  const { origin, pathname } = new URL(request.url);
  if (origin !== location.origin || !["GET", "HEAD"].includes(request.method) || request.headers.has("range")) return;
  const path = own(request.url);
  const versioned = VERSIONED_ASSET.test(pathname);
  const cachedPath = path ?? (versioned ? pathname : undefined);
  event.respondWith((async () => {
    const readCached = () => caches.open(CACHE).then((cache) => cache.match(cachedPath)).catch(() => undefined);
    const forMethod = (response) => request.method === "HEAD"
      ? new Response(null, { headers: response.headers })
      : response;
    const prefersNetwork = ["reload", "no-cache", "no-store"].includes(request.cache);
    const cacheFirst = versioned && !prefersNetwork;
    if (cacheFirst) {
      const known = await readCached();
      if (known) return forMethod(known);
    }
    const refresh = path?.endsWith("/") && !prefersNetwork ? new AbortController() : undefined;
    let writeComplete;
    const network = (async () => {
      const writer = path && request.method === "GET" ? cacheWriter(path) : undefined;
      try {
        let response, failure;
        try {
          const signal = refresh && AbortSignal.any([request.signal, refresh.signal]);
          response = await fetch(request, signal && { signal });
          if (writer && response.status === 200) writer.keep(response.clone());
          if (!TEMPORARY_FAILURES.has(response.status)) return response;
        } catch (error) {
          failure = error;
        }
        const known = cachedPath && !cacheFirst && await readCached();
        if (known) return forMethod(known);
        if (response) return response;
        if (!path) return new Response(null, { status: 404 });
        throw failure;
      } finally {
        if (writer) {
          writeComplete = writer.close();
          event.waitUntil(writeComplete);
        }
      }
    })();
    if (!refresh) return network;

    let timer;
    const fallback = new Promise((resolve) => {
      timer = setTimeout(async () => {
        const known = await readCached();
        if (known) resolve({ response: forMethod(known), cached: true });
      }, PAGE_NETWORK_WAIT_MS);
    });
    const first = Promise.race([network.then((response) => ({ response, cached: false })), fallback]);
    event.waitUntil(first.then(async ({ cached }) => {
      if (!cached) return;
      const deadline = setTimeout(() => refresh.abort(), PAGE_BACKGROUND_REFRESH_MS);
      try {
        const response = await network;
        void response.body?.cancel().catch(() => undefined);
        await writeComplete;
      } finally {
        clearTimeout(deadline);
      }
    }).catch(() => undefined));
    try {
      return (await first).response;
    } finally {
      clearTimeout(timer);
    }
  })());
});

const warming = new Map();

function warm(cache, path) {
  const active = warming.get(path);
  if (active) return active;
  const pending = (async () => {
    if (await cache.match(path)) return;
    const response = await fetch(path, { cache: "force-cache" });
    if (response.status === 200) {
      const writer = cacheWriter(path, true);
      writer.keep(response);
      await writer.close();
    }
  })().catch(() => undefined).finally(() => warming.delete(path));
  warming.set(path, pending);
  return pending;
}

/** 🧺️ Keeps first-visit resources that loaded before the service worker took control. */
addEventListener("message", (event) => {
  if (!Array.isArray(event.data?.loaded)) return;
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    const paths = [...new Set(event.data.loaded.filter((url) => typeof url === "string").map(own).filter(Boolean))];
    for (let start = 0; start < paths.length; start += 4) {
      await Promise.all(paths.slice(start, start + 4).map((path) => warm(cache, path)));
    }
    event.source?.postMessage({ kept: (await cache.keys()).length });
  })());
});

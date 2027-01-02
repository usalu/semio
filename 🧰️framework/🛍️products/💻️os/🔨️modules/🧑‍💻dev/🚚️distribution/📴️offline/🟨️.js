/** 📴️ Service worker of a published release. The release step prefixes `RELEASE` and `fillReleaseV1`. A first visit installs with the files a start needs and stores the rest in the background or on first use; an update installs only when every file is stored. One version is served, verified by digest, so a changed site is never mixed in; it touches no storage but the `semio-content-` cache. */
const CONTENT = "semio-content-v2";
const BASE = new URL("./", self.location.href);
const FILES = new Map(RELEASE.files.map(file => [file.path, file]));
const install = new AbortController();
const flights = new Map();
const windows = async () => (await self.clients.matchAll({ type: "window", includeUncontrolled: true })).filter(client => client.url.startsWith(BASE.href));

const unavailableCache = new Error("release.cache-unavailable");
const tabsUnavailable = new Error("release.tabs-unavailable");
const activationUnavailable = new Error("release.activation-request-unavailable");
class CacheWriteRefusal extends Error {
  constructor(verifiedResponse) {
    super("release.cache-write-refused");
    this.verifiedResponse = verifiedResponse;
  }
}
/** ⏳️ Bounds a native browser operation that has no cancellation input. */
const bounded = async (run, milliseconds, unavailable) => {
  let timer;
  const deadline = new Promise((_, reject) => {
    timer = setTimeout(() => reject(unavailable), milliseconds);
  });
  try { return await Promise.race([run(), deadline]); }
  finally { clearTimeout(timer); }
};
const boundedCache = (run, milliseconds) => bounded(run, milliseconds, unavailableCache);
const cacheOperation = async run => {
  try { return await boundedCache(run, 3000); }
  catch { throw unavailableCache; }
};
let openingCache, retryCacheAt = 0;
const contentStore = async () => {
  if (!openingCache && Date.now() < retryCacheAt && self.navigator?.onLine !== false) throw unavailableCache;
  const store = await (openingCache ??= boundedCache(() => caches.open(CONTENT), 3000).then(cache => {
    retryCacheAt = 0;
    return cache;
  }).catch(() => {
    retryCacheAt = Date.now() + 3000;
    throw unavailableCache;
  }).finally(() => { openingCache = undefined; }));
  return {
    match: key => cacheOperation(() => store.match(key)),
    async put(key, response, verifiedResponse) {
      try { await boundedCache(() => store.put(key, response), 10000); }
      catch { throw new CacheWriteRefusal(verifiedResponse); }
    },
  };
};

const starting = () => {
  const needed = RELEASE.files.filter(file => file.start);
  return self.registration.active || !needed.length ? RELEASE.files : needed;
};

const advisoryWindows = () => bounded(windows, 3000, tabsUnavailable).catch(error => {
  console.warn(error);
  return [];
});
const postAdvisory = (client, message) => {
  try { client?.postMessage(message); }
  catch (error) { console.warn(error); }
};

const fill = async () => {
  let clients, pending, last = 0;
  const report = message => {
    if (!install.signal.aborted) for (const client of clients) postAdvisory(client, message);
  };
  const discovery = advisoryWindows().then(windows => {
    clients = windows;
    if (pending) report(pending);
    pending = undefined;
  });
  await fillReleaseV1({ files: starting() }, {
    store: await contentStore(), base: BASE, signal: install.signal, flights,
    largestFirst: !self.registration.active,
    progress: ({ done, total }) => {
      if (done === last || (done < total && done - last < 1048576)) return;
      last = done;
      const message = { type: "semio.progress", done, total };
      if (clients) report(message);
      else pending = message;
    },
  }).catch(error => {
    pending = undefined;
    throw error;
  });
  await discovery;
  install.signal.throwIfAborted();
};

const clientKey = client => client.id ?? client;
const scopedRequester = client => client?.url?.startsWith(BASE.href);
const tell = async (message, current = () => true, requesters) => {
  const clients = await advisoryWindows();
  if (!current()) return false;
  if (requesters) for (const client of requesters.values()) postAdvisory(client, message);
  for (const client of clients) if (!requesters?.has(clientKey(client))) postAdvisory(client, message);
  return true;
};
let misses = 0, missing;
const notifyMissing = () => {
  misses++;
  return missing ??= tell({ type: "semio.cache-miss" }).catch(error => console.warn(error)).finally(() => { missing = undefined; });
};
const changed = error => /^release\.(?:digest-mismatch|fetch-failed (?:404|410)) /.test(error?.message ?? "");
let moving;
const moved = () => moving ??= (async () => {
  await tell({ type: "semio.stale" });
  await bounded(() => self.registration.update(), 15000, new Error("release.update-check-timeout"));
})().catch(error => console.warn(error)).finally(() => { moving = undefined; });

/** 📏️ Resolves the one byte interval supported by the cached representation. */
const byteRange = (value, size) => {
  const match = /^bytes=(\d*)-(\d*)$/iu.exec(value ?? "");
  if (!match || (!match[1] && !match[2])) return undefined;
  const start = match[1] ? Number(match[1]) : Math.max(0, size - Number(match[2]));
  const end = match[1] && match[2] ? Math.min(Number(match[2]), size - 1) : size - 1;
  return start > end ? null : { start, end };
};

/** 🎬️ Streams an inclusive byte interval from a verified cached body. */
const sliceBody = (body, start, end) => {
  const reader = body.getReader();
  let offset = 0, closed = false;
  const stop = reason => {
    if (closed) return;
    closed = true;
    const pending = reader.cancel(reason).catch(() => undefined);
    reader.releaseLock();
    return pending;
  };
  return new ReadableStream({
    async pull(controller) {
      try {
        while (!closed) {
          const { value, done } = await reader.read();
          if (closed) return;
          if (done) throw new Error("release.incomplete-range");
          const lower = Math.max(0, start - offset), upper = Math.min(value.byteLength, end + 1 - offset);
          offset += value.byteLength;
          if (lower < upper) controller.enqueue(value.slice(lower, upper));
          if (offset > end) {
            controller.close();
            void stop();
          }
          if (lower < upper || closed) return;
        }
      } catch (error) {
        if (closed) return;
        controller.error(error);
        void stop(error);
      }
    },
    cancel: stop,
  });
};

/** 🗣️ Supplies pinned HEAD metadata or a verified GET body with a range when the length is exact. */
const answered = async (request, file, background) => {
  if (request.method === "HEAD") return typed(new Response(null), file);
  const range = file.content || request.headers.has("if-range") ? undefined : byteRange(request.headers.get("range"), file.bytes);
  if (range === null) return new Response(null, { status: 416, headers: {
    "accept-ranges": "bytes", "content-length": "0", "content-range": "bytes */" + file.bytes,
  } });
  const response = await served(file, background);
  if (response.type === "error") return response;
  if (!range || !response.body) return response;
  const { start, end } = range;
  const partial = new Response(sliceBody(response.body, start, end), { status: 206, headers: response.headers });
  partial.headers.set("content-range", `bytes ${start}-${end}/${file.bytes}`);
  partial.headers.set("content-length", String(end - start + 1));
  return partial;
};

const typed = (response, file) => {
  const result = new Response(response.body, response);
  result.headers.set("content-type", releaseContentTypeV1(file.path));
  if (!file.content) {
    result.headers.set("content-length", String(file.bytes));
    result.headers.set("accept-ranges", "bytes");
  }
  return result;
};

const reportFailure = (error, background) => {
  if (changed(error)) background(moved());
};

const online = new Map();
const fetchOnline = async (file, background) => {
  let makeResponse;
  try {
    await fillReleaseV1({ files: [file] }, {
      base: BASE, lanes: 1,
      store: { match: async () => undefined, put: async (_key, _value, verified) => { makeResponse = verified; } },
    });
  } catch (error) { reportFailure(error, background); }
  return makeResponse;
};

/** 🌐️ Shares a pinned transfer when CacheStorage is unavailable and gives each request its own body. */
const verifiedOnline = async (file, background) => {
  const pending = online.get(file) ?? fetchOnline(file, background).finally(() => online.delete(file));
  online.set(file, pending);
  const makeResponse = await pending;
  return makeResponse ? typed(makeResponse(), file) : Response.error();
};

const served = async (file, background) => {
  let noticed = false, downloaded;
  const notice = () => {
    if (!noticed) background(notifyMissing());
    noticed = true;
  };
  try {
    const store = await contentStore();
    const hit = await matchReleaseBodyV1(store, BASE, file);
    if (hit) return typed(hit, file);
    notice();
    let startResponse;
    const available = new Promise(resolve => { startResponse = resolve; });
    const writing = fillReleaseV1({ files: [file] }, { store, base: BASE, flights, onAvailable: (_file, verified) => {
      downloaded = verified;
      startResponse();
    } });
    background(writing.catch(() => undefined));
    await Promise.race([available, writing]);
    if (downloaded) return typed(downloaded(), file);
    const response = await matchReleaseBodyV1(store, BASE, file);
    return response ? typed(response, file) : await verifiedOnline(file, background);
  } catch (error) {
    if (error instanceof CacheWriteRefusal) return typed(error.verifiedResponse(), file);
    if (error === unavailableCache) {
      notice();
      return downloaded ? typed(downloaded(), file) : await verifiedOnline(file, background);
    }
    reportFailure(error, background);
    return Response.error();
  }
};

let resting;
let refillControl, refillNotice, refillClients, refillPhase, refillPaused = false, resumeOnReconnect = false;
const fillOffline = async signal => {
  refillPhase = "active";
  refillNotice = undefined;
  let fetched = false, pendingProgress, notices = Promise.resolve();
  const active = () => !signal.aborted;
  const report = message => {
    notices = notices.then(async () => {
      if (!active()) return;
      if (await tell(message, () => {
        if (message === pendingProgress) pendingProgress = undefined;
        return active();
      }, refillClients)) refillNotice = message;
    }).catch(error => console.warn(error));
  };
  const stopped = options => {
    refillPhase = "stopped";
    return tell({ type: "semio.rest-stopped", ...options }, active, refillClients);
  };
  try {
    for (let attempt = 0; attempt < 2 && active(); attempt++) {
      const version = misses;
      let last = 0;
      await fillReleaseV1(RELEASE, {
        store: await contentStore(), base: BASE, lanes: 2, priority: "low", flights, signal,
        fetchFile: (url, options) => {
          if (!fetched) report({ type: "semio.rest-started" });
          fetched = true;
          return fetch(url, options);
        },
        progress: ({ done, total }) => {
          if (!active() || !fetched || done === last || (done < total && done - last < 1048576)) return;
          last = done;
          if (pendingProgress) pendingProgress.done = done;
          else report(pendingProgress = { type: "semio.rest-progress", done, total });
        },
      });
      await notices;
      if (!active()) return;
      if (missing) await missing;
      if (!active()) return;
      if (await tell({ type: "semio.ready", fetched }, () => active() && misses === version, refillClients)) {
        refillNotice = undefined;
        return;
      }
    }
    refillNotice = undefined;
    if (active()) await stopped();
  } catch (error) {
    await notices;
    refillNotice = undefined;
    if (!active()) return;
    console.warn(error);
    const storage = error === unavailableCache || error instanceof CacheWriteRefusal;
    if (!await stopped(storage ? { storage: true } : undefined)) return;
    if (changed(error)) await moved();
    else return error?.name === "TypeError" || /^release\.(?:transfer-idle|fetch-failed (?:408|429|5\d\d)) /.test(error?.message ?? "");
  }
};
const rememberRequester = (clients, client) => {
  if (scopedRequester(client)) clients.set(clientKey(client), client);
};
const refillPausedNotice = requesters => tell({ type: "semio.rest-cancelled" }, undefined, requesters).catch(error => console.warn(error));
const rest = (reconnected = false, resume = false, client) => {
  if (resume) {
    retryCacheAt = 0;
    refillPaused = false;
  }
  if (refillPaused) {
    const requesters = new Map();
    rememberRequester(requesters, client);
    return refillPausedNotice(requesters);
  }
  if (resting) {
    if (resume && refillPhase === "stopped") refillPhase = "retry";
    if (refillControl.signal.aborted || (resume && refillPhase === "retry")) {
      return resting.then(() => {
        if (!refillPaused) return rest(reconnected, false, client);
      });
    }
    rememberRequester(refillClients, client);
    resumeOnReconnect ||= reconnected;
    if (refillNotice && scopedRequester(client)) postAdvisory(client, refillNotice);
    return resting;
  }
  refillClients = new Map();
  rememberRequester(refillClients, client);
  const control = refillControl = new AbortController();
  resting = (async () => {
    try {
      if (await fillOffline(control.signal) && resumeOnReconnect && refillPhase !== "retry" && !control.signal.aborted) await fillOffline(control.signal);
    } finally {
      if (control.signal.aborted) await refillPausedNotice(refillClients);
      resumeOnReconnect = false;
      refillControl = refillNotice = refillClients = refillPhase = resting = undefined;
    }
  })();
  return resting;
};
const pauseRefill = async client => {
  if (refillControl) {
    rememberRequester(refillClients, client);
    refillPaused = true;
    refillControl.abort();
    await resting;
  }
};

const prepared = (client, signal) => new Promise((resolve, reject) => {
  const { port1, port2 } = new MessageChannel();
  const finish = (saved, error = new Error("release.tab-not-saved")) => {
    signal.removeEventListener("abort", stop);
    port1.onmessage = null;
    port1.close();
    if (saved) resolve();
    else reject(error);
  };
  const stop = () => finish(false);
  signal.addEventListener("abort", stop, { once: true });
  port1.onmessage = event => finish(event.data === true);
  try {
    client.postMessage({ type: "semio.prepare" }, [port2]);
  } catch (error) {
    port2.close();
    finish(false, error);
  }
});

let updating;
const update = () => updating ??= (async () => {
  const pending = new AbortController();
  let timer;
  const deadline = new Promise((_, reject) => {
    timer = setTimeout(() => reject(tabsUnavailable), 30000);
  });
  const checkTabs = async () => {
    const clients = await windows().catch(() => { throw tabsUnavailable; });
    pending.signal.throwIfAborted();
    await Promise.all(clients.map(client => prepared(client, pending.signal)));
  };
  try {
    await Promise.race([checkTabs(), deadline]);
  } finally {
    clearTimeout(timer);
    pending.abort();
  }
  try { await bounded(() => self.skipWaiting(), 4000, activationUnavailable); }
  catch { throw activationUnavailable; }
})().catch(error => {
  updating = undefined;
  throw error;
});

self.addEventListener("install", event => event.waitUntil(fill()));
/** 🧹️ Hands off clients without deleting content another release may already have verified. */
const activate = () => bounded(() => self.clients.claim(), 5000, new Error("release.client-claim-timeout")).catch(error => console.warn(error));
self.addEventListener("activate", event => event.waitUntil(activate()));
self.addEventListener("message", event => {
  if (event.data?.type === "semio.cancel") install.abort();
  if (event.data?.type === "semio.rest") event.waitUntil(rest(event.data.reconnected === true, event.data.resume === true, event.source));
  if (event.data?.type === "semio.rest-cancel") event.waitUntil(pauseRefill(event.source));
  if (event.data?.type !== "semio.update") return;
  event.waitUntil(update().catch(error => postAdvisory(event.source, {
    type: "semio.update-refused", requestId: event.data.requestId,
    unavailable: error === tabsUnavailable, activation: error === activationUnavailable,
  })));
});
/** 🧭️ Gives a deep link a verified shell when the hosting origin cannot answer promptly. */
const navigationReply = async (request, shell) => {
  const pending = Promise.resolve().then(() => fetch(request));
  const discard = response => void response.body?.cancel().catch(() => undefined);
  try {
    const response = await bounded(() => pending, 5000, new Error("release.navigation-timeout"));
    if (response.status !== 404) return response;
    discard(response);
  } catch {
    void pending.then(discard, () => undefined);
  }
  return shell();
};

self.addEventListener("fetch", event => {
  const url = new URL(event.request.url);
  if (!["GET", "HEAD"].includes(event.request.method) || url.origin !== BASE.origin || !url.pathname.startsWith(BASE.pathname)) return;
  let path;
  try { path = decodeURIComponent(url.pathname.slice(BASE.pathname.length)); } catch { return; }
  if (path === "semio-release.json") {
    const response = event.request.method === "HEAD"
      ? new Response(null, { headers: { "content-type": releaseContentTypeV1(path) } })
      : Response.json(RELEASE);
    return event.respondWith(response);
  }
  const respond = answer => {
    const tasks = [];
    const response = answer(task => tasks.push(task));
    event.waitUntil(response.catch(() => undefined).then(() => Promise.all(tasks)));
    event.respondWith(response);
  };
  const file = FILES.get(path === "" ? "index.html" : path);
  if (file) return respond(background => answered(event.request, file, background));
  const fallback = FILES.get("404.html");
  if (event.request.mode === "navigate" && fallback) {
    respond(background => navigationReply(event.request, () => answered(event.request, fallback, background)));
  }
});

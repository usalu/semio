/** 📴️ Service worker of a published release. The release step prefixes `RELEASE` and `fillReleaseV1`. A first visit installs with the files a start needs and stores the rest in the background or on first use; an update installs only when every file is stored. One version is served, verified by digest, so a changed site is never mixed in; it touches no storage but the `semio-content-` cache. */
const CONTENT = "semio-content-v1";
const BASE = new URL("./", self.location.href);
const FILES = new Map(RELEASE.files.map(file => [file.path, file]));
const install = new AbortController();
const key = file => new URL("__semio/" + file.sha256, BASE).href;
const windows = () => self.clients.matchAll({ type: "window", includeUncontrolled: true });

const starting = () => {
  const needed = RELEASE.files.filter(file => file.start);
  return self.registration.active || !needed.length ? RELEASE.files : needed;
};

const fill = async () => {
  const clients = await windows();
  let last = 0;
  await fillReleaseV1({ files: starting() }, {
    store: await caches.open(CONTENT), base: BASE, signal: install.signal,
    progress: ({ done, total }) => {
      if (done < total && done - last < 1048576) return;
      last = done;
      for (const client of clients) client.postMessage({ type: "semio.progress", done, total });
    },
  });
};

const tell = async message => { for (const client of await windows()) client.postMessage(message); };
const changed = error => /release\.(digest-mismatch|fetch-failed)/.test(String(error));
const moved = async () => {
  await tell({ type: "semio.stale" });
  await self.registration.update();
};

/** 🗣️ A HEAD asks only whether the file is there, so it gets the headers of the stored file and works offline too. */
const answered = async (request, file) => {
  const response = await served(file);
  return request.method === "HEAD" && response.type !== "error" ? new Response(null, { status: response.status, headers: response.headers }) : response;
};

const served = async file => {
  const store = await caches.open(CONTENT);
  const hit = await store.match(key(file));
  if (hit) return hit;
  try {
    await fillReleaseV1({ files: [file] }, { store, base: BASE });
  } catch (error) {
    if (changed(error)) await moved().catch(() => undefined);
    return Response.error();
  }
  return await store.match(key(file)) ?? Response.error();
};

let resting;
const rest = () => resting ??= (async () => {
  let last = 0, fetched = false;
  try {
    await fillReleaseV1(RELEASE, {
      store: await caches.open(CONTENT), base: BASE, lanes: 2, priority: "low",
      fetchFile: (url, options) => { fetched = true; return fetch(url, options); },
      progress: ({ done, total }) => {
        if (!fetched || (done < total && done - last < 1048576)) return;
        last = done;
        void tell({ type: "semio.rest-progress", done, total });
      },
    });
    await tell({ type: "semio.ready", fetched });
  } catch (error) {
    console.warn(error);
    await tell({ type: "semio.rest-stopped" });
    if (changed(error)) await moved();
  } finally {
    resting = undefined;
  }
})();

const prepared = client => new Promise((resolve, reject) => {
  const channel = new MessageChannel();
  const timer = setTimeout(() => reject(new Error("release.tab-not-saved")), 30000);
  channel.port1.onmessage = event => { clearTimeout(timer); event.data === true ? resolve() : reject(new Error("release.tab-not-saved")); };
  client.postMessage({ type: "semio.prepare" }, [channel.port2]);
});

self.addEventListener("install", event => event.waitUntil(fill()));
self.addEventListener("activate", event => event.waitUntil((async () => {
  const store = await caches.open(CONTENT), wanted = new Set(RELEASE.files.map(key));
  for (const request of await store.keys()) if (!wanted.has(request.url)) await store.delete(request);
  await self.clients.claim();
})()));
self.addEventListener("message", event => {
  if (event.data?.type === "semio.cancel") install.abort();
  if (event.data?.type === "semio.rest") event.waitUntil(rest());
  if (event.data?.type !== "semio.update") return;
  event.waitUntil((async () => {
    try {
      await Promise.all((await windows()).map(prepared));
      await self.skipWaiting();
    } catch (error) {
      event.source?.postMessage({ type: "semio.update-refused" });
    }
  })());
});
self.addEventListener("fetch", event => {
  const url = new URL(event.request.url);
  if (!["GET", "HEAD"].includes(event.request.method) || url.origin !== BASE.origin || !url.pathname.startsWith(BASE.pathname)) return;
  let path;
  try { path = decodeURIComponent(url.pathname.slice(BASE.pathname.length)); } catch { return; }
  if (path === "semio-release.json") return event.respondWith(Response.json(RELEASE));
  const file = FILES.get(path === "" ? "index.html" : path);
  if (file) return event.respondWith(answered(event.request, file));
  if (event.request.mode === "navigate") event.respondWith(fetch(event.request).catch(() => served(FILES.get("404.html"))));
});

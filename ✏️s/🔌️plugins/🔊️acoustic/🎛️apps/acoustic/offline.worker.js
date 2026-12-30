const scope = new URL(self.registration.scope);
const prefix = "semio-acoustic-shell:" + scope.href + ":";
const cacheName = prefix + release.version;
const index = new URL("./index.html", scope);
const assets = new Map(release.assets.map(({ path, integrity }) => [new URL(path, scope).href, integrity]));

async function installShell() {
  const requests = Array.from(assets, ([href, integrity]) => new Request(href, { cache: "reload", integrity }));
  const responses = await Promise.all(requests.map((request) => fetch(request)));
  if (!responses.every((response) => response.ok)) throw new Error("Acoustic shell download failed.");
  const cache = await caches.open(cacheName);
  try {
    for (const [index, response] of responses.entries()) await cache.put(requests[index], response);
  } catch (error) {
    await caches.delete(cacheName);
    throw error;
  }
}

async function activateShell() {
  const names = await caches.keys();
  await Promise.all(names.filter((name) => name.startsWith(prefix) && name !== cacheName).map((name) => caches.delete(name)));
  await self.clients.claim();
}

async function responseFor(request, href) {
  const cache = await caches.open(cacheName);
  return (await cache.match(href, { ignoreVary: true })) ?? fetch(request);
}

self.addEventListener("install", (event) => {
  event.waitUntil(installShell());
});

self.addEventListener("activate", (event) => {
  event.waitUntil(activateShell());
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== scope.origin) return;
  if (request.mode === "navigate" && (url.pathname === scope.pathname || url.pathname === index.pathname)) {
    event.respondWith(responseFor(request, index.href));
  } else if (assets.has(url.href)) {
    event.respondWith(responseFor(request, url.href));
  }
});

(async () => {
  const resources = performance.getEntriesByType("resource").map((entry) => new URL(entry.name));
  const cached = "caches" in window ? (await (await caches.open("procedural-site")).keys()).map((request) => decodeURIComponent(new URL(request.url).pathname)) : [];
  return {
    address: location.href,
    lang: document.documentElement.lang,
    title: document.title,
    worker: navigator.serviceWorker?.controller?.scriptURL ?? null,
    foreignOrigins: [...new Set(resources.filter((url) => !["data:", "blob:"].includes(url.protocol) && url.origin !== location.origin).map((url) => url.origin))],
    cores: resources.filter((url) => url.pathname.includes(".wasm.gz.bin")).map((url) => decodeURIComponent(url.pathname)),
    cached,
    overflowX: document.documentElement.scrollWidth > innerWidth,
    progress: document.querySelector("progress")?.getAttribute("aria-valuetext") ?? null,
    alert: document.querySelector('[role="alert"]')?.textContent ?? null,
  };
})();

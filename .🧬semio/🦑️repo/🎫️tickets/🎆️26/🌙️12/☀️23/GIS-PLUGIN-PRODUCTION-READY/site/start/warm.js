/** 🧺️ Saves first-visit boot resources after the app can be used. */
navigator.serviceWorker?.register("/offline.js").then(() => navigator.serviceWorker.ready).then(({ active }) => {
  const runtime = [];
  const warm = (assets) => active?.postMessage({
    loaded: ["/", location.pathname, "/preview/map.jpg", "/preview/terrain.jpg",
      ...assets, ...performance.getEntriesByType("resource").map((entry) => entry.name)],
  });
  const boot = document.getElementById("semio-boot");
  if (!boot) {
    warm(runtime);
    return;
  }
  warm(runtime.filter((path) => path.endsWith("/🔣️.json")));
  const watch = new MutationObserver(() => {
    if (boot.isConnected) return;
    watch.disconnect();
    warm(runtime);
  });
  watch.observe(document.body, { childList: true });
}).catch(() => undefined);

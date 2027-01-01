/** 🧺️ Saves first-visit boot resources after the app can be used. */
navigator.serviceWorker?.register("/offline.js").then(() => navigator.serviceWorker.ready).then(({ active }) => {
  const runtime = [];
  const warm = () => {
    const prefetch = navigator.connection?.saveData ? [] : ["/", "/preview/map.jpg", "/preview/terrain.jpg", ...runtime];
    active?.postMessage({
      loaded: [location.pathname, ...prefetch, ...performance.getEntriesByType("resource").map((entry) => entry.name)],
    });
  };
  const boot = document.getElementById("semio-boot");
  if (!boot) {
    warm();
    return;
  }
  const watch = new MutationObserver(() => {
    if (boot.isConnected) return;
    watch.disconnect();
    warm();
  });
  watch.observe(document.body, { childList: true });
}).catch(() => undefined);

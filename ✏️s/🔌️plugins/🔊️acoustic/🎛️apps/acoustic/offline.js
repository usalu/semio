if (navigator.serviceWorker) {
  const worker = new URL("./acoustic-sw.js", document.currentScript.src);
  navigator.serviceWorker.register(worker, { updateViaCache: "none" }).catch(() => undefined);
}

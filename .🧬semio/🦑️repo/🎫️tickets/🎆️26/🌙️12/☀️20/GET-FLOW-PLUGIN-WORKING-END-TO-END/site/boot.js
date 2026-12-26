/** 🚀️ The first page code of the static site: checks what the browser offers, fetches the program with visible progress, then starts the application. */
const SITE = /*SITE*/null;
const TEXTS = {
  en: { start: "Preparing {name}", load: "Loading the program", of: "of", cancel: "Cancel download", cancelled: "Download cancelled.", retry: "Try again", anyway: "Try anyway", failed: "{name} could not be loaded.", unsupported: "This browser cannot run {name}. It needs Chrome or Edge 137, Firefox 153, Safari 27 or newer.", storage: "This browser does not allow this website to store data, so no document could be kept. Leave private browsing or allow site data.", memory: "This device reports less than 4 GB of memory. {name} may not start." },
  de: { start: "{name} wird vorbereitet", load: "Programm wird geladen", of: "von", cancel: "Download abbrechen", cancelled: "Download abgebrochen.", retry: "Erneut versuchen", anyway: "Trotzdem versuchen", failed: "{name} konnte nicht geladen werden.", unsupported: "Dieser Browser kann {name} nicht ausführen. Nötig ist Chrome oder Edge 137, Firefox 153, Safari 27 oder neuer.", storage: "Dieser Browser erlaubt dieser Website nicht, Daten zu speichern. Es könnte kein Dokument behalten werden. Verlasse den privaten Modus oder erlaube Websitedaten.", memory: "Dieses Gerät meldet weniger als 4 GB Arbeitsspeicher. {name} startet möglicherweise nicht." },
};
const language = (navigator.languages ?? [navigator.language]).map((tag) => tag.slice(0, 2).toLowerCase()).find((tag) => tag in TEXTS);
const say = (tag, key) => TEXTS[tag][key].replaceAll("{name}", SITE.name);
const text = (key) => (language ? say(language, key) : `${say("en", key)} / ${say("de", key)}`);
const megabytes = (count) => `${(count / 1e6).toFixed(0)} MB`;

/** 🪧️ The progress panel over the page until the application takes over. */
function panel() {
  const root = document.createElement("div");
  root.id = "semio-loader";
  root.setAttribute("role", "status");
  root.style.cssText = "position:fixed;inset:0;z-index:2147483647;display:flex;flex-direction:column;gap:12px;align-items:center;justify-content:center;font:16px system-ui,sans-serif;background:Canvas;color:CanvasText;color-scheme:light dark;padding:24px;text-align:center";
  const label = document.createElement("div");
  const bar = document.createElement("progress");
  bar.style.width = "min(320px,80vw)";
  bar.setAttribute("aria-label", text("load"));
  root.append(label, bar);
  document.body.append(root);
  if (language) document.documentElement.lang = language;
  return { root, bar, say: (value) => { label.textContent = value; } };
}

/** 🔬️ The first missing requirement of this browser, or `null`: stack switching, the gzip decoder and writable storage. */
async function missing() {
  if (typeof WebAssembly?.Suspending !== "function" || typeof WebAssembly?.promising !== "function" || typeof DecompressionStream === "undefined") return "unsupported";
  try {
    await new Promise((resolve, reject) => { const request = indexedDB.open("semio-probe"); request.onsuccess = () => { request.result.close(); resolve(); }; request.onerror = () => reject(request.error); });
  } catch { return "storage"; }
  return null;
}

/** 🔘️ Adds one button to the panel. */
function button(view, label, run) {
  const element = document.createElement("button");
  element.textContent = label;
  element.style.cssText = "font:inherit;padding:8px 16px";
  element.onclick = run;
  view.root.append(element);
  return element;
}

/** 📥️ Fetches every part that is not yet cached and reports the bytes as they arrive. */
async function download(view, controller = new AbortController()) {
  const parts = [...new Map(SITE.files.flatMap((file) => file.parts).map((row) => [row.path, row])).values()];
  const total = parts.reduce((sum, row) => sum + row.bytes, 0);
  const cache = await globalThis.caches?.open("semio-parts").catch(() => null);
  const { signal } = controller;
  let next = 0;
  let received = 0;
  let lastShown = -Infinity;
  view.bar.max = Math.max(1, total);
  const show = (force = false) => {
    const now = performance.now();
    if (!force && now - lastShown < 100) return;
    lastShown = now;
    view.bar.value = received;
    view.say(`${text("load")}: ${megabytes(received)} ${text("of")} ${megabytes(total)}`);
  };
  const downloadParts = async () => {
    while (!signal.aborted && next < parts.length) {
      const row = parts[next++];
      if (await cache?.match(row.path).catch(() => undefined)) {
        received += row.bytes;
        show();
        continue;
      }
      const response = await fetch(row.path, { signal });
      if (!response.ok || !response.body) throw new Error(`${response.status} ${row.path}`);
      const reader = response.body.getReader();
      const chunks = [];
      let size = 0;
      for (let step = await reader.read(); !step.done; step = await reader.read()) {
        size += step.value.length;
        if (size > row.bytes) {
          await reader.cancel();
          throw new Error(`oversized ${row.path}`);
        }
        chunks.push(step.value);
        received += step.value.length;
        show();
      }
      if (size !== row.bytes) throw new Error(`incomplete ${row.path}`);
      await cache?.put(row.path, new Response(new Blob(chunks), { headers: { "content-type": "application/gzip" } })).catch(() => undefined);
    }
  };
  show(true);
  const workers = Array.from({ length: Math.min(4, parts.length) }, () => downloadParts());
  try {
    await Promise.all(workers);
    signal.throwIfAborted();
    show(true);
  } catch (error) {
    controller.abort(error);
    await Promise.allSettled(workers);
    throw error;
  }
}

/** ▶️ Loads and starts the application; a failure shows a retry button instead of a blank page. */
async function load(view) {
  const controller = new AbortController();
  let cancelled = false;
  const stop = button(view, text("cancel"), () => {
    cancelled = true;
    controller.abort();
  });
  try {
    view.say(text("start"));
    void navigator.storage?.persist?.().catch(() => false);
    await download(view, controller);
    stop.remove();
    view.bar.removeAttribute("value");
    view.say(text("start"));
    for (const source of SITE.entries) await import(source);
    view.root.remove();
  } catch (error) {
    stop.remove();
    if (cancelled) {
      view.say(text("cancelled"));
      button(view, text("retry"), (event) => { event.currentTarget.remove(); void load(view); });
      return;
    }
    console.error(error);
    view.say(`${text("failed")} ${error?.message ?? error}`);
    button(view, text("retry"), async () => { await globalThis.caches?.delete("semio-parts").catch(() => false); location.reload(); });
  }
}

/** 🚦️ Says honestly what is missing before any program byte is fetched. */
async function start() {
  const view = panel();
  const lack = await missing();
  if (lack) { view.bar.remove(); return view.say(text(lack)); }
  if (!(navigator.deviceMemory < 4)) return load(view);
  view.say(text("memory"));
  button(view, text("anyway"), (event) => { event.target.remove(); load(view); });
}
start();

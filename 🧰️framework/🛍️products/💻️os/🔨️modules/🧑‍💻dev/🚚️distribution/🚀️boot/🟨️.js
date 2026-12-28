/** 🚀️ Page boot of a published release. The release step prefixes `SITE` and `fillReleaseV1`. First visit: download what a start needs with progress, cancel and retry, start under the service worker and keep the rest for offline use in the background; later visits start at once and offer updates. */
const LOCALE_KEY = "ui.chrome.locale";
const TEXT = {
  en: { ...SITE.text.en, cancel: "Cancel", cancelled: "Download cancelled.", failed: "The download failed.", retry: "Try again", update: "A new version is ready.", reload: "Reload to update", updating: "Downloading an update", refused: "Another tab could not save yet. Try again.", licences: "Licences", unsupported: "This browser cannot run this editor. Use a current version of Chrome, Edge, Firefox or Safari.", dismiss: "Understood", saving: "Saving for offline use", ready: "Ready to use offline.", stale: "This page was updated on the server.", close: "Close", details: "Details", note: "About this preview", slow: "Starting is taking longer than usual. You can wait or reload the page; what you saved stays in this browser.", restart: "Reload" },
  de: { ...SITE.text.de, cancel: "Abbrechen", cancelled: "Download abgebrochen.", failed: "Der Download ist fehlgeschlagen.", retry: "Erneut versuchen", update: "Eine neue Version ist bereit.", reload: "Zum Aktualisieren neu laden", updating: "Eine Aktualisierung wird heruntergeladen", refused: "Ein anderer Tab konnte noch nicht speichern. Erneut versuchen.", licences: "Lizenzen", unsupported: "Dieser Browser kann diesen Editor nicht ausführen. Bitte eine aktuelle Version von Chrome, Edge, Firefox oder Safari verwenden.", dismiss: "Verstanden", saving: "Wird für die Nutzung ohne Netz gespeichert", ready: "Ohne Netz nutzbar.", stale: "Diese Seite wurde auf dem Server aktualisiert.", close: "Schließen", details: "Details", note: "Zu dieser Vorschau", slow: "Der Start dauert länger als üblich. Bitte warten oder die Seite neu laden; Gespeichertes bleibt in diesem Browser.", restart: "Neu laden" },
};
const BASE = new URL("./", import.meta.url);
const stored = () => { try { return localStorage.getItem(LOCALE_KEY); } catch { return null; } };
let locale = [stored(), ...(navigator.languages ?? [navigator.language])].map(tag => tag?.toLowerCase().split(/[-_]/)[0]).find(tag => tag in TEXT);
const say = name => locale ? TEXT[locale][name] : TEXT.en[name] + " / " + TEXT.de[name];
const panel = document.createElement("div");
panel.setAttribute("role", "region");
panel.style.cssText = "position:fixed;left:50%;bottom:1rem;transform:translateX(-50%);z-index:2147483647;max-width:calc(100vw - 2rem);box-sizing:border-box;padding:.75rem 1rem;border:1px solid;border-radius:.5rem;font:14px system-ui,sans-serif;display:flex;flex-wrap:wrap;gap:.5rem;align-items:center;justify-content:center";
let view = null;

/** 🎨️ Gives a box of this boot the colours of the program on the page: its theme once it is there, before that the page's (stored appearance, else the system's). */
const paint = node => {
  const { backgroundColor, color } = getComputedStyle(document.querySelector('[data-slot="layout"]') ?? document.body);
  const bare = backgroundColor === "transparent" || backgroundColor === "rgba(0, 0, 0, 0)";
  const [background, text] = !bare ? [backgroundColor, color] : matchMedia("(prefers-color-scheme: dark)").matches ? ["#001117", "#f7f3e3"] : ["#f7f3e3", "#001117"];
  Object.assign(node.style, { background, color: text });
};
const CONTROL = "border:1px solid;border-radius:.25rem;padding:.1rem .6rem;cursor:pointer;background:transparent;color:inherit;font:inherit";

const describe = () => {
  if (!locale) return;
  document.documentElement.lang = locale;
  document.title = TEXT[locale].title;
  document.querySelector('meta[name="description"]')?.setAttribute("content", TEXT[locale].description);
};
const choose = next => {
  locale = next;
  try { localStorage.setItem(LOCALE_KEY, next); } catch {}
  describe();
  render();
};
const button = (label, act) => {
  const element = document.createElement("button");
  element.type = "button";
  element.textContent = label;
  element.style.cssText = CONTROL;
  element.addEventListener("click", act);
  return element;
};
const render = () => {
  if (!view) return panel.remove();
  const status = document.createElement("span");
  status.setAttribute("role", view.alert ? "alert" : "status");
  status.textContent = say(view.text) + (view.total ? " " + (view.done / 1e6).toFixed(1) + " / " + (view.total / 1e6).toFixed(1) + " MB" : "");
  const items = [status];
  panel.style.bottom = view.quiet ? "2.5rem" : "1rem";
  panel.style.pointerEvents = view.quiet ? "none" : "auto";
  if (view.total || view.busy) {
    const bar = document.createElement("progress");
    if (view.total) {
      bar.max = view.total;
      bar.value = view.done;
    }
    bar.setAttribute("aria-label", say(view.text));
    items.push(bar);
  }
  if (view.action) items.push(button(say(view.action.label), view.action.run));
  if (view.quiet) return place(items);
  for (const [code, name] of [["en", "English"], ["de", "Deutsch"]]) {
    const choice = button(name, () => choose(code));
    choice.lang = code;
    choice.setAttribute("aria-pressed", String(locale === code));
    if (locale === code) choice.style.fontWeight = "700";
    items.push(choice);
  }
  const licences = document.createElement("a");
  licences.href = new URL("LICENSES.txt", BASE).href;
  licences.textContent = say("licences");
  licences.style.color = "inherit";
  items.push(licences);
  place(items);
};
const place = items => {
  panel.replaceChildren(...items);
  if (!panel.isConnected) document.body.append(panel);
  paint(panel);
};
const show = next => { view = next; render(); };
setInterval(() => { if (panel.isConnected) paint(panel); }, 400);

const release = async () => {
  const response = await fetch(new URL("semio-release.json", BASE), { cache: "no-cache" });
  if (!response.ok) throw new Error("release.manifest " + response.status);
  return response.json();
};

const download = manifest => new Promise(resolve => {
  const attempt = async () => {
    const control = new AbortController();
    const action = { label: "cancel", run: () => control.abort() };
    show({ text: "loading", done: 0, total: manifest.files.reduce((sum, file) => sum + file.bytes, 0), action });
    try {
      let last = 0;
      await fillReleaseV1(manifest, {
        store: await caches.open("semio-content-v1"), base: BASE, signal: control.signal,
        progress: ({ done, total }) => { if (done === total || done - last >= 262144) { last = done; show({ text: "loading", done, total, action }); } },
      });
      resolve();
    } catch (error) {
      console.error(error);
      show({ text: control.signal.aborted ? "cancelled" : "failed", action: { label: "retry", run: attempt } });
    }
  };
  attempt();
});

/** 🗄️ Whether this browser lets the page keep a release for offline use; a blocked or private store only costs that. */
const keeps = async () => {
  try {
    await caches.open("semio-content-v1");
    return "serviceWorker" in navigator;
  } catch (error) {
    console.warn(error);
    return false;
  }
};

/** 🧠️ Where the browser forbids web storage, the page keeps it in memory, so preferences last as long as the page does. */
const remember = () => {
  for (const name of ["localStorage", "sessionStorage"]) {
    try {
      void window[name].length;
    } catch {
      const items = new Map();
      Object.defineProperty(window, name, { configurable: true, value: { get length() { return items.size; }, key: index => [...items.keys()][index] ?? null, getItem: key => items.get(String(key)) ?? null, setItem: (key, value) => void items.set(String(key), String(value)), removeItem: key => void items.delete(String(key)), clear: () => items.clear() } });
    }
  }
};

const controlled = () => new Promise(resolve => {
  if (navigator.serviceWorker.controller) return resolve();
  navigator.serviceWorker.addEventListener("controllerchange", () => resolve(), { once: true });
  setTimeout(resolve, 10000);
});

const offer = registration => {
  const waiting = () => show({ text: "update", action: { label: "reload", run: () => registration.waiting?.postMessage({ type: "semio.update" }) } });
  const follow = worker => worker?.addEventListener("statechange", () => {
    if (worker.state === "installed" && navigator.serviceWorker.controller) waiting();
    if (worker.state === "redundant") show(null);
  });
  if (registration.waiting && navigator.serviceWorker.controller) waiting();
  follow(registration.installing);
  registration.addEventListener("updatefound", () => follow(registration.installing));
  navigator.serviceWorker.addEventListener("message", event => {
    const data = event.data;
    if (data?.type === "semio.progress" && registration.installing && navigator.serviceWorker.controller) show({ text: "updating", done: data.done, total: data.total, action: { label: "cancel", run: () => { registration.installing?.postMessage({ type: "semio.cancel" }); show(null); } } });
    if (data?.type === "semio.update-refused") show({ text: "refused", action: { label: "reload", run: () => registration.waiting?.postMessage({ type: "semio.update" }) } });
    if (data?.type === "semio.prepare") {
      const pending = [];
      window.dispatchEvent(new CustomEvent("semio:before-update", { detail: { waitUntil: promise => pending.push(promise) } }));
      Promise.all(pending).then(() => event.ports[0].postMessage(true), () => event.ports[0].postMessage(false));
    }
  });
  navigator.serviceWorker.startMessages();
};

/** 📚️ Asks the service worker to keep the whole release, shows how far it is and says when the page works offline, never earlier. */
const keepTheRest = () => {
  const quiet = () => !view || view.quiet;
  navigator.serviceWorker.addEventListener("message", event => {
    const data = event.data;
    if (data?.type === "semio.stale") show({ text: "stale", alert: true, action: { label: "reload", run: () => location.reload() } });
    if (data?.type === "semio.rest-progress" && quiet()) show({ text: "saving", done: data.done, total: data.total, quiet: true });
    if (data?.type === "semio.rest-stopped" && view?.text === "saving") show(null);
    if (data?.type !== "semio.ready") return;
    document.documentElement.dataset.semioOffline = "ready";
    if (data.fetched && quiet()) {
      show({ text: "ready", quiet: true });
      setTimeout(() => { if (view?.text === "ready") show(null); }, 6000);
    }
  });
  navigator.serviceWorker.startMessages();
  const ask = () => navigator.serviceWorker.ready.then(registration => registration.active?.postMessage({ type: "semio.rest" }));
  void ask();
  window.addEventListener("online", ask);
};

/** 🚧️ A preview says so in one line until the person closes it, once per version; a release says nothing. The line stays clear of the bars, the tool rail, the canvas centre and the open panels, never takes the focus and closes on Escape only while it has it. */
const announce = ({ kind, version }) => {
  if (kind !== "preview") return;
  const CLOSED = "semio.preview.closed";
  try { if (localStorage.getItem(CLOSED) === version) return; } catch {}
  const element = (tag, style) => {
    const made = document.createElement(tag);
    made.style.cssText = style;
    return made;
  };
  const note = element("div", "position:fixed;z-index:2147483646;box-sizing:border-box;padding:.25rem .5rem;border:1px solid;border-radius:.4rem;font:13px/1.35 system-ui,sans-serif;display:flex;flex-direction:column;gap:.25rem;max-height:60vh;overflow:auto");
  note.setAttribute("role", "note");
  note.dataset.semioPreview = "";
  const row = element("div", "display:flex;align-items:center;gap:.4rem;min-width:0"), line = element("span", "flex:1;min-width:0"), faults = element("div", "white-space:pre-line");
  const control = CONTROL + ";padding:0 .45rem;flex:none";
  const details = button("", () => { faults.hidden = !faults.hidden; place(); }), close = button("×", () => dismiss());
  details.style.cssText = close.style.cssText = control;
  const chrome = document.createElement("style");
  chrome.textContent = PREVIEW_CHROME_STYLE_V1;
  faults.hidden = true;
  row.append(line, details, close);
  note.append(chrome, row, faults);
  const boxes = selector => [...document.querySelectorAll(selector)].map(node => node.getBoundingClientRect()).filter(box => box.width && box.height);
  let spoken;
  const speak = () => {
    const language = document.documentElement.lang in TEXT ? document.documentElement.lang : locale;
    const word = name => language ? TEXT[language][name] : say(name);
    details.setAttribute("aria-expanded", String(!faults.hidden));
    if (spoken === language && line.textContent) return;
    spoken = language;
    line.textContent = word("preview");
    faults.textContent = word("previewFaults");
    details.textContent = word("details");
    close.setAttribute("aria-label", word("close"));
    note.setAttribute("aria-label", word("note"));
  };
  const place = () => {
    speak();
    paint(note);
    const narrow = innerWidth < 700, footer = boxes('[data-slot="footer"]')[0];
    line.style.cssText = "flex:1;min-width:0" + (narrow && faults.hidden ? ";white-space:nowrap;overflow:hidden;text-overflow:ellipsis" : "");
    line.title = line.textContent;
    if (narrow) {
      const strip = boxes('[data-slot="mode-dock-tabbar"]')[0], top = strip?.top ?? boxes('[data-slot="navbar"]')[0]?.bottom ?? 0;
      const taken = strip ? Math.max(0, ...boxes('[data-slot="mode-dock-tab"]').map(box => box.right)) : 0;
      Object.assign(note.style, { top: top + 2 + "px", bottom: "auto", left: taken + 4 + "px", right: "4px", width: "auto" });
      return;
    }
    const width = Math.min(360, innerWidth - 16), base = footer ? footer.top - 6 : innerHeight - 40;
    Object.assign(note.style, { top: "auto", left: "auto", right: "8px", bottom: innerHeight - base + "px", width: width + "px", visibility: "visible" });
    const height = note.offsetHeight, taken = [...boxes('[data-slot="panel"], [data-slot="utility-bar-overlay"], [data-slot="navbar"], [data-slot="footer"]'), ...(panel.isConnected ? [panel.getBoundingClientRect()] : [])];
    const surface = boxes('[data-surface-role="editor"]')[0];
    if (surface) taken.push({ left: surface.left + surface.width / 2, right: surface.left + surface.width / 2 + 1, top: surface.top + surface.height / 2, bottom: surface.top + surface.height / 2 + 1 });
    const free = [innerWidth - 8, ...taken.map(box => box.left - 6)]
      .flatMap(x => [base, ...taken.map(box => box.top - 6)].map(y => ({ x, y })))
      .filter(({ x, y }) => x <= innerWidth && y <= innerHeight && x - width >= 0 && y - height >= innerHeight / 2 && !taken.some(box => x - width < box.right && x > box.left && y - height < box.bottom && y > box.top))
      .sort((one, other) => innerWidth - one.x + innerHeight - one.y - (innerWidth - other.x + innerHeight - other.y))[0];
    if (free) Object.assign(note.style, { right: innerWidth - free.x + "px", bottom: innerHeight - free.y + "px" });
    else if (faults.hidden) note.style.visibility = "hidden";
  };
  const watch = setInterval(place, 400);
  const keys = event => {
    if (!note.contains(event.target)) return;
    event.stopImmediatePropagation();
    if (event.key === "Escape") dismiss();
  };
  const dismiss = () => {
    clearInterval(watch);
    removeEventListener("resize", place);
    removeEventListener("keydown", keys, true);
    note.remove();
    try { localStorage.setItem(CLOSED, version); } catch {}
  };
  note.addEventListener("mousedown", event => event.preventDefault());
  addEventListener("keydown", keys, true);
  addEventListener("resize", place);
  document.body.append(note);
  place();
};

/** ⏳️ The same panel says the program is loading until it is on the page for two looks in a row; after half a minute it gets a sentence and a way to start over instead. */
const watchStart = onStarted => {
  const began = Date.now();
  let seen = 0;
  show({ text: "starting", busy: true });
  const timer = setInterval(() => {
    seen = programStartedV1(document) ? seen + 1 : 0;
    if (seen >= 2) {
      clearInterval(timer);
      if (view?.text === "starting" || view?.text === "slow") show(null);
      onStarted?.();
    } else if (!seen && Date.now() - began >= 30000 && view?.text !== "slow") show({ text: "slow", alert: true, action: { label: "restart", run: () => location.reload() } });
  }, 250);
};

const boot = async () => {
  describe();
  const support = browserSupportV1(window);
  if (support === "none") return show({ text: "unsupported", alert: true });
  remember();
  const warn = () => { if (support === "unsaved") show({ text: "unsaved", alert: true, action: { label: "dismiss", run: () => show(null) } }); };
  const manifest = await release();
  announce(manifest);
  const start = () => import(new URL(manifest.entry.split("/").map(encodeURIComponent).join("/"), BASE).href);
  if (!(await keeps())) { watchStart(); await start(); return warn(); }
  const first = !navigator.serviceWorker.controller;
  const needed = manifest.files.filter(file => file.start);
  if (first) await download(needed.length ? { ...manifest, files: needed } : manifest);
  let registration;
  try {
    registration = await navigator.serviceWorker.register(new URL("semio-offline.js", BASE), { scope: BASE.pathname, updateViaCache: "none" });
    if (first && registration && !registration.active) await controlled();
  } catch (error) {
    console.error(error);
  }
  if (registration) {
    if (first) {
      let hadController = !!navigator.serviceWorker.controller;
      navigator.serviceWorker.addEventListener("controllerchange", () => { if (hadController) location.reload(); hadController = true; });
    } else navigator.serviceWorker.addEventListener("controllerchange", () => location.reload());
  }
  show(null);
  watchStart(registration ? keepTheRest : undefined);
  await start();
  warn();
  if (registration) offer(registration);
};

boot().catch(error => {
  console.error(error);
  show({ text: "failed", action: { label: "retry", run: () => location.reload() } });
});

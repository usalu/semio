/** 🚀️ The first page code of the static site: checks what the browser offers, fetches the program with visible progress, then starts the application. */
const SITE = /*SITE*/null;
const NOTICE_AFTER = 1500;
const ADAPTER_WAIT = 5000;
const TEXTS = {
  en: { start: "Preparing the editor", load: "Loading the program", of: "of", retry: "Try again", anyway: "Try anyway", failed: "The editor could not be loaded.", unsupported: "This browser cannot run the editor. It needs Chrome or Edge 137, Firefox 153, Safari 27 or newer.", storage: "This browser does not allow this website to store data, so no document could be kept. Leave private browsing or allow site data.", source: "Source code", limits: "Limits", memory: "This device reports less than 4 GB of memory. The editor may not start.", graphics: "The editor cannot draw here because this browser offers no WebGPU. Update to a current Chrome, Edge, Firefox or Safari, switch on hardware acceleration in its settings, then reload this page.", close: "Close", unchecked: "This browser cannot tell whether the editor is open in another tab. Use it in one tab only, or work could be lost.", busy: "The editor is already open in another tab of this browser. Two tabs at once could lose work, so this one waits. Close the other tab to continue here." },
  de: { start: "Editor wird vorbereitet", load: "Programm wird geladen", of: "von", retry: "Erneut versuchen", anyway: "Trotzdem versuchen", failed: "Der Editor konnte nicht geladen werden.", unsupported: "Dieser Browser kann den Editor nicht ausführen. Nötig ist Chrome oder Edge 137, Firefox 153, Safari 27 oder neuer.", storage: "Dieser Browser erlaubt dieser Website nicht, Daten zu speichern. Es könnte kein Dokument behalten werden. Verlasse den privaten Modus oder erlaube Websitedaten.", source: "Quellcode", limits: "Grenzen", memory: "Dieses Gerät meldet weniger als 4 GB Arbeitsspeicher. Der Editor startet möglicherweise nicht.", graphics: "Der Editor kann hier nicht zeichnen, weil dieser Browser kein WebGPU bereitstellt. Aktualisiere Chrome, Edge, Firefox oder Safari, schalte in den Einstellungen die Hardwarebeschleunigung ein und lade die Seite neu.", close: "Schließen", unchecked: "Dieser Browser kann nicht erkennen, ob der Editor in einem anderen Tab geöffnet ist. Nutze ihn nur in einem Tab, sonst könnte Arbeit verloren gehen.", busy: "Der Editor ist bereits in einem anderen Tab dieses Browsers geöffnet. Zwei Tabs gleichzeitig könnten Arbeit verlieren, deshalb wartet dieser. Schließe den anderen Tab, um hier weiterzuarbeiten." },
};
const language = (navigator.languages ?? [navigator.language]).map((tag) => tag.slice(0, 2).toLowerCase()).find((tag) => tag in TEXTS);
const text = (key) => (language ? TEXTS[language][key] : `${TEXTS.en[key]} / ${TEXTS.de[key]}`);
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
  const links = document.createElement("nav");
  links.style.cssText = "display:flex;gap:16px;font-size:14px;order:1";
  for (const [key, address] of [["limits", "/limits.html"], ["source", SITE.source]]) {
    const link = document.createElement("a");
    link.href = address;
    link.textContent = text(key);
    links.append(link);
  }
  root.append(label, bar, links);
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

/** 🎨️ Whether the browser hands out a WebGPU adapter, which the canvas needs. One that does not answer in time counts as able, so that nobody is held up. */
async function drawable() {
  if (!navigator.gpu) return false;
  const late = new Promise((resolve) => setTimeout(() => resolve(true), ADAPTER_WAIT));
  return Promise.race([navigator.gpu.requestAdapter().then((adapter) => adapter !== null, () => false), late]);
}

/** 🔘️ Adds one button to the panel. */
function button(view, label, run) {
  const element = document.createElement("button");
  element.textContent = label;
  element.style.cssText = "font:inherit;padding:8px 16px";
  element.onclick = run;
  view.root.append(element);
}

/** 📥️ Fetches every part that is not yet cached and reports the bytes as they arrive. */
async function download(view) {
  const parts = SITE.files.flatMap((file) => file.parts);
  const total = parts.reduce((sum, row) => sum + row.bytes, 0);
  const cache = await caches.open("semio-parts").catch(() => null);
  const wanted = new Set(parts.map((row) => row.path));
  for (const request of (await cache?.keys()) ?? []) if (!wanted.has(new URL(request.url).pathname)) await cache.delete(request);
  let received = 0;
  const show = () => { view.bar.max = total; view.bar.value = received; view.say(`${text("load")}: ${megabytes(received)} ${text("of")} ${megabytes(total)}`); };
  for (const row of parts) {
    if (await cache?.match(row.path)) { received += row.bytes; show(); continue; }
    const response = await fetch(row.path);
    if (!response.ok) throw new Error(`${response.status} ${row.path}`);
    const reader = response.body.getReader();
    const chunks = [];
    for (let step = await reader.read(); !step.done; step = await reader.read()) { chunks.push(step.value); received += step.value.length; show(); }
    await cache?.put(row.path, new Response(new Blob(chunks), { headers: { "content-type": "application/gzip" } })).catch(() => undefined);
  }
}

/** ▶️ Loads and starts the application; a failure shows a retry button instead of a blank page. */
async function load(view) {
  try {
    view.say(text("start"));
    await navigator.storage?.persist?.().catch(() => false);
    await download(view);
    view.bar.removeAttribute("value");
    view.say(text("start"));
    for (const source of SITE.entries) await import(source);
    view.root.remove();
  } catch (error) {
    console.error(error);
    view.say(`${text("failed")} ${error?.message ?? error}`);
    button(view, text("retry"), () => location.reload());
  }
}

/** 🔔️ A notice above the running editor with a button that dismisses it. */
function warn(message) {
  const notice = document.createElement("div");
  notice.setAttribute("role", "alert");
  notice.style.cssText = "position:fixed;left:0;right:0;top:0;z-index:2147483647;display:flex;gap:16px;align-items:center;justify-content:center;padding:12px 16px;font:16px system-ui,sans-serif;background:#7a4a10;color:#fff;text-align:center";
  const close = document.createElement("button");
  close.textContent = "×";
  close.setAttribute("aria-label", text("close"));
  close.style.cssText = "font:inherit;padding:2px 10px";
  close.onclick = () => notice.remove();
  notice.append(text(message), close);
  document.body.append(notice);
}

/** 🔒️ Waits until this page is the only one that edits. The browser frees the lock when its holder is gone, however it went, so a later page then starts by itself. The notice appears only when the wait lasts, never for the moment a reload needs to free the earlier page's lock. Without locks the editor starts and says that one tab should be used. */
function alone(view) {
  if (!navigator.locks) return Promise.resolve(warn("unchecked"));
  return new Promise((proceed) => {
    const waiting = setTimeout(() => { view.bar.hidden = true; view.say(text("busy")); }, NOTICE_AFTER);
    navigator.locks.request("semio-editor", () => {
      clearTimeout(waiting);
      view.bar.hidden = false;
      view.say(text("start"));
      proceed();
      return new Promise(() => undefined);
    });
  });
}

/** 🚦️ Says honestly what is missing before any program byte is fetched. */
async function start() {
  const view = panel();
  const lack = await missing();
  if (lack) { view.bar.remove(); return view.say(text(lack)); }
  await alone(view);
  await fetch("/semio-backbone/start", { method: "POST" }).catch(() => undefined);
  const doubts = [...((await drawable()) ? [] : ["graphics"]), ...(navigator.deviceMemory < 4 ? ["memory"] : [])];
  if (doubts.length === 0) return load(view);
  view.say(doubts.map(text).join(" "));
  if (doubts.includes("graphics")) return button(view, text("retry"), () => location.reload());
  button(view, text("anyway"), (event) => { event.target.remove(); load(view); });
}
start();

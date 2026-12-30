/** 🚪️ The start of each page of the static site: the document store has to control the page before the app loads. An uncontrolled page
 * reloads once; if it stays uncontrolled, a lasting notice says that nothing is kept. */
import texts from "./texts.json";

/** 🧳️ Self-contained, because its source text is written into the page. */
export async function startPage(window, texts, load, fetchFirst, trees = []) {
  const { navigator, document, location, console } = window, store = navigator.serviceWorker, mark = "semio.site.reloaded";
  const within = promise => Promise.race([promise, new Promise(resolve => window.setTimeout(resolve, 4000))]);
  if (store) try {
    const registration = await store.register("/storage-worker.js", { scope: "/" });
    await within(store.ready);
    /* A store worker of an older deployment does not know these folders: the newer one takes over before their files are loaded. */
    const knows = () => new Promise(resolve => {
      const channel = new window.MessageChannel();
      channel.port1.onmessage = reply => resolve(trees.every(tree => reply.data.includes(tree)));
      store.controller.postMessage("semio.release", [channel.port2]);
    });
    if (trees.length && store.controller && !(await within(knows()))) {
      const changed = new Promise(resolve => store.addEventListener("controllerchange", resolve, { once: true }));
      await within(Promise.resolve(registration?.update?.()).catch(() => {}));
      await within(changed);
    }
    navigator.storage?.persist?.().catch(() => {});
    if (!store.controller) await within(new Promise(resolve => store.addEventListener("controllerchange", resolve, { once: true })));
  } catch (error) { console.error("[site] documents cannot be kept in this browser", error); }
  const kept = Boolean(store?.controller);
  /* Without a store the documents of earlier visits cannot be read, so what the shell remembers of them is set aside until a visit that can. */
  try {
    const memory = window.localStorage, aside = "semio.site.remembered", config = "semio.os.config", folders = "os.config.local-folders", last = "semio.lastDocument.";
    if (kept) {
      const held = JSON.parse(memory.getItem(aside) ?? "null");
      if (held) {
        for (const [key, value] of Object.entries(held.last)) memory.setItem(key, value);
        const now = JSON.parse(memory.getItem(config) ?? "null") ?? { version: 1, preferences: {} };
        if (held.folders === null) delete now.preferences[folders]; else now.preferences[folders] = held.folders;
        memory.setItem(config, JSON.stringify(now));
        memory.removeItem(aside);
      }
    } else {
      const now = JSON.parse(memory.getItem(config) ?? "null"), names = Object.keys(memory).filter(key => key.startsWith(last));
      if (memory.getItem(aside) === null) memory.setItem(aside, JSON.stringify({ last: Object.fromEntries(names.map(key => [key, memory.getItem(key)])), folders: now?.preferences?.[folders] ?? null }));
      for (const key of names) memory.removeItem(key);
      if (now?.preferences && folders in now.preferences) { delete now.preferences[folders]; memory.setItem(config, JSON.stringify(now)); }
      for (const key of Object.keys(window.sessionStorage)) if (key.startsWith(last)) window.sessionStorage.removeItem(key);
    }
  } catch {}
  try {
    const session = window.sessionStorage;
    if (kept) session.removeItem(mark);
    else if (!session.getItem(mark)) {
      session.setItem(mark, "1");
      if (session.getItem(mark) === "1") return location.reload();
    }
  } catch {}
  const wanted = (navigator.languages ?? []).map(language => language.slice(0, 2).toLowerCase()).find(language => language === "en" || language === "de");
  const languages = wanted ? [wanted] : ["en", "de"];
  const element = (tag, attributes, text) => {
    const made = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
    if (text !== undefined) made.textContent = text;
    return made;
  };
  const joined = copy => languages.map(language => copy[language]).join(" · ");
  const box = "position:fixed;z-index:2147483647;bottom:0.5rem;max-width:min(40rem,calc(100vw - 1rem));box-sizing:border-box;padding:0.5rem 0.75rem;border:2px solid CanvasText;background:Canvas;color:CanvasText;font:14px/1.4 system-ui,sans-serif";
  if (!kept) {
    document.documentElement?.setAttribute?.("data-semio-store", "volatile");
    const notice = element("div", { role: "alert", style: `${box};left:0.5rem` }), dismiss = element("button", { type: "button", style: "font:inherit;padding:0.25rem 0.75rem" }, joined(texts.dismiss));
    for (const language of languages) notice.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, texts.nothingKept[language]));
    dismiss.addEventListener("click", () => { notice.setAttribute("style", "position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap"); dismiss.remove(); });
    notice.appendChild(dismiss);
    document.body.prepend(notice);
  }
  const loaded = await fetchFirst?.(window, texts.loading, languages, kept);
  await load();
  loaded?.();
  /* The saved copies are offered only while no drawing surface is on the page, so the link never covers a working editor. */
  const offer = () => document.querySelector?.("canvas") ? void window.setTimeout(offer, 30000) : window.fetch("/semio-documents", { method: "HEAD" }).then(response => {
    if (response.status === 200) document.body.appendChild(element("a", { href: "/semio-documents", target: "_blank", rel: "noopener", style: `${box};right:0.5rem;font-size:12px` }, joined(texts.saved)));
  }).catch(() => {});
  if (kept) window.setTimeout(offer, 45000);
}

/** 📊️ Loads the files of a first visit before the app, with a progress bar that names the megabytes, so a slow line is never a blank page. A broken line is said and offers to
 * try again; what arrived is kept by the store worker and not fetched twice. Without a store worker only the busy bar shows. Returns what removes the bar once the interface is there.
 * Self-contained, because its source text is written into the page. */
export async function fetchFirst(window, texts, languages, kept, files, stall = 30000) {
  const { document, location } = window;
  if (!files.length) return;
  const element = (tag, attributes, text) => {
    const made = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
    if (text !== undefined) made.textContent = text;
    return made;
  };
  const joined = (copy, values = {}) => languages.map(language => copy[language].replace(/\{(\w+)\}/g, (_, name) => new Intl.NumberFormat(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(values[name]))).join(" · ");
  const panel = element("div", { id: "semio-loading", style: "position:fixed;inset:0;z-index:2147483646;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:0.75rem;padding:1rem;box-sizing:border-box;text-align:center;background:Canvas;color:CanvasText;font:16px/1.4 system-ui,sans-serif" });
  const bar = element("div", { role: "progressbar", "aria-label": joined(texts.title), style: "width:min(24rem,100%);height:0.75rem;border:2px solid CanvasText;box-sizing:border-box" });
  const fill = element("div", { style: "height:100%;width:0;background:CanvasText" }), status = element("p", { style: "margin:0;font-variant-numeric:tabular-nums" });
  for (const language of languages) panel.appendChild(element("p", { lang: language, style: "margin:0;font-weight:600" }, texts.title[language]));
  bar.appendChild(fill); panel.appendChild(bar); panel.appendChild(status);
  document.body.appendChild(panel);
  const total = files.reduce((sum, file) => sum + file.wire, 0), share = new Map();
  const show = () => {
    const done = files.reduce((sum, file) => sum + (share.get(file.path) ?? 0) * file.wire, 0), percent = Math.floor((done / total) * 100);
    const text = `${percent} % · ${joined(texts.amount, { done: done / 1e6, total: total / 1e6 })}`;
    bar.setAttribute("aria-valuemin", "0"); bar.setAttribute("aria-valuemax", "100"); bar.setAttribute("aria-valuenow", String(percent)); bar.setAttribute("aria-valuetext", text);
    fill.setAttribute("style", `height:100%;width:${percent}%;background:CanvasText`);
    status.textContent = text;
  };
  const one = async (file, broken) => {
    const stop = new window.AbortController(), abort = () => stop.abort();
    broken.addEventListener("abort", abort);
    let timer = window.setTimeout(abort, stall);
    try {
      const reply = await window.fetch(file.path, { signal: stop.signal });
      if (!reply.ok) throw Object.assign(new Error(`${reply.status} ${file.path}`), { gone: true });
      const reader = reply.body.getReader();
      for (let got = 0; ; ) {
        const { done, value } = await reader.read();
        window.clearTimeout(timer);
        if (done) break;
        timer = window.setTimeout(abort, stall);
        got += value.length;
        share.set(file.path, Math.min(got / file.size, 1)); show();
      }
      share.set(file.path, 1); show();
    } finally { window.clearTimeout(timer); broken.removeEventListener("abort", abort); }
  };
  while (kept) {
    const broken = new window.AbortController(), queue = files.filter(file => share.get(file.path) !== 1);
    show();
    try {
      await Promise.all(Array.from({ length: 6 }, async () => { for (let file; (file = queue.shift()); ) await one(file, broken.signal); }));
      break;
    } catch (error) {
      broken.abort();
      window.console.error("[site] loading broke off", error);
      const alert = element("div", { role: "alert" }), again = element("button", { type: "button", style: "font:inherit;padding:0.5rem 1rem" }, joined(texts.again));
      for (const language of languages) alert.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, texts.broken[language]));
      alert.appendChild(again); panel.appendChild(alert);
      again.focus?.();
      await new Promise(resolve => again.addEventListener("click", resolve, { once: true }));
      /* A file the host no longer has means a newer deployment: only a new page knows its names. */
      if (error.gone) return location.reload();
      alert.remove();
    }
  }
  status.textContent = joined(texts.starting);
  for (const name of ["aria-valuenow", "aria-valuetext"]) bar.removeAttribute(name);
  bar.setAttribute("aria-valuetext", joined(texts.starting));
  fill.setAttribute("style", "height:100%;width:100%;background:CanvasText;opacity:0.5");
  return () => {
    const until = Date.now() + 90000, leave = () => (document.querySelector("[data-semio-os-ready]") || Date.now() > until ? panel.remove() : void window.setTimeout(leave, 200));
    leave();
  };
}

/** 📜️ The inline module script that replaces the entry script of a page; `files` are those of the first visit. */
export const pageScript = (entry, files = [], trees = []) => `<script type="module">
      await (${startPage})(window, ${JSON.stringify(texts.page)}, () => import(${JSON.stringify(entry)}), (window, texts, languages, kept) => (${fetchFirst})(window, texts, languages, kept, ${JSON.stringify(files)}), ${JSON.stringify(trees)});
    </script>`;

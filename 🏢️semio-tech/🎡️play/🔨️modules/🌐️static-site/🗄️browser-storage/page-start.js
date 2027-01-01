/** 🚪️ The start of each page of the static site: the document store has to control the page before the app loads. An uncontrolled page
 * reloads once; if it stays uncontrolled, a lasting notice says that nothing is kept. */
import texts from "./texts.json";
import { BOOT_PROGRESS_LANGUAGES, missingBootRequirements } from "../../../../../🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts";

/** 🧳️ Self-contained, because its source text is written into the page. */
export async function startPage(window, texts, load, fetchFirst, trees = [], missing = [], support = {}) {
  const { navigator, document, location, console } = window, store = navigator.serviceWorker, mark = "semio.site.reloaded";
  const wanted = (navigator.languages ?? []).map(language => language.slice(0, 2).toLowerCase()).find(language => language === "en" || language === "de");
  const languages = wanted ? [wanted] : ["en", "de"];
  if (wanted) document.documentElement.lang = wanted;
  else document.documentElement.removeAttribute("lang");
  const within = async promise => {
    let timer;
    try {
      return await Promise.race([promise, new Promise(resolve => { timer = window.setTimeout(resolve, 4000); })]);
    } finally { window.clearTimeout(timer); }
  };
  let registration;
  try {
    if (store) registration = await within(store.register("/storage-worker.js", { scope: "/", type: "module" }));
  } catch (error) {
    if (!store?.controller) console.error("[site] documents cannot be kept in this browser", error);
  }
  if (registration) try {
    await within(store.ready);
    navigator.storage?.persist?.().catch(() => {});
    if (!store.controller) await within(new Promise(resolve => store.addEventListener("controllerchange", resolve, { once: true })));
  } catch (error) { console.error("[site] documents cannot be kept in this browser", error); }
  const kept = Boolean(store?.controller);
  const knows = controller => new Promise(resolve => {
    const channel = new window.MessageChannel();
    const finish = compatible => { window.clearTimeout(timer); channel.port1.close?.(); resolve(compatible); };
    const timer = window.setTimeout(() => finish(false), 4000);
    channel.port1.onmessage = reply => finish(Array.isArray(reply.data) && [...trees, "semio.startup-cancel"].every(item => reply.data.includes(item)));
    try { controller?.postMessage("semio.release", [channel.port2]); }
    catch { finish(false); }
  });
  const controller = store?.controller;
  const releaseBlocked = Boolean(controller && trees.length && !(await knows(controller)));
  try {
    const session = window.sessionStorage;
    if (kept) session.removeItem(mark);
    else if (registration && !session.getItem(mark)) {
      session.setItem(mark, "1");
      if (session.getItem(mark) === "1") return location.reload();
    }
  } catch {}
  const element = (tag, attributes, text) => {
    const made = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
    if (text !== undefined) made.textContent = text;
    return made;
  };
  const joined = copy => languages.map(language => copy[language]).join(" · ");
  const box = "position:fixed;z-index:2147483647;bottom:0.5rem;max-width:min(40rem,calc(100vw - 1rem));box-sizing:border-box;padding:0.5rem 0.75rem;border:2px solid CanvasText;background:Canvas;color:CanvasText;font:14px/1.4 system-ui,sans-serif";
  if (releaseBlocked) {
    const notice = element("div", { style: `${box};right:0.5rem` });
    const status = element("p", { role: "status" });
    notice.append(status, element("a", { href: "/semio-documents" }, joined(texts.saved)));
    document.body.prepend(notice);
    const show = () => { status.textContent = joined(texts.update[registration?.waiting ? "unsaved" : "connecting"]); };
    const watch = () => { registration?.installing?.addEventListener?.("statechange", show); show(); };
    const check = async () => {
      const current = store.controller;
      if (current && current !== controller && await knows(current) && current === store.controller) location.reload();
      else show();
    };
    registration?.addEventListener?.("updatefound", watch);
    store.addEventListener("controllerchange", check);
    watch();
    if (store.controller !== controller) void check();
    void Promise.resolve(registration?.update?.()).catch(() => {});
    return;
  }
  if (registration) {
    let state = { blocked: true, failed: false }, notice;
    const showUpdate = () => {
      if (!registration.waiting) { notice?.remove(); notice = undefined; return; }
      if (!notice) { notice = element("div", { role: "status", style: `${box};right:0.5rem` }); document.body.prepend(notice); }
      const key = state.failed ? "failed" : state.blocked ? "unsaved" : "ready";
      notice.textContent = joined(texts.update[key]);
    };
    window.addEventListener("semio:update-protection", event => {
      if (typeof event.detail?.blocked !== "boolean" || typeof event.detail?.failed !== "boolean") return;
      state = event.detail; showUpdate();
    });
    const watch = () => { const installing = registration.installing; installing?.addEventListener?.("statechange", showUpdate); showUpdate(); };
    registration.addEventListener?.("updatefound", watch); watch();
    store.addEventListener?.("controllerchange", showUpdate);
  }
  if (missing.length) {
    const notice = element("div", { role: "alert", style: `${box};left:0.5rem` });
    for (const language of languages) {
      const { message, names } = support[language];
      notice.appendChild(element("p", { lang: language }, message.replace("{missing}", missing.map(key => names[key]).join(", "))));
    }
    if (kept) notice.appendChild(element("a", { href: "/semio-documents" }, joined(texts.saved)));
    document.body.prepend(notice);
    return;
  }
  if (!kept) {
    const notice = element("div", { role: "alert", style: `${box};left:0.5rem` }), dismiss = element("button", { type: "button", style: "font:inherit;padding:0.25rem 0.75rem" }, joined(texts.dismiss));
    for (const language of languages) notice.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, texts.nothingKept[language]));
    dismiss.addEventListener("click", () => { notice.setAttribute("style", "position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap"); dismiss.remove(); });
    notice.appendChild(dismiss);
    document.body.prepend(notice);
  }
  const loaded = await fetchFirst?.(window, texts.loading, languages, kept);
  if (loaded === null) return;
  try { await load(); }
  catch (error) {
    console.error("[site] editor startup failed", error);
    document.getElementById("semio-loading")?.remove();
    const notice = element("div", { role: "alert", style: `${box};left:0.5rem` });
    const again = element("button", { type: "button", style: "font:inherit;padding:0.5rem 1rem" }, joined(texts.loading.again));
    for (const language of languages) notice.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, texts.loading.startFailed[language]));
    again.addEventListener("click", () => location.reload());
    notice.appendChild(again);
    document.body.prepend(notice);
    again.focus();
    return;
  }
  loaded?.();
  /* The saved copies are offered only while no drawing surface is on the page, so the link never covers a working editor. */
  const offer = () => document.querySelector?.("canvas,[data-surface-id]") ? void window.setTimeout(offer, 30000) : window.fetch("/semio-documents", { method: "HEAD" }).then(response => {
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
  const amounts = languages.map(language => new Intl.NumberFormat(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 }));
  const joined = (copy, values = {}) => languages.map((language, index) => copy[language].replace(/\{(\w+)\}/g, (_, name) => amounts[index].format(values[name]))).join(" · ");
  const panel = element("div", { id: "semio-loading", style: "position:fixed;inset:0;z-index:2147483646;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:0.75rem;padding:1rem;box-sizing:border-box;text-align:center;background:Canvas;color:CanvasText;font:16px/1.4 system-ui,sans-serif" });
  const bar = element("div", { role: "progressbar", "aria-label": joined(texts.title), style: "width:min(24rem,100%);height:0.75rem;border:2px solid CanvasText;box-sizing:border-box" });
  const fill = element("div", { style: "height:100%;width:0;background:CanvasText" }), status = element("p", { style: "margin:0;font-variant-numeric:tabular-nums" });
  for (const language of languages) panel.appendChild(element("p", { lang: language, style: "margin:0;font-weight:600" }, texts.title[language]));
  bar.appendChild(fill); panel.appendChild(bar); panel.appendChild(status);
  document.body.appendChild(panel);
  const total = files.reduce((sum, file) => sum + file.wire, 0), share = new Map();
  let frame;
  const show = () => {
    const done = files.reduce((sum, file) => sum + (share.get(file.path) ?? 0) * file.wire, 0), percent = total ? Math.floor((done / total) * 100) : 0;
    const text = `${percent} % · ${joined(texts.amount, { done: done / 1e6, total: total / 1e6 })}`;
    bar.setAttribute("aria-valuemin", "0"); bar.setAttribute("aria-valuemax", "100"); bar.setAttribute("aria-valuenow", String(percent)); bar.setAttribute("aria-valuetext", text);
    fill.setAttribute("style", `height:100%;width:${percent}%;background:CanvasText`);
    status.textContent = text;
  };
  const update = () => {
    frame ??= window.requestAnimationFrame(() => { frame = undefined; show(); });
  };
  const cachedFiles = () => new Promise(resolve => {
    const controller = window.navigator.serviceWorker?.controller;
    if (!controller) { resolve([]); return; }
    const channel = new window.MessageChannel();
    const finish = cached => { window.clearTimeout(timer); channel.port1.close(); resolve(cached); };
    const timer = window.setTimeout(() => finish([]), 350);
    channel.port1.onmessage = ({ data }) => finish(Array.isArray(data) && data.length === files.length ? data : []);
    try { controller.postMessage({type: "semio.startup-availability", paths: files.map(file => file.path)}, [channel.port2]); }
    catch { finish([]); }
  });
  const one = async (file, broken, downloadId) => {
    broken.throwIfAborted();
    const stop = new window.AbortController(), abort = () => stop.abort();
    broken.addEventListener("abort", abort);
    let timer = window.setTimeout(abort, stall);
    try {
      const reply = await window.fetch(file.path, { signal: stop.signal, headers: { "x-semio-startup": downloadId } });
      if (!reply.ok) throw Object.assign(new Error(`${reply.status} ${file.path}`), { gone: reply.status === 404 || reply.status === 410 });
      const reader = reply.body.getReader();
      let got = 0;
      for (;;) {
        const { done, value } = await reader.read();
        window.clearTimeout(timer);
        if (done) break;
        timer = window.setTimeout(abort, stall);
        got += value.length;
        if (got > file.size) { abort(); break; }
        if (got < file.size) { share.set(file.path, got / file.size); update(); }
      }
      if (got !== file.size) throw new Error(`${file.path}: received ${got} bytes, expected ${file.size}`);
      share.set(file.path, 1); update();
    } finally { window.clearTimeout(timer); broken.removeEventListener("abort", abort); }
  };
  if (kept) (await cachedFiles()).forEach((available, index) => {
    if (available === true) share.set(files[index].path, 1);
  });
  const button = title => element("button", { type: "button", style: "font:inherit;padding:0.5rem 1rem" }, joined(title));
  while (kept) {
    const queue = files.filter(file => share.get(file.path) !== 1);
    if (!queue.length) break;
    for (const file of queue) share.delete(file.path);
    const broken = new window.AbortController();
    const downloadId = window.crypto.randomUUID();
    broken.signal.addEventListener("abort", () => window.navigator.serviceWorker.controller?.postMessage({ type: "semio.startup-cancel", downloadId }), { once: true });
    const cancel = button(texts.cancel);
    cancel.addEventListener("click", () => broken.abort(), { once: true });
    panel.appendChild(cancel);
    show();
    const downloads = Array.from({ length: 6 }, async () => { for (let file; (file = queue.shift()); ) await one(file, broken.signal, downloadId); });
    try {
      await Promise.all(downloads);
      broken.signal.throwIfAborted();
      break;
    } catch (error) {
      const cancelled = broken.signal.aborted;
      broken.abort();
      cancel.remove();
      await Promise.allSettled(downloads);
      if (!cancelled) window.console.error("[site] loading broke off", error);
      const notice = element("div", { role: cancelled ? "status" : "alert" }), again = button(cancelled ? texts.resume : texts.again);
      const explanation = cancelled ? texts.cancelled : texts.broken;
      for (const language of languages) notice.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, explanation[language]));
      notice.appendChild(again); panel.appendChild(notice);
      again.focus?.();
      await new Promise(resolve => again.addEventListener("click", resolve, { once: true }));
      /* A file the host no longer has means a newer deployment: only a new page knows its names. */
      if (error?.gone) { window.cancelAnimationFrame(frame); location.reload(); return null; }
      notice.remove();
    } finally { cancel.remove(); }
  }
  window.cancelAnimationFrame(frame);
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
export const pageScript = (entry, files = [], trees = [], page = texts.page, titles = { en: "the editor", de: "den Editor" }) => {
  const support = Object.fromEntries(Object.entries(BOOT_PROGRESS_LANGUAGES).map(([language, copy]) => [language, { message: copy.unsupported.replace("{title}", titles[language]), names: copy.requirements }]));
  return `<script type="module">
      const missing = (${missingBootRequirements})(["webassembly", "jspi", "workers", "decompression"], window);
      await (${startPage})(window, ${JSON.stringify(page)}, () => import(${JSON.stringify(entry)}), (window, texts, languages, kept) => (${fetchFirst})(window, texts, languages, kept, ${JSON.stringify(files)}), ${JSON.stringify(trees)}, missing, ${JSON.stringify(support)});
    </script>`;
};

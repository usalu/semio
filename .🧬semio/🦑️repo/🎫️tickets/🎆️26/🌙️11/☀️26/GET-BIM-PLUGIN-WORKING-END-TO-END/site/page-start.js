/** 🚪️ The start of each page of the static site: the document store has to control the page before the app loads. An uncontrolled page
 * reloads once; if it stays uncontrolled, a lasting notice says that nothing is kept. */
import texts from "./texts.json";

/** 🧳️ Self-contained, because its source text is written into the page. */
export async function startPage(window, texts, load, fetchFirst, trees = []) {
  const { navigator, document, location, console } = window, store = navigator.serviceWorker, mark = "semio.site.reloaded";
  const wanted = (navigator.languages ?? []).map(language => language.slice(0, 2).toLowerCase()).find(language => language === "en" || language === "de");
  const languages = wanted ? [wanted] : ["en", "de"];
  const element = (tag, attributes, text) => {
    const made = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
    if (text !== undefined) made.textContent = text;
    return made;
  };
  const preparation = element("div", { id: "semio-preparing", role: "status", style: "position:fixed;inset:0;z-index:2147483645;visibility:visible;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:0.5rem;padding:1rem;box-sizing:border-box;text-align:center;background:Canvas;color:CanvasText;font:16px/1.4 system-ui,sans-serif" });
  for (const language of languages) preparation.appendChild(element("p", { lang: language, style: "margin:0" }, texts.loading.preparing[language]));
  document.body.appendChild(preparation);
  let warmWorker;
  if (store) {
    let expired = false;
    let timer;
    const deadline = new Promise(resolve => {
      timer = window.setTimeout(() => { expired = true; resolve(undefined); }, 4000);
    });
    const within = promise => Promise.race([promise, deadline]);
    const changed = async update => {
      let onChange;
      const next = new Promise(resolve => {
        onChange = resolve;
        store.addEventListener("controllerchange", onChange, { once: true });
      });
      try {
        if (update) void Promise.resolve().then(update).catch(() => {});
        await within(next);
      } finally { store.removeEventListener("controllerchange", onChange); }
    };
    const knows = async controller => {
      const channel = new window.MessageChannel();
      try {
        return await within(new Promise(resolve => {
          channel.port1.onmessage = ({ data }) => resolve(Array.isArray(data) && trees.every(tree => data.includes(tree)));
          controller.postMessage("semio.release", [channel.port2]);
        }));
      } finally { channel.port1.close(); }
    };
    try {
      const registration = Promise.resolve(store.register("/storage-worker.js", { scope: "/" })).catch(error => {
        console.error("[site] documents cannot be kept in this browser", error);
        return null;
      });
      if (!store.controller) {
        const registered = await within(registration);
        if (!expired && registered !== null && !store.controller) {
          await within(store.ready);
          if (!expired && !store.controller) await changed();
        }
      }
      const controller = store.controller;
      if (!expired && controller && trees.length) {
        if (await knows(controller) && store.controller === controller) warmWorker = controller;
        else if (!expired) {
          if (store.controller === controller) await changed(async () => {
            const registered = await within(registration);
            if (!expired) await registered?.update?.();
          });
          const current = store.controller;
          if (!expired && current && current !== controller && await knows(current) && store.controller === current) warmWorker = current;
        }
      }
      navigator.storage?.persist?.().catch(() => {});
    } catch (error) { console.error("[site] documents cannot be kept in this browser", error); }
    finally { window.clearTimeout(timer); }
  }
  const kept = Boolean(store?.controller);
  const warmup = kept && (!trees.length || warmWorker === store.controller);
  try {
    const session = window.sessionStorage;
    if (kept) session.removeItem(mark);
    else if (!session.getItem(mark)) {
      session.setItem(mark, "1");
      if (session.getItem(mark) === "1") return location.reload();
    }
  } catch {}
  const joined = copy => languages.map(language => copy[language]).join(" · ");
  const box = "position:fixed;z-index:2147483647;visibility:visible;bottom:0.5rem;max-width:min(40rem,calc(100vw - 1rem));box-sizing:border-box;padding:0.5rem 0.75rem;border:2px solid CanvasText;background:Canvas;color:CanvasText;font:14px/1.4 system-ui,sans-serif";
  if (!kept) {
    document.documentElement?.setAttribute?.("data-semio-store", "volatile");
    const notice = element("div", { role: "alert", style: `${box};left:0.5rem` }), dismiss = element("button", { type: "button", style: "font:inherit;padding:0.25rem 0.75rem" }, joined(texts.dismiss));
    for (const language of languages) notice.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, texts.nothingKept[language]));
    dismiss.addEventListener("click", () => { notice.setAttribute("style", "position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap"); dismiss.remove(); });
    notice.appendChild(dismiss);
    document.body.prepend(notice);
  }
  const savedLink = style => element("a", { href: "/semio-documents", target: "_blank", rel: "noopener", style }, joined(texts.saved));
  let failed = false;
  const startupFailed = error => {
    if (failed) return;
    failed = true;
    console.error("[site] editor could not start", error);
    document.getElementById("semio-loading")?.remove();
    const alert = element("div", { id: "semio-start-failed", role: "alert", style: `${box};right:0.5rem` });
    const reload = element("button", { type: "button", style: "font:inherit;padding:0.25rem 0.75rem" }, joined(texts.reload));
    for (const language of languages) alert.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, texts.startFailed[language]));
    reload.addEventListener("click", () => location.reload());
    alert.appendChild(reload);
    if (kept) alert.appendChild(savedLink("display:block;margin-top:0.5rem"));
    document.body.appendChild(alert);
    reload.focus();
  };
  let loaded, deadline, readiness;
  try {
    const loading = fetchFirst?.(window, texts.loading, languages, warmup, warmWorker);
    if (document.getElementById?.("semio-loading")) preparation.remove();
    loaded = await loading;
    if (loaded === null) return;
    const timeout = new Promise((_, reject) => {
      deadline = window.setTimeout(() => reject(new Error("Editor readiness deadline expired")), 90000);
    });
    await Promise.race([Promise.resolve().then(load), timeout]);
    if (loaded) {
      const ready = new Promise(resolve => {
        const check = () => {
          if (document.querySelector("[data-semio-os-ready]")) resolve(undefined);
          else readiness = window.setTimeout(check, 200);
        };
        check();
      });
      await Promise.race([ready, timeout]);
    }
  } catch (error) {
    startupFailed(error);
    return;
  } finally {
    if (deadline !== undefined) window.clearTimeout(deadline);
    if (readiness !== undefined) window.clearTimeout(readiness);
    loaded?.();
    preparation.remove();
  }
  const offer = () => {
    if (failed) return;
    if (document.querySelector?.("canvas")) { window.setTimeout(offer, 30000); return; }
    void window.fetch("/semio-documents", { method: "HEAD" }).then(response => {
      if (!failed && response.status === 200) document.body.appendChild(savedLink(`${box};right:0.5rem;font-size:12px`));
    }).catch(() => {});
  };
  if (kept) window.setTimeout(offer, 45000);
}

/** 📊️ Loads the files of a first visit before the app, with a progress bar that names the megabytes, so a slow line is never a blank page. A broken line is said and offers to
 * try again; what arrived is kept by the store worker and not fetched twice. When the release cache is unavailable the app loads its own assets and the busy bar stays visible. Returns what removes the bar once the interface is there.
 * Self-contained, because its source text is written into the page. */
export async function fetchFirst(window, texts, languages, kept, files, stall = 30000, controller) {
  const { document, location } = window;
  if (!files.length) return;
  const refreshKey = "semio.site.asset-reload";
  const releaseIdentity = () => JSON.stringify(files.map(file => file.path).sort());
  const refreshedRelease = () => {
    try { return window.sessionStorage.getItem(refreshKey); }
    catch { return null; }
  };
  const element = (tag, attributes, text) => {
    const made = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
    if (text !== undefined) made.textContent = text;
    return made;
  };
  const numberFormats = new Map(languages.map(language => [language, new Intl.NumberFormat(language, { minimumFractionDigits: 1, maximumFractionDigits: 1 })]));
  const joined = (copy, values = {}) => languages.map(language => copy[language].replace(/\{(\w+)\}/g, (_, name) => numberFormats.get(language).format(values[name]))).join(" · ");
  const panel = element("div", { id: "semio-loading", style: "position:fixed;inset:0;z-index:2147483646;visibility:visible;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:0.75rem;padding:1rem;box-sizing:border-box;text-align:center;background:Canvas;color:CanvasText;font:16px/1.4 system-ui,sans-serif" });
  const bar = element("div", { role: "progressbar", "aria-label": joined(texts.title), style: "width:min(24rem,100%);height:0.75rem;border:2px solid CanvasText;box-sizing:border-box" });
  const fill = element("div", { style: "height:100%;width:0;background:CanvasText" }), status = element("p", { style: "margin:0;font-variant-numeric:tabular-nums" });
  for (const language of languages) panel.appendChild(element("p", { lang: language, style: "margin:0;font-weight:600" }, texts.title[language]));
  bar.appendChild(fill); panel.appendChild(bar); panel.appendChild(status);
  document.body.appendChild(panel);
  const total = files.reduce((sum, file) => sum + file.wire, 0), received = new Map(), complete = new Set();
  const clock = window.performance ?? performance;
  let estimate = 0, completedWire = 0, shown = -1, frame;
  const show = () => {
    const done = Math.max(0, Math.min(total, estimate));
    if (shown === done) return;
    shown = done;
    const percent = total ? Math.floor((done / total) * 100) : 100;
    const text = `${percent} % · ${joined(texts.amount, { done: done / 1e6, total: total / 1e6 })}`;
    bar.setAttribute("aria-valuemin", "0"); bar.setAttribute("aria-valuemax", "100"); bar.setAttribute("aria-valuenow", String(percent)); bar.setAttribute("aria-valuetext", text);
    fill.setAttribute("style", `height:100%;width:${percent}%;background:CanvasText`);
    status.textContent = text;
  };
  const flush = () => {
    if (frame !== undefined) window.cancelAnimationFrame(frame);
    frame = undefined;
    show();
  };
  const progress = (file, fraction) => {
    const bytes = fraction * file.wire, previous = received.get(file.path) ?? 0;
    if (bytes === previous) return;
    received.set(file.path, bytes);
    estimate += bytes - previous;
    if (frame === undefined) {
      if (window.requestAnimationFrame) frame = window.requestAnimationFrame(() => { frame = undefined; show(); });
      else show();
    }
  };
  const one = async (file, broken) => {
    broken.throwIfAborted();
    const stop = new window.AbortController(), abort = () => stop.abort();
    broken.addEventListener("abort", abort);
    let lastActivity = clock.now(), timer;
    const check = () => {
      const remaining = stall - (clock.now() - lastActivity);
      if (remaining <= 0) abort();
      else timer = window.setTimeout(check, remaining);
    };
    timer = window.setTimeout(check, stall);
    try {
      const reply = await window.fetch(file.path, { signal: stop.signal });
      stop.signal.throwIfAborted();
      lastActivity = clock.now();
      if (!reply.ok) {
        void reply.body?.cancel().catch(() => {});
        throw Object.assign(new Error(`${reply.status} ${file.path}`), { gone: reply.status === 404 || reply.status === 410 });
      }
      const reader = reply.body.getReader();
      let got = 0;
      for (;;) {
        const { done, value } = await reader.read();
        stop.signal.throwIfAborted();
        if (done) break;
        lastActivity = clock.now();
        got += value.length;
        if (got > file.size) throw new Error(`Unexpected asset length: ${file.path}`);
        if (got > 0) progress(file, got / file.size);
      }
      if (got !== file.size) throw new Error(`Incomplete asset: ${file.path}`);
      complete.add(file.path);
      completedWire += file.wire;
      progress(file, 1);
    } catch (error) {
      abort();
      throw error;
    } finally { window.clearTimeout(timer); broken.removeEventListener("abort", abort); }
  };
  const readyInCache = async () => {
    const store = window.navigator?.serviceWorker;
    if (!kept || !controller || store?.controller !== controller || !window.MessageChannel) return [];
    let channel, timer;
    try {
      channel = new window.MessageChannel();
      const ready = await new Promise(resolve => {
        timer = window.setTimeout(() => resolve([]), 350);
        channel.port1.onmessage = ({ data }) => resolve(Array.isArray(data) ? data : []);
        controller.postMessage({ kind: "semio.release-cache", files: files.map(({ path, size }) => ({ path, size })) }, [channel.port2]);
      });
      return store.controller === controller ? ready : [];
    } catch { return []; }
    finally { window.clearTimeout(timer); channel?.port1.close(); }
  };
  const cached = new Set(await readyInCache());
  for (const file of files) if (cached.has(file.path)) {
    complete.add(file.path);
    completedWire += file.wire;
  }
  let focusTransferControl = false;
  while (kept && complete.size < files.length) {
    const broken = new window.AbortController(), queue = files.filter(file => !complete.has(file.path));
    received.clear();
    estimate = completedWire;
    flush();
    const transfers = Array.from({ length: 6 }, async () => {
      for (let file; (file = queue.shift()); ) await one(file, broken.signal);
    });
    const pause = element("button", { id: "semio-download-pause", type: "button", style: "font:inherit;padding:0.5rem 1rem" }, joined(texts.pause));
    panel.appendChild(pause);
    if (focusTransferControl) pause.focus?.();
    let requestedPause = false;
    const paused = new Promise((_, reject) => {
      pause.addEventListener("click", () => {
        requestedPause = true;
        const reason = new Error("Asset downloads paused");
        reject(reason);
        broken.abort(reason);
      }, { once: true });
    });
    try {
      await Promise.race([Promise.all(transfers), paused]).finally(() => pause.remove());
      estimate = total;
      flush();
      break;
    } catch (error) {
      broken.abort();
      if (requestedPause) estimate = completedWire;
      else window.console.error("[site] loading broke off", error);
      flush();
      if (error.gone && refreshedRelease() === releaseIdentity()) {
        await Promise.allSettled(transfers);
        throw error;
      }
      const alert = element("div", { role: requestedPause ? "status" : "alert" });
      const again = element("button", { type: "button", style: "font:inherit;padding:0.5rem 1rem" }, joined(requestedPause ? texts.resume : texts.again));
      const message = requestedPause ? texts.paused : texts.broken;
      for (const language of languages) alert.appendChild(element("p", { lang: language, style: "margin:0 0 0.5rem" }, message[language]));
      alert.appendChild(again); panel.appendChild(alert);
      again.focus?.();
      await new Promise(resolve => again.addEventListener("click", resolve, { once: true }));
      again.disabled = true;
      await Promise.allSettled(transfers);
      if (error.gone) {
        const release = releaseIdentity();
        try { window.sessionStorage.setItem(refreshKey, release); }
        catch { throw error; }
        if (refreshedRelease() !== release) throw error;
        location.reload();
        return null;
      }
      alert.remove();
      focusTransferControl = true;
    }
  }
  const refreshed = kept ? refreshedRelease() : null;
  if (refreshed && refreshed === releaseIdentity()) {
    try { window.sessionStorage.removeItem(refreshKey); }
    catch {}
  }
  status.textContent = joined(texts.starting);
  for (const name of ["aria-valuenow", "aria-valuetext"]) bar.removeAttribute(name);
  bar.setAttribute("aria-valuetext", joined(texts.starting));
  fill.setAttribute("style", "height:100%;width:100%;background:CanvasText;opacity:0.5");
  return () => panel.remove();
}

/** 📜️ The inline module script that replaces the entry script of a page; `files` are those of the first visit. */
export const pageScript = (entry, files = [], trees = []) => `<script type="module">
      await (${startPage})(window, ${JSON.stringify(texts.page)}, () => import(${JSON.stringify(entry)}), (window, texts, languages, kept, controller) => (${fetchFirst})(window, texts, languages, kept, ${JSON.stringify(files)}, undefined, controller), ${JSON.stringify(trees)});
    </script>`;

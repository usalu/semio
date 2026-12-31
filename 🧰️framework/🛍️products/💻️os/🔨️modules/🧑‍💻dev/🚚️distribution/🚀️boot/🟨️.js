/** 🚀️ Page boot of a published release. The release step prefixes `SITE` and `fillReleaseV1`. First visit: download what a start needs with progress, cancel and retry, start under the service worker and keep the rest for offline use in the background; later visits start at once and offer updates. */
const LOCALE_KEY = "ui.chrome.locale";
const TEXT = {
  en: { ...SITE.text.en, cancel: "Cancel", cancelled: "Download cancelled.", verifyingDownload: "Verifying the download", failed: "The download failed.", retry: "Try again", online: "Open online", update: "A new version is ready.", reload: "Reload to update", preparingUpdate: "Checking open tabs before updating", savingBeforeReload: "Saving before reloading", saveCheckTimedOut: "Saving could not be confirmed. Try reloading again when your drawing is saved.", updateUnavailable: "Open tabs could not be checked. Try updating again.", activationUnavailable: "The browser could not start the update. Try again.", updating: "Downloading an update", refused: "A drawing still needs to be saved. Try again after saving.", licences: "Licences", unsupported: "This browser cannot run this editor. Use a current version of Chrome, Edge, Firefox or Safari.", dismiss: "Understood", saving: "Saving for offline use", offlineFailed: "Could not save for offline use.", offlinePauseFailed: "Could not pause the offline download.", refillPaused: "Offline download paused.", resumeOffline: "Resume offline download", ready: "Ready to use offline.", stale: "This page was updated on the server.", close: "Close", details: "Details", note: "About this preview", slow: "Starting is taking longer than usual. You can wait or reload the page; what you saved stays in this browser.", restart: "Reload" },
  de: { ...SITE.text.de, cancel: "Abbrechen", cancelled: "Download abgebrochen.", verifyingDownload: "Download wird überprüft", failed: "Der Download ist fehlgeschlagen.", retry: "Erneut versuchen", online: "Online öffnen", update: "Eine neue Version ist bereit.", reload: "Zum Aktualisieren neu laden", preparingUpdate: "Offene Tabs werden vor der Aktualisierung geprüft", savingBeforeReload: "Wird vor dem Neuladen gespeichert", saveCheckTimedOut: "Das Speichern konnte nicht bestätigt werden. Versuche es erneut, sobald deine Zeichnung gespeichert ist.", updateUnavailable: "Offene Tabs konnten nicht geprüft werden. Versuche die Aktualisierung erneut.", activationUnavailable: "Der Browser konnte die Aktualisierung nicht starten. Versuche es erneut.", updating: "Eine Aktualisierung wird heruntergeladen", refused: "Eine Zeichnung muss noch gespeichert werden. Versuche es danach erneut.", licences: "Lizenzen", unsupported: "Dieser Browser kann diesen Editor nicht ausführen. Bitte eine aktuelle Version von Chrome, Edge, Firefox oder Safari verwenden.", dismiss: "Verstanden", saving: "Wird für die Nutzung ohne Netz gespeichert", offlineFailed: "Für die Offline-Nutzung konnte nicht gespeichert werden.", offlinePauseFailed: "Der Offline-Download konnte nicht pausiert werden.", refillPaused: "Offline-Download pausiert.", resumeOffline: "Offline-Download fortsetzen", ready: "Ohne Netz nutzbar.", stale: "Diese Seite wurde auf dem Server aktualisiert.", close: "Schließen", details: "Details", note: "Zu dieser Vorschau", slow: "Der Start dauert länger als üblich. Bitte warten oder die Seite neu laden; Gespeichertes bleibt in diesem Browser.", restart: "Neu laden" },
};
const BASE = new URL("./", import.meta.url);
const stored = () => { try { return localStorage.getItem(LOCALE_KEY); } catch { return null; } };
let locale = [stored(), ...(navigator.languages ?? [navigator.language])].map(tag => tag?.toLowerCase().split(/[-_]/)[0]).find(tag => tag in TEXT);
const say = name => locale ? TEXT[locale][name] : TEXT.en[name] + " / " + TEXT.de[name];
const panel = document.createElement("div");
panel.setAttribute("role", "region");
panel.style.cssText = "position:fixed;left:50%;bottom:1rem;transform:translateX(-50%);z-index:2147483647;width:max-content;max-width:calc(100vw - 2rem);max-height:calc(100dvh - 3rem);overflow:auto;box-sizing:border-box;border:1px solid;font:14px system-ui,sans-serif;display:grid;grid-template-columns:minmax(0,1fr);justify-items:center";
let view = null;

/** 🎨️ Gives a box of this boot the colours of the program on the page: its theme once it is there, before that the page's (stored appearance, else the system's). */
const paint = node => {
  const { backgroundColor, color } = getComputedStyle(document.querySelector('[data-slot="layout"]') ?? document.body);
  const bare = backgroundColor === "transparent" || backgroundColor === "rgba(0, 0, 0, 0)";
  const [background, text] = !bare ? [backgroundColor, color] : matchMedia("(prefers-color-scheme: dark)").matches ? ["#001117", "#f7f3e3"] : ["#f7f3e3", "#001117"];
  Object.assign(node.style, { background, color: text });
};
const CONTROL = "border:0;border-inline-end:1px solid;min-height:44px;white-space:nowrap;outline-offset:-3px;padding:.1rem .6rem;cursor:pointer;background:transparent;color:inherit;font:inherit";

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
const status = document.createElement("span");
const amount = document.createElement("span");
amount.setAttribute("aria-hidden", "true");
const message = document.createElement("span");
message.append(status, amount);
const bar = document.createElement("progress");
const actionButton = button("", () => {
  const action = view?.action;
  if (action && !action.disabled) action.run();
});
const alternateButton = button("", () => view?.alternate?.run());
const choices = [["en", "English"], ["de", "Deutsch"]].map(([code, name]) => {
  const choice = button(name, () => choose(code));
  choice.lang = code;
  return choice;
});
const licences = document.createElement("a");
licences.href = new URL("LICENSES.txt", BASE).href;
message.style.cssText = "padding:.65rem;overflow-wrap:anywhere;max-width:100%;box-sizing:border-box";
bar.style.cssText = "max-width:100%";
const controls = document.createElement("div");
controls.style.cssText = "display:flex;max-width:100%;overflow-x:auto";
licences.style.cssText = "padding:.1rem .6rem;align-content:center;white-space:nowrap;outline-offset:-3px;color:inherit";
controls.addEventListener("focusin", event => event.target.scrollIntoView?.({ block: "nearest", inline: "nearest" }));
controls.append(actionButton, alternateButton, ...choices, licences);
panel.append(message, bar, controls);

const render = () => {
  if (!view) return panel.remove();
  const role = view.alert ? "alert" : "status";
  const label = say(view.text);
  const bytes = view.total ? (view.done / 1e6).toFixed(1) + " / " + (view.total / 1e6).toFixed(1) + " MB" : "";
  if (status.getAttribute("role") !== role) status.setAttribute("role", role);
  if (status.textContent !== label) status.textContent = label;
  const detail = bytes ? " " + bytes : "";
  if (amount.textContent !== detail) amount.textContent = detail;
  panel.style.bottom = view.quiet ? "2.5rem" : "1rem";
  panel.style.pointerEvents = view.quiet ? "none" : "auto";

  bar.hidden = !(view.total || view.busy);
  if (view.total) {
    bar.max = view.total;
    bar.value = view.done;
    bar.setAttribute("aria-valuetext", bytes);
  } else {
    bar.removeAttribute("max");
    bar.removeAttribute("value");
    bar.removeAttribute("aria-valuetext");
  }
  bar.setAttribute("aria-label", label);

  actionButton.hidden = !view.action;
  if (view.action) {
    actionButton.textContent = say(view.action.label);
    actionButton.setAttribute("aria-disabled", String(!!view.action.disabled));
    actionButton.style.opacity = view.action.disabled ? "0.65" : "";
  }
  alternateButton.hidden = !view.alternate;
  if (view.alternate) alternateButton.textContent = say(view.alternate.label);
  actionButton.style.pointerEvents = view.action ? "auto" : "";
  alternateButton.style.pointerEvents = view.alternate ? "auto" : "";
  for (const choice of choices) {
    choice.hidden = !!view.quiet;
    choice.setAttribute("aria-pressed", String(locale === choice.lang));
    choice.style.fontWeight = locale === choice.lang ? "700" : "";
  }
  licences.hidden = !!view.quiet;
  licences.textContent = say("licences");
  if (!panel.isConnected) document.body.append(panel);
  paint(panel);
};
let themeTimer;
const show = next => {
  view = next ?? show.waitingUpdate?.() ?? show.installing?.() ?? show.offline ?? null;
  render();
  if (view && themeTimer === undefined) themeTimer = setInterval(() => { if (panel.isConnected) paint(panel); }, 400);
  else if (!view && themeTimer !== undefined) {
    clearInterval(themeTimer);
    themeTimer = undefined;
  }
};

const release = async () => {
  const control = new AbortController();
  const deadline = setTimeout(() => control.abort(), 15000);
  try {
    const response = await fetch(new URL("semio-release.json", BASE), { cache: "no-cache", signal: control.signal });
    if (!response.ok) throw new Error("release.manifest " + response.status);
    return await response.json();
  } finally { clearTimeout(deadline); }
};

const startupCache = async (operation, milliseconds, signal) => {
  signal?.throwIfAborted();
  let timer, cancel;
  const deadline = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error("release.startup-cache-timeout")), milliseconds);
    cancel = () => reject(signal.reason);
    signal?.addEventListener("abort", cancel, { once: true });
  });
  try { return await Promise.race([operation(), deadline]); }
  finally {
    clearTimeout(timer);
    signal?.removeEventListener("abort", cancel);
  }
};

const openContent = () => caches.open("semio-content-v2");
const offlineUnavailable = () => {
  show.offline = { text: "offlineFailed", quiet: true, action: { label: "retry", run: reloadWhenSaved } };
};

const download = (manifest, firstCache) => new Promise(resolve => {
  let available = firstCache;
  let settled = false;
  const finish = kept => {
    if (settled) return;
    settled = true;
    resolve(kept);
  };
  const attempt = async () => {
    if (settled) return;
    const control = new AbortController();
    let frame, latest, painting = true;
    const stopPainting = () => {
      painting = false;
      if (frame !== undefined) cancelAnimationFrame(frame);
      frame = undefined;
    };
    control.signal.addEventListener("abort", stopPainting, { once: true });
    const action = { label: "cancel", run: () => {
      control.abort();
      if (!settled) show({ text: "cancelled", action: { label: "retry", run: attempt }, alternate });
    } };
    const alternate = { label: "online", run: () => { finish(false); control.abort(); } };
    show({ text: "loading", done: 0, total: manifest.files.reduce((sum, file) => sum + file.bytes, 0), action, alternate });
    const cacheFailure = new Error("release.cache-unavailable");
    let failed = false;
    const useCache = async (operation, milliseconds = 3000) => {
      if (failed) throw cacheFailure;
      try {
        return await startupCache(operation, milliseconds, control.signal);
      } catch (error) {
        if (!failed && !control.signal.aborted) console.warn(error);
        failed = true;
        throw cacheFailure;
      }
    };
    try {
      const cache = available ?? await useCache(openContent);
      available = undefined;
      const store = {
        match: key => useCache(() => cache.match(key)),
        put: (key, response) => useCache(() => cache.put(key, response), 10000),
      };
      await fillReleaseV1(manifest, {
        store, base: BASE, signal: control.signal, largestFirst: true,
        progress: stats => {
          if (!painting || stats.done === latest?.done) return;
          latest = stats;
          frame ??= requestAnimationFrame(() => {
            frame = undefined;
            if (!painting) return;
            const { done, total } = latest;
            show({ text: total > 0 && done === total ? "verifyingDownload" : "loading", done, total, action, alternate });
          });
        },
      });
      if (!control.signal.aborted) finish(true);
    } catch (error) {
      if (settled || control.signal.aborted) return;
      if (error === cacheFailure) { offlineUnavailable(); finish(false); control.abort(); return; }
      console.error(error);
      const retryNeedsNavigation = typeof manifest.version === "string"
        && /^release\.(?:digest-mismatch |fetch-failed (?:404|410) )/u.test(error?.message ?? "");
      show({ text: "failed", action: { label: "retry", run: retryNeedsNavigation ? reloadWhenSaved : attempt }, alternate });
    } finally {
      stopPainting();
      control.signal.removeEventListener("abort", stopPainting);
    }
  };
  attempt();
});

/** 🗄️ Whether this browser lets the page keep a release for offline use; a blocked or private store only costs that. */
const keeps = async signal => {
  try { return await startupCache(openContent, 3000, signal); }
  catch (error) { if (!signal.aborted) console.warn(error); }
};

/** 🧠️ Where the browser forbids web storage, the page keeps it in memory, so preferences last as long as the page does. */
const remember = () => {
  for (const name of ["localStorage", "sessionStorage"]) {
    try {
      void window[name].length;
    } catch {
      const items = new Map();
      Object.defineProperty(window, name, { configurable: true, value: { [Symbol.for("semio.storage.volatile")]: true, get length() { return items.size; }, key: index => [...items.keys()][index] ?? null, getItem: key => items.get(String(key)) ?? null, setItem: (key, value) => void items.set(String(key), String(value)), removeItem: key => void items.delete(String(key)), clear: () => items.clear() } });
    }
  }
};

const controlled = (registration, signal) => new Promise(resolve => {
  if (navigator.serviceWorker.controller || signal?.aborted) return resolve();
  const worker = registration.installing;
  const finish = () => {
    navigator.serviceWorker.removeEventListener("controllerchange", changed);
    worker?.removeEventListener("statechange", changed);
    signal?.removeEventListener("abort", finish);
    resolve();
  };
  const changed = () => { if (navigator.serviceWorker.controller || !worker || worker.state === "redundant") finish(); };
  navigator.serviceWorker.addEventListener("controllerchange", changed);
  worker?.addEventListener("statechange", changed);
  signal?.addEventListener("abort", finish, { once: true });
  changed();
});

const offer = registration => {
  let checking, cancelledDownload, nextRequest = 0;
  let controller = navigator.serviceWorker.controller;
  const hasController = () => {
    const current = navigator.serviceWorker.controller;
    controller ??= current;
    return !!current && current === controller;
  };
  const downloading = worker => hasController() && registration.installing === worker && worker !== cancelledDownload && worker.state !== "redundant";
  const isWaiting = worker => hasController() && registration.waiting === worker && worker.state !== "redundant";
  const downloadNotice = (worker, { done, total } = {}) => {
    if (!downloading(worker)) return;
    const notice = { text: "updating", worker, busy: !total, done, total, action: { label: "cancel", run: () => {
      if (!downloading(worker)) return;
      try { worker.postMessage({ type: "semio.cancel" }); }
      catch (error) { console.warn(error); return; }
      cancelledDownload = worker;
      if (view?.worker === worker && view.text === "updating") show(null);
    } } };
    show.installing = () => downloading(worker) ? notice : undefined;
    if (!view || view.quiet || view.text === "updating") show(notice);
  };
  const stopChecking = () => {
    if (checking) clearTimeout(checking.timer);
    checking = undefined;
  };
  const refused = (pending, text) => {
    if (checking !== pending) return;
    stopChecking();
    if (isWaiting(pending.worker) && view === pending.notice) update(pending.worker, text);
  };
  const update = (worker, text) => {
    const action = { label: "reload", run: () => {
      if (!isWaiting(worker) || checking?.worker === worker) return;
      stopChecking();
      const notice = { text: "preparingUpdate", worker, busy: true, action: { ...action, disabled: true } };
      const pending = checking = { worker, notice, requestId: ++nextRequest, timer: undefined };
      pending.timer = setTimeout(() => refused(pending, "updateUnavailable"), 35000);
      show(notice);
      try { worker.postMessage({ type: "semio.update", requestId: pending.requestId }); }
      catch { refused(pending, "updateUnavailable"); }
    } };
    const notice = { text, worker, action };
    show.waitingUpdate = () => isWaiting(worker) ? notice : undefined;
    if (!view || view.quiet || view.worker || view.text === "stale") show(notice);
  };
  const follow = worker => worker?.addEventListener("statechange", () => {
    if (worker.state === "installed" && isWaiting(worker) && checking?.worker !== worker) {
      stopChecking();
      update(worker, "update");
    }
    if ((worker.state === "activated" || worker.state === "redundant") && checking?.worker === worker) stopChecking();
    if (worker.state === "redundant" && view?.worker === worker) show(null);
  });
  const waiting = registration.waiting;
  if (waiting && isWaiting(waiting)) update(waiting, "update");
  follow(waiting);
  const followInstallation = () => {
    const worker = registration.installing;
    if (!worker) return;
    follow(worker);
    downloadNotice(worker);
  };
  followInstallation();
  registration.addEventListener("updatefound", followInstallation);
  navigator.serviceWorker.addEventListener("message", event => {
    const data = event.data, worker = event.source;
    if (!worker) return;
    if (data?.type === "semio.progress") downloadNotice(worker, data);
    if (!isWaiting(worker)) return;
    if (data?.type === "semio.update-refused" && checking?.worker === worker && data.requestId === checking.requestId) {
      const notice = data.activation ? "activationUnavailable" : data.unavailable ? "updateUnavailable" : "refused";
      refused(checking, notice);
    }
    const reply = event.ports[0];
    if (data?.type === "semio.prepare" && reply) {
      prepareUpdate().then(() => reply.postMessage(true), () => reply.postMessage(false));
    }
  });
  navigator.serviceWorker.startMessages();
};

/** 📚️ Reports the current controller’s last completed offline refill; eviction between checks is not observable. */
const keepTheRest = (initialController = navigator.serviceWorker.controller) => {
  let owner = initialController, offlineFailed = false, pauseFailed = false;
  const matchingController = () => {
    const current = navigator.serviceWorker.controller;
    owner ??= current;
    return current === owner ? current : null;
  };
  const post = message => {
    const controller = matchingController();
    if (!controller) return false;
    try { controller.postMessage(message); return true; }
    catch (error) { console.warn(error); return false; }
  };
  const quiet = () => !view || view.quiet;
  const pause = () => {
    const sent = post({ type: "semio.rest-cancel" });
    if (!matchingController()) return void ask();
    pauseFailed = !sent;
    if (quiet()) show(sent
      ? { text: "saving", busy: true, quiet: true, action: { label: "cancel", run: pause } }
      : { text: "offlinePauseFailed", quiet: true, action: { label: "retry", run: pause } });
  };
  const clear = () => { delete document.documentElement.dataset.semioOffline; if (view?.text === "ready") show(null); };
  const stopSaving = (replaced = false) => {
    if (view?.text === "saving" || (replaced && (view?.text === "refillPaused" || view?.text === "offlineFailed" || view?.text === "offlinePauseFailed"))) show(null);
  };
  navigator.serviceWorker.addEventListener("message", event => {
    const data = event.data;
    const controller = matchingController();
    if (!controller || (event.source && event.source !== controller)) return;
    if (data?.type === "semio.stale") {
      clear();
      if (show.waitingUpdate?.()) return;
      show({ text: "stale", alert: true, action: { label: "reload", run: reloadWhenSaved } });
      return;
    }
    if (data?.type === "semio.cache-miss") {
      if (document.documentElement.dataset.semioOffline === "ready") ask();
      return;
    }
    const downloading = data?.type === "semio.rest-started" || data?.type === "semio.rest-progress";
    if (data?.type === "semio.rest-stopped" || data?.type === "semio.rest-cancelled" || data?.type === "semio.ready") {
      pauseFailed = false;
      if (view?.text === "offlinePauseFailed") show(null);
    }
    if (downloading || data?.type === "semio.rest-stopped") clear();
    if (downloading && !pauseFailed && quiet()) show({
      text: "saving", busy: data.type === "semio.rest-started", done: data.done, total: data.total, quiet: true,
      action: { label: "cancel", run: pause },
    });
    if (data?.type === "semio.rest-cancelled") {
      clear();
      if (quiet()) show({ text: "refillPaused", quiet: true, action: { label: "resumeOffline", run: () => ask(false, true) } });
      return;
    }
    if (data?.type === "semio.rest-stopped") {
      offlineFailed ||= data.storage === true;
      if (offlineFailed) {
        show.offline = { text: "offlineFailed", quiet: true, action: { label: "retry", run: () => {
          if (ask(false, true) && matchingController() && quiet()) show({ text: "saving", busy: true, quiet: true, action: { label: "cancel", run: pause } });
        } } };
        if (quiet()) show(show.offline);
      } else stopSaving();
    }
    if (data?.type !== "semio.ready") return;
    offlineFailed = false;
    show.offline = null;
    document.documentElement.dataset.semioOffline = "ready";
    if ((data.fetched || view?.text === "refillPaused" || view?.text === "offlineFailed") && quiet()) {
      const notice = { text: "ready", quiet: true };
      show(notice);
      setTimeout(() => { if (view === notice) show(null); }, 6000);
    } else stopSaving();
  });
  navigator.serviceWorker.startMessages();
  const ask = (reconnected = false, resume = false) => {
    const controller = matchingController();
    clear();
    if (!controller) { offlineFailed = false; pauseFailed = false; show.offline = null; }
    stopSaving(!controller);
    const request = { type: "semio.rest" };
    return post(resume ? { ...request, resume } : reconnected ? { ...request, reconnected } : request);
  };
  navigator.serviceWorker.addEventListener("controllerchange", () => ask());
  ask();
  window.addEventListener("online", () => ask(true));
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
  const note = element("div", "position:fixed;z-index:2147483646;box-sizing:border-box;padding:.25rem .5rem;border:1px solid;font:13px/1.35 system-ui,sans-serif;display:flex;flex-direction:column;gap:.25rem;max-height:60vh;overflow:auto");
  note.setAttribute("role", "note");
  note.dataset.semioPreview = "";
  const row = element("div", "display:flex;align-items:center;min-width:0"), line = element("span", "flex:1;min-width:0"), faults = element("div", "white-space:pre-line");
  const control = CONTROL + ";padding:0 .45rem;flex:none";
  const details = button("", () => { faults.hidden = !faults.hidden; place(); }), close = button("×", () => dismiss());
  details.style.cssText = control;
  close.style.cssText = control + ";border:0";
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
    const height = note.offsetHeight, taken = [...noticeObstaclesV1(document), ...(panel.isConnected ? [panel.getBoundingClientRect()] : [])];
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
    } else if (!seen && Date.now() - began >= 30000 && view?.text === "starting") show({ text: "slow", alert: true, action: { label: "restart", run: reloadWhenSaved } });
  }, 250);
  return () => clearInterval(timer);
};


/** 🎨️ Attaches startup styles and retries failed links without holding up the editor. */
const applyStartupStyles = (entry, canStart) => {
  const page = window.document, links = [...(page?.querySelectorAll("link[data-semio-startup-style]") ?? [])];
  if (!links.length) return;
  const preload = page.createElement("link");
  preload.rel = "modulepreload";
  preload.href = entry.href;
  page.head.append(preload);
  return new Promise(resolve => {
    const pending = new Set(links);
    const finish = () => { clearTimeout(timer); resolve(); };
    const observe = (link, initial) => {
      const settled = event => {
        link.removeEventListener("load", settled);
        link.removeEventListener("error", settled);
        if (initial && pending.delete(link) && pending.size === 0) finish();
        if (event.type !== "error") return;
        const retry = () => {
          if (!canStart() || !link.isConnected) return;
          const replacement = link.cloneNode();
          observe(replacement, false);
          link.replaceWith(replacement);
        };
        if (initial) void Promise.resolve().then(retry);
        else window.addEventListener("online", retry, { once: true });
      };
      link.addEventListener("load", settled);
      link.addEventListener("error", settled);
    };
    const timer = setTimeout(finish, 3000);
    for (const link of links) {
      observe(link, true);
      link.href = link.dataset.semioStartupStyle;
      link.removeAttribute("data-semio-startup-style");
    }
  });
};

const prepareUpdate = async () => {
  const pending = [];
  window.dispatchEvent(new CustomEvent("semio:before-update", { detail: { waitUntil: promise => pending.push(promise) } }));
  await Promise.all(pending);
};

const saveCheckTimedOut = new Error("release.save-check-timed-out");
let reloading = false;
const reloadWhenSaved = async () => {
  if (reloading) return;
  reloading = true;
  show({ text: "savingBeforeReload", busy: true, action: { label: "reload", disabled: true, run: reloadWhenSaved } });
  let timer;
  const deadline = new Promise((_, reject) => {
    timer = setTimeout(() => reject(saveCheckTimedOut), 30000);
  });
  try {
    await Promise.race([prepareUpdate(), deadline]);
    location.reload();
  } catch (error) {
    reloading = false;
    show({ text: error === saveCheckTimedOut ? "saveCheckTimedOut" : "refused", alert: true, action: { label: "reload", run: reloadWhenSaved } });
  } finally { clearTimeout(timer); }
};

const boot = async () => {
  describe();
  const support = browserSupportV1(window);
  if (support === "none") return show({ text: "unsupported", alert: true });
  remember();
  const warn = () => { if (support === "unsaved" && !browserCanKeepV1(window)) show({ text: "unsaved", alert: true, action: { label: "dismiss", run: () => show(null) } }); };
  show({ text: "starting", busy: true });
  const workers = navigator.serviceWorker;
  const manifestController = workers?.controller;
  const manifest = await release();
  if (manifestController && manifestController !== workers.controller) return reloadWhenSaved();
  announce(manifest);
  let verifiedController = manifestController, retired = false;
  const retire = () => {
    if (retired) return;
    retired = true;
    void reloadWhenSaved();
  };
  const verifyController = async (controller, canStart) => {
    const current = await release();
    if (!canStart()) return false;
    if (controller !== workers.controller || current.version !== manifest.version || current.entry !== manifest.entry) {
      retire();
      return false;
    }
    verifiedController = controller;
    return true;
  };
  const start = async (onStarted, canStart = () => !retired) => {
    const stop = watchStart(onStarted);
    try {
      const entry = new URL(manifest.entry.split("/").map(encodeURIComponent).join("/"), BASE);
      await applyStartupStyles(entry, canStart);
      if (!canStart()) return stop();
      const controller = workers?.controller;
      if (controller && controller !== verifiedController && !await verifyController(controller, canStart)) return stop();
      await import(entry.href);
    } catch (error) {
      stop();
      if (canStart()) throw error;
      return;
    }
    if (!canStart()) return stop();
    warn();
  };
  const offerOnline = cancel => new Promise(resolve => {
    show({ text: "starting", busy: true, alternate: { label: "online", run: () => { resolve(); cancel?.(); } } });
  });
  const register = async signal => {
    try {
      const registration = await workers.register(new URL("semio-offline.js", BASE), { scope: BASE.pathname, updateViaCache: "none" });
      if (signal && registration && !registration.active) await controlled(registration, signal);
      return registration;
    } catch (error) {
      if (!signal?.aborted) console.error(error);
    }
  };
  const fenceController = () => {
    let owner = workers.controller;
    const canStart = () => {
      const current = workers.controller;
      owner ??= current;
      if (owner && current !== owner) retire();
      return !retired;
    };
    workers.addEventListener("controllerchange", canStart);
    return canStart;
  };
  const watchFirstClaim = (canStart, onVerified) => {
    const claimed = async () => {
      const controller = workers.controller;
      if (!controller || !canStart()) return;
      workers.removeEventListener("controllerchange", claimed);
      try {
        if (controller === verifiedController || await verifyController(controller, canStart)) onVerified?.(controller);
      } catch (error) {
        if (canStart()) show({ text: "failed", action: { label: "retry", run: reloadWhenSaved } });
        console.warn(error);
      }
    };
    workers.addEventListener("controllerchange", claimed);
    void claimed();
  };
  const startControlled = async () => {
    const controller = workers.controller;
    const canStart = fenceController();
    const pending = register();
    await start(() => keepTheRest(controller), canStart);
    void pending.then(registration => { if (registration && canStart()) offer(registration); }).catch(error => console.error(error));
  };
  const startUncontrolled = (canStart = fenceController(), onVerified) =>
    start(() => watchFirstClaim(canStart, onVerified), canStart);
  if (workers?.controller) return startControlled();
  if (!workers) return start();
  const probe = new AbortController();
  const cache = await Promise.race([keeps(probe.signal), offerOnline(() => probe.abort())]);
  if (!cache) {
    if (!probe.signal.aborted) offlineUnavailable();
    return startUncontrolled();
  }
  if (workers.controller) return startControlled();
  const needed = manifest.files.filter(file => file.start);
  if (!(await download(needed.length ? { ...manifest, files: needed } : manifest, cache))) return startUncontrolled();
  const control = new AbortController();
  let onlineChosen = false;
  const online = offerOnline(() => {
    onlineChosen = true;
    control.abort();
  });
  let timer;
  const deadline = new Promise(resolve => {
    timer = setTimeout(() => { resolve(); control.abort(); }, 10000);
  });
  const pendingRegistration = register(control.signal);
  const registration = await Promise.race([online, deadline, pendingRegistration]).finally(() => clearTimeout(timer));
  const follow = registration || control.signal.aborted;
  const canStart = fenceController();
  show(null);
  await startUncontrolled(canStart, follow && !onlineChosen ? keepTheRest : undefined);
  if (registration && canStart()) offer(registration);
  else if (control.signal.aborted) {
    void pendingRegistration.then(late => { if (late && canStart()) offer(late); }).catch(error => console.error(error));
  }
};

boot().catch(error => {
  console.error(error);
  show({ text: "failed", action: { label: "retry", run: () => location.reload() } });
});

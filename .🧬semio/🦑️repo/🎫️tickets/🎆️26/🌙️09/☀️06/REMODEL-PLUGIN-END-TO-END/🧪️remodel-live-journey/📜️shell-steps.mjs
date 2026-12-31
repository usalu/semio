/** 🐚️ Journey steps for the shell of the static site: sample card, browser autosave, saved documents, refused storage, two tabs,
 * failed component download and narrow widths. Every step opens its own browser context as a visitor would (no query), takes
 * `shell-<name>.png` pictures into `--out`. The reopen, dismiss and empty-window steps are proofs of one build: reopen times a saved
 * document back to "saved" (red above 60 s), dismiss times a run's Dismiss (red above 5 s, `📓️dismiss-2026-12-25.md`), and the
 * hidden variant emulates a throttled tab in the page (timers clamped to 1 s, no animation frames; workers are untouched).
 * Registered by `📜️journey.mjs`, which hands in its helpers. */
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { createRequire } from "node:module";
import { estimateZoomV1, isZoomInV1 } from "./📜️zoom-scale.mjs";
import { waitForShellBoot } from "./📜️boot-wait.mjs";
import { exportRowActionV1 } from "./📜️export-row-action.mjs";
import { trackSessionLifecycleV1, closeUnadoptedContextV1 } from "./📜️session-lifecycle.mjs";
import { showDocumentLibraryV1, currentBrowserDocumentRowV1, browserDocumentRowV1 } from "./📜️document-library-journey.mjs";
import { IMPORT_OVERLAY_ASSET, IMPORT_OVERLAY_CORE, instrumentImportBundle } from "./📜️import-overlay.mjs";
const copy = process.env.SEMIO_PLAYGROUND_COPY;
const PNG = createRequire(copy ? resolve(copy, "package.json") : import.meta.url)("pngjs").PNG;

/** 🖼️ Reads the decoded thumbnail shown by the exact saved-document row. */
export async function savedThumbnailWitnessV1(row) {
  const image = row.locator('[data-semio-document-thumbnail="image"] > img');
  await image.waitFor({ state: "visible", timeout: 120000 });
  const result = await image.evaluate(async element => {
    for (let attempt = 0; attempt < 3; attempt++) {
      const url = element.currentSrc;
      try {
        await element.decode();
        if (url !== element.currentSrc) continue;
        const { naturalWidth: width, naturalHeight: height } = element;
        if (!url.startsWith("blob:") || width < 32 || height < 32 || width > 256 || height > 256) throw Error("Unexpected saved preview dimensions");
        const response = await fetch(url);
        if (!response.ok || response.headers.get("content-type") !== "image/png") throw Error("Saved preview is not a PNG");
        const blob = await response.blob();
        if (blob.size < 33 || blob.size > 1024 * 1024) throw Error("Unexpected saved preview size");
        const bytes = new Uint8Array(await blob.arrayBuffer());
        if (url === element.currentSrc) return { width, height, bytes: [...bytes] };
      } catch (error) {
        if (url === element.currentSrc) throw error;
      }
    }
    throw Error("The saved preview did not settle");
  });
  const bytes = Buffer.from(result.bytes);
  const decoded = PNG.sync.read(bytes);
  if (decoded.width !== result.width || decoded.height !== result.height) throw Error("Saved preview dimensions disagree");
  return { width: decoded.width, height: decoded.height, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
}


/** 🔠️ The words the steps expect, per browser locale, as the shell's own sources spell them. */
const WORDS = {
  "en-US": {
    language: "en",
    photos: "Import photos",
    heading: "No photos of your own yet? Try a sample.",
    own: "Your own photos and videos stay on this device.",
    close: "Close",
    minutes: count => `Reconstruction takes about ${count} min on a desktop computer.`,
    saved: "Saved in this browser",
    follower: "This drawing is open for editing in another tab. This tab only shows it.",
    full: "Not saved: the browser storage is full. Save the drawing to a file.",
    unavailable: "Not saved: this browser does not allow storage here",
    discard: "Changes that are not saved will be lost.",
    create: "New document",
    reopen: "Reopen last document",
    forget: "Forget saved copy",
  },
  "de-DE": {
    language: "de",
    photos: "Fotos importieren",
    heading: "Noch keine eigenen Fotos? Probieren Sie ein Beispiel.",
    own: "Eigene Fotos und Videos bleiben auf diesem Gerät.",
    close: "Schließen",
    minutes: count => `Die Rekonstruktion dauert auf einem Desktop-Rechner etwa ${count} Min.`,
    saved: "In diesem Browser gespeichert",
    follower: "Diese Zeichnung ist in einem anderen Tab zum Bearbeiten offen. Dieser Tab zeigt sie nur an.",
    full: "Nicht gespeichert: Der Speicher des Browsers ist voll. Speichere die Zeichnung in eine Datei.",
    unavailable: "Nicht gespeichert: Dieser Browser erlaubt hier keine Speicherung",
    discard: "Nicht gespeicherte Änderungen gehen verloren.",
    create: "Neues Dokument",
    reopen: "Letztes Dokument wieder öffnen",
    forget: "Gespeicherte Kopie vergessen",
  },
};

const OFFER = "[data-semio-sample-offer]";
const BAND = "[data-semio-save-state]";
const DATABASE = "semio-local-documents";
const LEGACY_DATABASE = "semio-browser-documents";
const SWITCH = "semio-journey-storage";

/** 🈵️ Runs before a script that names the document database: while switched to `full`, writing an archive exceeds the quota. */
const FULL_STORAGE = `;(()=>{let full=false;new BroadcastChannel("${SWITCH}").onmessage=event=>{full=event.data==="full"};const put=IDBObjectStore.prototype.put;IDBObjectStore.prototype.put=function(...args){if(full&&this.name==="checkpoints")throw new DOMException("journey","QuotaExceededError");return put.apply(this,args)}})();\n`;

/** 🚫️ Refuses the document database to the page, as a window without storage does. */
function refuseStorage(name) {
  const open = IDBFactory.prototype.open;
  IDBFactory.prototype.open = function (database, ...rest) {
    if (database === name) throw new DOMException("journey", "SecurityError");
    return open.call(this, database, ...rest);
  };
}

const OPEN_LIMIT_MS = 60_000;
const OPEN_PROBE_LIMIT_MS = Number(process.env.SEMIO_REMODEL_OPEN_PROBE_MS ?? OPEN_LIMIT_MS);
const DISMISS_LIMIT_MS = 5_000;
const COVER = "[data-semio-starting-cover], [data-semio-document-switch]";

/** 👀️ Records, across reloads, whether the opening cover showed, its progress values and when it left. */
function watchCover({ selector, band }) {
  const key = "journey-cover";
  const transitions = window.__semioJourneyOpeningTransitions = [];
  let previous;
  const note = () => {
    const cover = document.querySelector(selector), known = JSON.parse(sessionStorage.getItem(key) ?? "null");
    const bar = cover?.querySelector("progress"), value = bar?.getAttribute("value") ?? null;
    const status = document.querySelector(band)?.getAttribute("data-semio-save-state") ?? null;
    const identity = JSON.stringify([status, Boolean(cover), value]);
    if (previous !== identity) {
      previous = identity;
      if (transitions.length === 64) transitions.shift();
      transitions.push({ ms: Math.round(performance.now()), status, cover: Boolean(cover), value });
    }
    if (cover) {
      const row = known ?? { bar: false, values: [], gone: false };
      row.bar ||= !!bar;
      row.gone = false;
      if (value !== null && row.values.at(-1) !== value) row.values.push(value);
      sessionStorage.setItem(key, JSON.stringify(row));
    } else if (known && !known.gone) sessionStorage.setItem(key, JSON.stringify({ ...known, gone: true }));
  };
  new MutationObserver(note).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["value", "data-semio-save-state"] });
}

function openingState({ band, cover }) {
  const state = document.querySelector(band)?.getAttribute("data-semio-save-state") ?? null;
  const witness = JSON.parse(sessionStorage.getItem("journey-cover") ?? "null");
  const stalled = [...document.querySelectorAll('[role="alert"]')].some(node => /stopped loading\.|wird nicht fertig geladen\./u.test(node.textContent ?? ""));
  return { state, stalled, openingComplete: witness?.gone === true && !document.querySelector(cover) };
}

/** 🙈️ While `journey-hidden` is set: the page reports hidden, its timers fire at most once a second and no animation frame runs, as a background tab does. Dedicated workers keep their own timers. */
function throttleAsHidden() {
  const hidden = () => sessionStorage.getItem("journey-hidden") === "1";
  Object.defineProperty(Document.prototype, "visibilityState", { configurable: true, get: () => (hidden() ? "hidden" : "visible") });
  Object.defineProperty(Document.prototype, "hidden", { configurable: true, get: hidden });
  for (const name of ["setTimeout", "setInterval"]) {
    const own = window[name].bind(window);
    window[name] = (run, delay, ...rest) => own(run, hidden() ? Math.max(1000, delay ?? 0) : delay, ...rest);
  }
  const frame = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = run => frame(time => (hidden() ? window.setTimeout(() => run(performance.now()), 1000) : run(time)));
}

/** ✂️ A server that announces the whole body and closes after half of it. */
async function cutServer(bodies) {
  const server = createServer(socket => {
    socket.on("error", () => {});
    socket.once("data", request => {
      const key = String(request).split(" ")[1]?.slice(1);
      const body = bodies.get(key);
      if (!body) return socket.end("HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
      socket.write(`HTTP/1.1 200 OK\r\ncontent-type: application/octet-stream\r\ncontent-length: ${body.length}\r\naccess-control-allow-origin: *\r\ncross-origin-resource-policy: cross-origin\r\nconnection: close\r\n\r\n`);
      socket.end(body.subarray(0, body.length >> 1));
    });
  });
  await new Promise(done => server.listen(0, "127.0.0.1", done));
  return { port: server.address().port, close: () => server.close() };
}

/** 📤️ Exports the current model through its actual GLB panel action. */
export async function exportPanelGlbV1(session, out, fileName) {
  await session.show("remodeling.export");
  const row = session.page.locator('[id="panel:remodeling.export/remodeling-export.glb"]');
  const [got] = await Promise.all([
    session.page.waitForEvent("download", { timeout: 180000 }),
    exportRowActionV1(row, session.locale).click({ timeout: 15000 }),
  ]);
  const path = join(out, fileName ?? got.suggestedFilename());
  await got.saveAs(path);
  return { path, name: got.suggestedFilename(), bytes: readFileSync(path) };
}

/** 🪜️ The shell steps, built on the helpers of the journey. */
export function shellSteps({ paint, orbitFrames, must, out, repo, base, reconstruct, modelPicture, changedShare, download, readGlb, watchRefusals, mustNotRefuse, menu, exportReconstructionMesh, sameReconstructionWitnessV1 }) {
  const manifest = () => JSON.parse(readFileSync(join(repo, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🔣️.json"), "utf8"));
  const photoSample = () => {
    const found = manifest().samples.find(sample => sample.action === "importFrames" && sample.enabled !== false);
    must(found, "the sample manifest offers no photo sample");
    must(found.files.length === 24, `the photo sample holds ${found.files.length} pictures, not 24`);
    return found;
  };

  const shot = (session, name) => session.page.screenshot({ path: join(out, `shell-${name}.png`) });
  const see = async (locator, name, timeout = 30000) => {
    must(await locator.waitFor({ state: "visible", timeout }).then(() => true, () => false), `not visible: ${name}`);
    return locator;
  };
  const gone = async (locator, name, timeout = 30000) => must(await locator.waitFor({ state: "detached", timeout }).then(() => true, () => false), `still there: ${name}`);

  const ready = async session => {
    await waitForShellBoot({ records: session.console, since: session.bootConsoleStart, waitForReady: timeout => session.page.locator("[data-semio-os-ready]").first().waitFor({ timeout }).then(() => true, error => { if (error.name === "TimeoutError") return false; throw error; }) });
    await session.page.waitForTimeout(2000);
  };

  const open = async (state, { locale = "en-US", viewport = { width: 1440, height: 900 }, context, setup, wait = true, mobile = false } = {}) => {
    let owned = false, adopted = false;
    try {
    if (!context) {
      await state.session?.close();
      state.session = undefined;
      context = await state.browser.newContext({ viewport, locale, acceptDownloads: true, hasTouch: mobile, isMobile: mobile });
      owned = true;
      await setup?.(context);
    }
    if (process.env.SEMIO_REMODEL_IMPORT_OVERLAY === "1") {
      if (process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256 !== IMPORT_OVERLAY_CORE) throw new Error("import overlay requires the exact 9ab optimized core digest");
      await context.route("**/" + IMPORT_OVERLAY_ASSET, async route => {
        const response = await route.fetch();
        if (!response.ok()) throw new Error("import overlay source response failed: " + response.status());
        const body = instrumentImportBundle(await response.body());
        await route.fulfill({ response, body });
      });
    }
    const page = await context.newPage();
    if (process.env.SEMIO_BROWSER_FOLDER_ONLY === "1")
      await page.addInitScript(() => localStorage.setItem("SEMIO_TEST_FOLDER_ONLY", "1"));
    const console_ = [], importDispatch = [], started = Date.now();
    const record = (kind, value) => console_.push({ at: (Date.now() - started) / 1000, kind, text: String(value).slice(0, 1500) });
    if (process.env.SEMIO_BROWSER_TRACE_RESIZE === "1") {
      await page.addInitScript(({ defer, recent }) => {
        const last = [];
        const OriginalObserver = window.ResizeObserver;
        const layout = () => [...document.querySelectorAll('[data-slot="mode-body"], [data-slot="window-body"], [data-slot="window-dead-line-scroll"], [data-slot="shared-border-row"]')]
          .map(target => {
            const box = target.getBoundingClientRect();
            return [target.getAttribute("data-slot"), box.width, box.height];
          });
        window.ResizeObserver = class extends OriginalObserver {
          constructor(callback) {
            const origin = new Error().stack?.split("\n").slice(1, 4);
            super((entries, observer) => {
              const targets = entries.map(({ target, contentRect }) => [
                target.localName, target.id, target.getAttribute("data-slot"),
                target.parentElement?.getAttribute("data-slot"),
                Math.round(contentRect.width), Math.round(contentRect.height),
              ]);
              last.push({ origin, targets });
              if (last.length > recent) last.shift();
              if (defer === "*" || defer?.split(",").some(match => origin?.some(frame => frame.includes(match))))
                requestAnimationFrame(() => callback(entries, observer));
              else {
                const before = layout();
                const styles = entries.map(({ target }) => target.getAttribute("style"));
                callback(entries, observer);
                const styled = entries.flatMap(({ target }, index) => styles[index] !== target.getAttribute("style") ? [{ slot: target.getAttribute("data-slot"), before: styles[index], after: target.getAttribute("style") }] : []);
                if (styled.length) last.push({ styledByCallback: origin, styled });
                const after = layout();
                const moved = after.flatMap((box, index) => {
                  const row = before[index];
                  return row?.[0] === box[0] && (row[1] !== box[1] || row[2] !== box[2]) ? [{ before: row, after: box }] : [];
                });
                if (moved.length) last.push({ resizedByCallback: origin, moved });
              }
            });
          }
        };
        window.addEventListener("error", event => {
          if (event.message?.startsWith("ResizeObserver loop"))
            last.forEach(data => console.warn("semio.resize-observer", JSON.stringify(data)));
        });
      }, { defer: process.env.SEMIO_BROWSER_DEFER_RESIZE, recent: Number(process.env.SEMIO_BROWSER_RESIZE_RECENT) || 10 });
    }
    page.on("console", message => {
      if (process.env.SEMIO_REMODEL_IMPORT_OVERLAY === "1" && message.text().startsWith("semio.import-diagnostic ")) {
        const line = message.text().slice("semio.import-diagnostic ".length);
        try { importDispatch.push(JSON.parse(line)); } catch {}
        appendFileSync(join(out, "import-dispatch-diagnostics.jsonl"), line + "\n");
      }
      if (process.env.SEMIO_BROWSER_TRACE_FOLDER === "1" && message.text().startsWith("semio.folder "))
        appendFileSync(join(out, "folder-trace.jsonl"), `${message.text().slice("semio.folder ".length)}\n`);
      if (message.type() === "error" || message.text().startsWith("semio.resize-observer"))
        record(message.type(), message.text());
    });
    page.on("pageerror", error => record("pageerror", [String(error), error.stack].filter(Boolean).join("\n")));
    const lifecycle = trackSessionLifecycleV1(state.browser, context, page);
    const session = {
      context,
      page,
      lifecycle: lifecycle.events,
      locale,
      words: WORDS[locale],
      console: console_,
      importDispatch,
      marks: {},
      text: () => page.evaluate(() => document.body.innerText.replace(/\s+/g, " ")),
      async healthy() {
        const text = await session.text();
        const trapped = ["Plugin Recovery", "Plugin-Wiederherstellung", "native turn capacity"].find(word => text.includes(word));
        must(!trapped, `page shows "${trapped}"`);
        const thrown = console_.find(row => row.kind === "pageerror");
        must(!thrown || session.expectsFailure, `page error: ${thrown?.text.slice(0, 400)}`);
        return text;
      },
      close: async () => { try { await context.close(); } finally { lifecycle.dispose(); } },
      marks: {},
      panel: id => page.locator(`[id="${id}"]`),
      async show(id) {
        const tab = page.locator(`[id="${id}"]`).first();
        await tab.waitFor({ state: "visible", timeout: 30000 });
        if ((await tab.getAttribute("aria-selected")) !== "true" && (await tab.getAttribute("aria-pressed")) !== "true") await tab.click();
        await page.waitForTimeout(800);
      },
      async idle({ quiet = 5, timeout = 600 } = {}) {
        const deadline = Date.now() + timeout * 1000;
        let previous = "", calm = 0;
        while (Date.now() < deadline) {
          await page.waitForTimeout(1000);
          const text = await session.healthy();
          calm = (await page.locator("progress").count()) === 0 && text === previous ? calm + 1 : 0;
          previous = text;
          if (calm >= quiet) return text;
        }
        must(false, `not idle within ${timeout} s: ${previous.slice(0, 400)}`);
      },
    };
    state.session = session;
    adopted = true;
    session.bootConsoleStart = console_.length;
    await page.goto(base, { timeout: 120000 });
    if (wait) await ready(session);
    return session;
    } catch (error) {
      await closeUnadoptedContextV1(context, owned, adopted).catch(() => {});
      throw error;
    }
  };

  const reload = async session => {
    session.bootConsoleStart = session.console.length;
    await session.page.reload({ timeout: 120000 });
    await ready(session);
  };
  const reloadBy = async (session, control) => {
    session.bootConsoleStart = session.console.length;
    await Promise.all([session.page.waitForEvent("load", { timeout: 120000 }), control.click()]);
    await ready(session);
  };
  const showMedia = async session => {
    const tab = session.page.locator('[id="remodeling.media"]').first();
    await see(tab, "Media panel tab");
    if ((await tab.getAttribute("aria-selected")) !== "true" && (await tab.getAttribute("aria-pressed")) !== "true") await tab.click();
    await session.page.waitForTimeout(800);
  };
  const photoCount = async session => {
    const groups = (await session.healthy()).matchAll(/\b(\d+) (?:photos?|Fotos?) · \d+\s*[×x]\s*\d+/g);
    return Array.from(groups, group => Number(group[1])).reduce((total, count) => total + count, 0);
  };
  const importDiagnostic = async (session, enabled, phase, extra = {}) => {
    if (!enabled || process.env.SEMIO_REMODEL_IMPORT_DIAGNOSTICS !== "1") return;
    try {
      const observed = await session.page.evaluate(() => ({
        viewport: { width: innerWidth, height: innerHeight },
        text: document.body?.innerText?.replace(/\s+/g, " ").slice(0, 12000) ?? "",
        inputs: [...document.querySelectorAll('input[type="file"]')].map(input => ({ accept: input.accept, multiple: input.multiple, files: input.files?.length ?? 0 })),
        streams: [...document.querySelectorAll('[id*="remodeling-media.stream."]')].map(element => ({ id: element.id, text: element.innerText?.replace(/\s+/g, " ").slice(0, 500) ?? "" })).slice(0, 30),
      }));
      const refusals = observed.text.match(/[^.]{0,100}(?:refus(?:ed|al)|failed|could not|error|abgelehnt|fehlgeschlagen|nicht möglich)[^.]{0,160}/gi) ?? [];
      delete observed.text;
      appendFileSync(join(out, "empty-window-import-diagnostics.jsonl"), JSON.stringify({ at: new Date().toISOString(), phase, ...extra, ...observed, refusals }) + "\n");
    } catch (error) {
      appendFileSync(join(out, "empty-window-import-diagnostics.jsonl"), JSON.stringify({ at: new Date().toISOString(), phase, ...extra, diagnosticError: String(error) }) + "\n");
    }
  };
  const holds = async (session, count, timeout = 240, diagnose = false) => {
    await showMedia(session);
    const deadline = Date.now() + timeout * 1000;
    let lastReport = 0, lastCount;
    for (;;) {
      let observed;
      try { observed = await photoCount(session); }
      catch (error) { await importDiagnostic(session, diagnose, "count-error", { expected: count, error: String(error) }); throw error; }
      if (diagnose && (observed !== lastCount || Date.now() - lastReport >= 5000)) {
        await importDiagnostic(session, true, "count", { expected: count, observed, remainingMs: Math.max(0, deadline - Date.now()) });
        lastReport = Date.now(); lastCount = observed;
      }
      if (observed === count) break;
      if (diagnose && process.env.SEMIO_REMODEL_IMPORT_DIAGNOSTIC_FAST === "1" && process.env.SEMIO_REMODEL_IMPORT_OVERLAY === "1") {
        const latest = new Map(session.importDispatch.filter(row => row.total === count && Number.isInteger(row.index) && row.index >= 0 && row.index < count).map(row => [row.index, row]));
        const ended = [...latest.values()];
        const terminal = session.importDispatch.filter(row => row.phase === "loop-end" && row.total === count && Number.isFinite(row.at)).at(-1);
        const settledAt = terminal?.at ?? (latest.size === count && ended.every(row => (row.phase === "resolved" || row.phase === "rejected") && Number.isFinite(row.at)) ? Math.max(...ended.map(row => row.at)) : null);
        if (settledAt !== null && Date.now() - settledAt >= 15000) {
          await importDiagnostic(session, true, "settled-count-mismatch", { expected: count, observed, dispatch: ended, terminal: terminal ?? null });
          must(false, `diagnostic: per-file dispatch settled or ended but the visible count is ${observed}, expected ${count}, after 15 s`);
        }
      }
      must(Date.now() < deadline, `the document holds ${await photoCount(session)} photos, not ${count}, after ${timeout} s`);
      await session.page.waitForTimeout(1000);
    }
  };
  const smallPhotos = (session, from, count) => paint(session, Array.from({ length: count }, (_, at) => ({ width: 320, height: 240, type: "image/jpeg", frame: from + at, name: `shell-photo-${from + at}.jpg` })));
  const importPhotos = async (session, files, diagnose = false) => {
    await showMedia(session);
    await importDiagnostic(session, diagnose, "before-chooser", { expected: files.length });
    const chooser = session.page.waitForEvent("filechooser", { timeout: 30000 });
    await session.page.getByText(session.words.photos, { exact: true }).first().click();
    const selected = await chooser;
    if (diagnose && process.env.SEMIO_REMODEL_IMPORT_DIAGNOSTICS === "1") await importDiagnostic(session, true, "chooser-open", { expected: files.length, multiple: selected.isMultiple() });
    await selected.setFiles(files);
    await importDiagnostic(session, diagnose, "files-set", { expected: files.length });
  };
  const band = async (session, state, words, timeout = 120000) => {
    const code = { saved: "saved", follower: "browser-follower", full: "browser-quota", unavailable: "browser-unavailable" }[state];
    must(code, `unsupported browser document state ${state}`);
    const found = await see(session.page.locator(`[data-semio-save-state="${code}"]`).first(), `saved state "${state}"`, timeout);
    if (words) must((await found.innerText()).includes(words), `saved state ${state} reads "${await found.innerText()}", not "${words}"`);
    return found;
  };
  const action = (session, name) => session.page.locator(`${BAND} [data-semio-browser-document-action="${name}"]`).first();
  const warnsOnLeave = session => session.page.evaluate(() => !window.dispatchEvent(new Event("beforeunload", { cancelable: true })));
  const threeSaved = async session => {
    await importPhotos(session, await smallPhotos(session, 0, 3));
    await holds(session, 3);
    await band(session, "saved", session.words.saved);
  };

  const sampleCard = async (session, sample) => {
    const { page, words } = session;
    const card = await see(page.locator(`${OFFER}[role="region"]`), "sample card");
    for (const choice of manifest().samples.filter(entry => entry.enabled !== false)) {
      await page.keyboard.press("Tab");
      const focused = await page.evaluate(() => document.activeElement?.closest("[data-semio-sample]")?.getAttribute("data-semio-sample"));
      must(focused === choice.id, `${session.locale}: expected keyboard focus on ${choice.id}, got ${focused}`);
    }
    const said = await card.innerText();
    for (const expected of [words.heading, sample.title[words.language], sample.detail[words.language], words.minutes(sample.minutes), words.own, words.close]) must(said.includes(expected), `${session.locale}: the card does not say "${expected}": ${said}`);
    return card;
  };
  const loadSample = async (session, sample) => {
    await session.page.locator(`[data-semio-sample="${sample.id}"]`).click();
    await holds(session, sample.files.length, 600);
    await gone(session.page.locator(OFFER), "sample card after the import");
  };

  const failedDownload = async (state, locale, kind) => {
    const bodies = new Map(), cut = kind === "cut" ? await cutServer(bodies) : null;
    let failing = true, hits = 0;
    const intercepted = new Set();
    try {
      const manifestPath = "/🧾️packed.json";
      const listed = await fetch(new URL(manifestPath, base)).then(response => (response.ok && response.headers.get("content-type")?.includes("json") ? response.json() : null));
      const parts = new Set((listed?.files ?? []).filter(file => file.path.includes("plugin-modules/📸️remodel/")).flatMap(file => file.parts.map(part => `/${part.path}`)));
      const component = url => {
        const path = decodeURIComponent(url.pathname);
        if (kind === "manifest") return path === manifestPath;
        return parts.size > 0 ? parts.has(path) : path.includes("plugin-modules/📸️remodel/") && /\.wasm(\.gz\.bin)?$/.test(path);
      };
      const session = await open(state, {
        locale,
        wait: false,
        setup: context =>
          context.route(component, async route => {
            if (!failing) return route.continue();
            hits++;
            intercepted.add(decodeURIComponent(new URL(route.request().url()).pathname));
            if (!cut) return route.fulfill({ status: kind === "manifest" ? 503 : 500, body: "journey" });
            const key = String(hits);
            const answer = await fetch(route.request().url());
            bodies.set(key, Buffer.from(await answer.arrayBuffer()));
            return route.continue({ url: `http://127.0.0.1:${cut.port}/${key}` });
          }),
      });
      session.expectsFailure = true;
      const { page } = session;
      const packedAlert = '[data-semio="packed-load"]:has([role="alert"])';
      const alert = page.locator(parts.size > 0 || kind === "manifest" ? packedAlert : `#semio-boot[role="alert"], ${packedAlert}`).first();
      await see(alert, `${kind} download message`, 180000);
      must(hits > 0, "no component download was intercepted");
      const said = await alert.innerText();
      const expected = locale === "de-DE" ? /konnte nicht geladen werden|Neu laden|erneut/i : /failed|could not|Reload|again/i;
      must(expected.test(said), `${locale}: the ${kind} message reads "${said}"`);
      const button = await see(alert.getByRole("button").first(), "Reload in the message");
      await shot(session, `download-${kind}-${session.words.language}`);
      failing = false;
      await reloadBy(session, button);
      await gone(page.locator('#semio-boot, [data-semio="packed-load"]'), "download message after Reload", 180000);
      await see(page.locator('[id="remodeling.media"]').first(), "Media panel tab after Reload");
      session.expectsFailure = false;
      session.console.length = 0;
      await shot(session, `download-${kind}-recovered-${session.words.language}`);
      return { said, hits, paths: [...intercepted] };
    } finally {
      cut?.close();
    }
  };


  /** 🧮️ What the document shows of itself right now: the photo count of the Media panel and the Results lines (cameras, vertices, triangles). */
  const glance = async session => {
    await showMedia(session);
    const photos = await photoCount(session);
    await session.show("remodeling.results");
    await session.healthy();
    const results = await session.page.evaluate(() => ["mesh", "sparse", "dense", "trajectory", "geo"].map(id => {
      const selector = `[id$="remodeling-results.${id}"]`;
      const row = [...document.querySelectorAll(selector)].find(element => element.getClientRects().length > 0);
      return row?.innerText?.replace(/\s+/gu, " ").trim() ?? "";
    }));
    return { photos, results };
  };
  const summary = async session => {
    await session.show("remodeling.results");
    await session.idle({ quiet: 3, timeout: 120 });
    const shown = await glance(session);
    must(shown.results.every(Boolean), `Results rows missing: ${JSON.stringify(shown.results)}`);
    return shown;
  };
  const figure = () => {
    const sample = manifest().samples.find(entry => entry.action === "importModel");
    must(sample, "the test fixture manifest has no finished model");
    return sample;
  };
  const kinds = {
    finished: async session => {
      const sample = await see(session.page.locator(`[data-semio-sample="${figure().id}"]`), "finished model in the served site");
      await sample.click();
      await gone(session.page.locator(OFFER), "sample card after the finished model");
    },
    photos: session => loadSample(session, photoSample()),
    glb: async session => {
      await showMedia(session);
      const chooser = session.page.waitForEvent("filechooser", { timeout: 30000 });
      await session.page.getByText(session.locale === "de-DE" ? "Modell importieren" : "Import model", { exact: true }).first().click();
      await (await chooser).setFiles(join(repo, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets", figure().files[0].path));
    },
  };
  const openingEvidence = session => session.page.evaluate(() => ({
    cover: JSON.parse(sessionStorage.getItem("journey-cover") ?? "null"),
    transitions: window.__semioJourneyOpeningTransitions ?? [],
    timing: performance.getEntriesByName("semio.document.archive.transfer", "measure")
      .slice(-3).map(entry => ({ duration: entry.duration, detail: entry.detail })),
  }));
  /** ⏱️ Waits until the document that was saved is on screen again: "saved", no cover, and the same photos and results. The band alone is no proof, an empty editor may call itself saved. */
  const opened = async (session, start, label, name, before) => {
    let shown = null, ms = 0, unopenedSince = null, falseAlarmMs = 0;
    for (;;) {
      const { state, stalled, openingComplete } = await session.page.evaluate(openingState, { band: BAND, cover: COVER });
      ms = Date.now() - start;
      if (state === "saved" && openingComplete && !stalled && ms <= OPEN_PROBE_LIMIT_MS) {
        shown = await glance(session).catch(error => ({ photos: -1, results: String(error.message ?? error).slice(0, 200) }));
        ms = Date.now() - start;
        if (ms <= OPEN_PROBE_LIMIT_MS && shown.photos === before.photos &&
            (before.results === null || JSON.stringify(shown.results) === JSON.stringify(before.results))) break;
      }
      if (stalled) unopenedSince ??= Date.now();
      else if (unopenedSince !== null) [falseAlarmMs, unopenedSince] = [falseAlarmMs + Date.now() - unopenedSince, null];
      const failed = (unopenedSince !== null && Date.now() - unopenedSince > 5000) || ms > OPEN_PROBE_LIMIT_MS;
      if (failed) {
        const evidence = await openingEvidence(session).catch(error => ({ error: String(error) }));
        writeFileSync(join(out, `reopen-${name}-${label}-evidence.json`), JSON.stringify({ ms, state, before, shown, ...evidence }, null, 2));
        await shot(session, `reopen-${name}-${label}`);
      }
      must(!failed, `${label}: not reopened after ${ms} ms: the band (${state}) reads "${await session.page.locator(BAND).first().innerText().catch(() => "nothing")}", the document shows ${JSON.stringify(shown)} instead of ${JSON.stringify(before)}`);
      await session.page.waitForTimeout(500);
    }
    await shot(session, `reopen-${name}-${label}`);
    const { cover, timing } = await openingEvidence(session);
    await session.healthy();
    must(falseAlarmMs < 1000, `${label}: reopened in ${ms} ms, but it first said for ${falseAlarmMs} ms that the document could not be opened`);
    return { ms, cover: cover?.bar === true, progress: cover?.values.slice(-5) ?? [], timing };
  };
  const forgetCover = (session, hidden) => session.page.evaluate(flag => {
    sessionStorage.removeItem("journey-cover");
    sessionStorage.setItem("journey-hidden", flag ? "1" : "0");
  }, hidden);
  async function captureSavedArchive(session, name) {
    if (process.env.SEMIO_CAPTURE_FOLDER_ARCHIVE === "1") {
      const archive = await session.page.evaluate(async database => {
        const read = request => new Promise((resolve, reject) => {
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
        const db = await read(indexedDB.open(database));
        try {
          const heads = await read(db.transaction("heads").objectStore("heads").getAll());
          const head = heads.find(entry => entry.path.includes("/autosave/") && entry.path.includes("remodel"));
          if (!head) throw new Error("Remodel's saved archive is missing");
          const archive = await read(db.transaction("archives").objectStore("archives").get(head.key));
          if (!(archive instanceof Uint8Array) || archive.byteLength !== head.bytes) throw new Error("Remodel's archive extent changed");
          return new Promise((resolve, reject) => {
            const reader = new FileReader();
            reader.onload = () => resolve(reader.result.split(",", 2)[1]);
            reader.onerror = () => reject(reader.error);
            reader.readAsDataURL(new Blob([archive]));
          });
        } finally {
          db.close();
        }
      }, LEGACY_DATABASE);
      writeFileSync(join(out, `${name}.semio-archive`), Buffer.from(archive, "base64"));
    }
  }

  const reopen = async (state, kind, { hidden = false, locale = "en-US", requireBoth = false } = {}) => {
    const name = `${kind}${hidden ? "-hidden" : ""}${locale === "de-DE" ? "-de" : ""}`;
    const route = process.env.SEMIO_REMODEL_OPEN_ROUTE ?? "both";
    must(route === "both" || route === "list", "invalid saved-document probe route");
    must(!requireBoth || route === "both", "this probe requires reload and saved-list reopen");
    const session = await open(state, { locale, setup: async context => {
      await context.addInitScript(throttleAsHidden);
      await context.addInitScript(watchCover, { selector: COVER, band: BAND });
    } });
    await kinds[kind](session);
    await band(session, "saved", session.words.saved, 600000);
    await session.idle({ quiet: 5, timeout: 600 });
    const before = await summary(session);
    const initialLibrary = await showDocumentLibraryV1(session);
    const initialRow = currentBrowserDocumentRowV1(initialLibrary);
    await initialRow.waitFor({ state: "visible", timeout: 120000 });
    const documentId = await initialRow.getAttribute("data-semio-document-id");
    must(documentId, "the current browser document has no catalogue identity");
    await session.page.keyboard.press("Escape");
    await initialLibrary.waitFor({ state: "hidden" });
    await shot(session, `reopen-${name}-before`);
    await captureSavedArchive(session, `current-${name}`);
    let reloaded = null;
    if (route === "both") {
      await forgetCover(session, hidden);
      const start = Date.now();
      await session.page.reload({ timeout: 120000 });
      reloaded = await opened(session, start, "after-reload", name, before);
      await band(session, "saved", session.words.saved);
      await session.page.evaluate(() => sessionStorage.setItem("journey-hidden", "0"));
    }
    const library = await showDocumentLibraryV1(session);
    await library.getByRole("button", { name: session.words.create, exact: true }).click();
    await library.waitFor({ state: "hidden", timeout: 120000 });
    await showMedia(session);
    must((await photoCount(session)) === 0, "the new document still holds photos");
    const savedLibrary = await showDocumentLibraryV1(session);
    const row = browserDocumentRowV1(savedLibrary, documentId);
    await row.waitFor({ state: "visible", timeout: 120000 });
    await forgetCover(session, hidden);
    const start = Date.now();
    await row.locator('[data-semio-action="open"]').click();
    const listed = await opened(session, start, "from-list", name, before);
    await band(session, "saved", session.words.saved);
    if (reloaded) must(reloaded.cover, `no opening cover with progress after reload in ${reloaded.ms} ms`);
    must(listed.cover, `no opening cover with progress after opening from the list in ${listed.ms} ms`);
    return { route, before, reloaded, listed };
  };

  const RUN = '[id^="panel:remodeling.run/"]';
  const START = '[id$="framework.toolRun.ready.toolRunStart"]';
  /** ⏱️ Clicks Dismiss inside the page and times, there, until the button is free and until no node of the run is left. */
  const timedDismiss = async (session, label) => {
    await session.show("remodeling.run");
    const dismiss = await see(session.page.locator(`${RUN}[id$=".toolRunDismiss"]`).first(), "Dismiss", 120000);
    must(await dismiss.isEnabled(), "Dismiss is disabled");
    await shot(session, `dismiss-${label}-before`);
    const times = await dismiss.evaluate((button, selector) => new Promise(done => {
      const start = performance.now();
      let free = null;
      const look = () => {
        const now = performance.now() - start;
        const current = document.getElementById(button.id);
        if (free === null && (!current || current.getAttribute("aria-busy") !== "true") && now > 20) free = now;
        const left = document.querySelectorAll(selector + '[id$=".toolRunDismiss"]').length;
        if (free !== null && left === 0) return done({ free: Math.round(free), gone: Math.round(now) });
        if (now > 120000) return done({ free: free === null ? null : Math.round(free), gone: null });
        setTimeout(look, 25);
      };
      button.click();
      look();
    }), RUN);
    await shot(session, `dismiss-${label}-after`);
    console.log(`dismiss ${label}: button free ${times.free} ms, run gone ${times.gone} ms`);
    must(times.free !== null && times.free <= DISMISS_LIMIT_MS, `${label}: the button is busy for ${times.free} ms`);
    must(times.gone !== null && times.gone <= DISMISS_LIMIT_MS, `${label}: the run group is left after ${times.gone} ms`);
    return times;
  };
  const startsAgain = async (session, label) => {
    const start = await see(session.page.locator(START).first(), "Start after Dismiss");
    const clicked = Date.now();
    await start.click();
    const moved = await session.page.waitForFunction(() => /(?:Running|Paused|Läuft|Pausiert) · /.test(document.body.innerText), null, { timeout: OPEN_LIMIT_MS }).then(() => true, () => false);
    const ms = Date.now() - clicked;
    await shot(session, `dismiss-${label}-start-again`);
    must(moved, `${label}: the new run stays at "Starting" for ${ms} ms`);
    await session.healthy();
    await session.page.locator(`${RUN}[id$=".toolRunAbort"]`).first().click({ timeout: 30000 }).catch(() => {});
    return ms;
  };
  const sampleDocument = async state => {
    const session = await open(state);
    await loadSample(session, photoSample());
    await band(session, "saved", session.words.saved, 600000);
    return session;
  };

  return [
    {
      id: "shell-large-archive-prepare",
      title: "Import 36 controlled pictures and a large mesh, then export the saved document",
      optional: true,
      async run(state) {
        const grid = process.env.SEMIO_REMODEL_LARGE_GRID;
        must(grid, "set SEMIO_REMODEL_LARGE_GRID to the large generated GLB");
        const sample = photoSample();
        const assets = join(repo, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets");
        const pictures = [...sample.files.map(file => join(assets, file.path)), ...orbitFrames.slice(0, 12)];
        const pictureSha256 = pictures.map(path => createHash("sha256").update(readFileSync(path)).digest("hex"));
        must(pictures.length === 36 && new Set(pictureSha256).size === 36, "the controlled picture sources are not distinct");
        const session = await open(state);
        await watchRefusals(session.page);
        await importPhotos(session, pictures);
        await holds(session, 36, 600);
        await showMedia(session);
        const chooser = session.page.waitForEvent("filechooser", { timeout: 30000 });
        await session.page.getByText("Import model", { exact: true }).first().click();
        await (await chooser).setFiles(grid);
        await session.show("remodeling.results");
        await session.page.waitForFunction(() => document.body.innerText.includes("250000 vertices, 498002 triangles") || (window.__refusals?.length ?? 0) > 0, null, { timeout: 600000 });
        await mustNotRefuse(session.page);
        await band(session, "saved", session.words.saved, 600000);
        await session.idle({ quiet: 5, timeout: 600 });
        const before = await summary(session);
        must(before.photos === 36 && before.results[0].includes("250000 vertices, 498002 triangles"), "the saved composite differs from its inputs");
        const [download] = await Promise.all([
          session.page.waitForEvent("download", { timeout: 120000 }),
          menu(session, "file", "exportArtifactDocument"),
        ]);
        const path = join(out, "large-composite.semio-archive");
        await download.saveAs(path);
        const bytes = readFileSync(path);
        const { largePortableExtentV1, nativeArchiveIdentityV1 } = await import("./📜️copy-witness.mjs");
        const canonicalBytes = largePortableExtentV1(bytes);
        const sha256 = createHash("sha256").update(bytes).digest("hex");
        const canonicalSha256 = createHash("sha256").update(bytes.subarray(16, 16 + canonicalBytes)).digest("hex");
        const nativeRoot = nativeArchiveIdentityV1(bytes);
        await session.healthy();
        return { sha256, canonicalSha256, canonicalBytes, portableBytes: bytes.length, nativeRoot, pictureSha256, gridSha256: createHash("sha256").update(readFileSync(grid)).digest("hex"), before };
      },
    },
    {
      id: "shell-large-archive-copy",
      title: "a saved large document can be copied while its original remains open",
      optional: true,
      async run(state) {
        const { makeLargeArchiveBackupV1 } = await import("./📜️large-archive-fixture.mjs");
        const { largePortableExtentV1, copiedDocumentIdsV1, nativeArchiveIdentityV1, completeNativeCopyRootsV1 } = await import("./📜️copy-witness.mjs");
        const fixture = await makeLargeArchiveBackupV1();
        const { receipt, ...file } = fixture;
        const original = await open(state);
        const choose = original.page.waitForEvent("filechooser", { timeout: 30000 });
        await menu(original, "file", "importArtifactDocument");
        await (await choose).setFiles(file);
        await band(original, "saved", original.words.saved, 600000);
        await original.idle({ quiet: 5, timeout: 600 });
        const before = await summary(original);
        must(before.photos === receipt.photos && before.results[0].includes(receipt.vertices + " vertices, " + receipt.triangles + " triangles"), "the original differs from the large fixture");
        const { browserDocumentRowsV1, saveCurrentBrowserDocumentV1 } = await import("./📜️document-library-journey.mjs");
        const portable = async (session, filename) => {
          const [download] = await Promise.all([
            session.page.waitForEvent("download", { timeout: 120000 }),
            menu(session, "file", "exportArtifactDocument"),
          ]);
          const path = join(out, filename);
          await download.saveAs(path);
          return readFileSync(path);
        };
        const originalBytes = await portable(original, "large-copy-source.semio-archive");
        const canonicalBytes = largePortableExtentV1(originalBytes);
        const source = nativeArchiveIdentityV1(originalBytes);
        const originalLibrary = await showDocumentLibraryV1(original);
        const active = currentBrowserDocumentRowV1(originalLibrary);
        await active.waitFor();
        const originalId = await active.getAttribute("data-semio-document-id");
        must(originalId, "the archived original has no catalogue identity");
        await original.page.keyboard.press("Escape");
        await originalLibrary.waitFor({ state: "hidden" });
        const follower = await open(state, { context: original.context });
        await band(follower, "follower", follower.words.follower, 120000);
        const library = await showDocumentLibraryV1(follower);
        const originRow = browserDocumentRowV1(library, originalId);
        await originRow.waitFor({ state: "visible", timeout: 120000 });
        const ids = () => browserDocumentRowsV1(library).evaluateAll(rows => rows.map(row => row.getAttribute("data-semio-document-id")));
        const beforeIds = await ids();
        await originRow.locator('[data-semio-action="duplicate"]').click();
        await follower.page.waitForFunction(count => {
          const panel = document.querySelector("[data-semio-document-library]");
          return (panel?.querySelectorAll("[data-semio-document-id]").length ?? 0) > count || panel?.querySelector('[role="alert"]') != null;
        }, beforeIds.length, { timeout: 600000 });
        const afterIds = await ids();
        if (afterIds.length <= beforeIds.length) throw Error(await library.getByRole("alert").first().innerText());
        const identities = copiedDocumentIdsV1(beforeIds, afterIds, originalId);
        await browserDocumentRowV1(library, identities.copy).locator('[data-semio-action="open"]').click();
        await library.waitFor({ state: "hidden", timeout: 600000 });
        await band(follower, "saved", follower.words.saved, 600000);
        await follower.idle({ quiet: 5, timeout: 600 });
        const copied = await summary(follower);
        must(JSON.stringify(copied) === JSON.stringify(before), "the copied reconstruction differs from its original");
        const copyPath = await saveCurrentBrowserDocumentV1(follower, join(out, "large-copy-result.semio-document"), 120000);
        const copy = nativeArchiveIdentityV1(readFileSync(copyPath));
        await original.page.bringToFront();
        const retained = await summary(original);
        must(JSON.stringify(retained) === JSON.stringify(before), "the original changed while the copy opened");
        await band(original, "saved", original.words.saved, 120000);
        const retainedBytes = await portable(original, "large-copy-retained.semio-archive");
        const retainedRoot = nativeArchiveIdentityV1(retainedBytes);
        const nativeRoots = { original: source.id, copy: copy.id, retained: retainedRoot.id, schema: source.schema };
        must(completeNativeCopyRootsV1(nativeRoots), "native root identity was reused or the donor changed");
        await shot(original, "large-archive-copy-original");
        return { fixtureSha256: receipt.sha256, portableSha256: receipt.portableSha256, canonicalBytes, identities, nativeRoots, before, copied, retained };
      },
    },
    {
      id: "shell-large-archive",
      title: "a large document imports from backup, saves, and reopens with its pictures and mesh",
      optional: true,
      async run(state) {
        const { makeLargeArchiveBackupV1 } = await import("./📜️large-archive-fixture.mjs");
        const backup = await makeLargeArchiveBackupV1();
        const { receipt, ...file } = backup;
        const session = await open(state);
        await watchRefusals(session.page);
        const chooser = session.page.waitForEvent("filechooser", { timeout: 30000 });
        await menu(session, "file", "importArtifactDocument");
        await (await chooser).setFiles(file);
        await session.show("remodeling.results");
        await session.page.waitForFunction(({ vertices, triangles }) => {
          const mesh = Array.from(document.querySelectorAll('[id$="remodeling-results.mesh"]'))
            .some(row => row.getClientRects().length > 0 && row.textContent.includes(`${vertices} vertices, ${triangles} triangles`));
          return mesh || (window.__refusals?.length ?? 0) > 0;
        }, receipt, { timeout: OPEN_LIMIT_MS });
        await mustNotRefuse(session.page);
        const before = await summary(session);
        must(before.photos === receipt.photos && before.results[0].includes(`${receipt.vertices} vertices, ${receipt.triangles} triangles`),
          `the opened backup has different content: ${JSON.stringify(before)}`);
        await band(session, "saved", session.words.saved, OPEN_LIMIT_MS);
        await session.page.addInitScript(watchCover, { selector: COVER, band: BAND });
        await forgetCover(session, false);
        const start = Date.now();
        await session.page.goto(base, { timeout: OPEN_LIMIT_MS });
        const reloaded = await opened(session, start, "after-reopen", "large-capture", before);
        must(reloaded.cover, "the archived reconstruction reopened without opening progress");
        return { archiveSha256: receipt.sha256, portableSha256: receipt.portableSha256, archiveBytes: receipt.bytes, before, reloaded };
      },
    },
    {
      id: "shell-reopen-reconstruction",
      needs: "save-reconstruction",
      title: "Opening Remodel again restores the finalized reconstruction and all 36 photos",
      async run(state) {
        const { session } = state;
        const before = await summary(session);
        must(before.photos === orbitFrames.length, `expected ${orbitFrames.length} photos before reopening, found ${before.photos}`);
        await captureSavedArchive(session, "current-reconstruction");
        let documentId, beforeThumbnail;
        if (state.authoredManifest) {
          const library = await showDocumentLibraryV1(session);
          const row = currentBrowserDocumentRowV1(library);
          await row.waitFor({ state: "visible", timeout: 120000 });
          documentId = await row.getAttribute("data-semio-document-id");
          must(documentId, "The reconstruction has no saved document identity");
          beforeThumbnail = await savedThumbnailWitnessV1(row);
          await session.page.keyboard.press("Escape");
          await library.waitFor({ state: "hidden" });
        }
        await session.page.addInitScript(watchCover, { selector: COVER, band: BAND });
        await forgetCover(session, false);
        const start = Date.now();
        await session.page.goto(base, { timeout: 120000 });
        const reloaded = await opened(session, start, "after-reopen", "reconstruction", before);
        must(reloaded.cover, `no opening cover with progress after reopening in ${reloaded.ms} ms`);
        if (!state.authoredManifest) return { before, reloaded };
        const reloadedExport = (await exportReconstructionMesh(session, "reconstruction-reloaded.glb", true)).witness;
        must(sameReconstructionWitnessV1(state.reconstructionExport, reloadedExport), "Reloaded reconstruction exported different geometry or an invalid texture");
        const library = await showDocumentLibraryV1(session);
        await library.getByRole("button", { name: WORDS["en-US"].create, exact: true }).click();
        await library.waitFor({ state: "hidden", timeout: 120000 });
        const savedLibrary = await showDocumentLibraryV1(session);
        const current = currentBrowserDocumentRowV1(savedLibrary);
        await current.waitFor({ state: "visible", timeout: 120000 });
        must(await current.getAttribute("data-semio-document-id") !== documentId, "New document did not replace the original before list reopen");
        const row = browserDocumentRowV1(savedLibrary, documentId);
        await row.waitFor({ state: "visible", timeout: 120000 });
        const listedThumbnail = await savedThumbnailWitnessV1(row);
        must(beforeThumbnail.sha256 === listedThumbnail.sha256, "The saved reconstruction preview changed after reload");
        await forgetCover(session, false);
        const listStart = Date.now();
        await row.locator('[data-semio-action="open"]').click();
        const listed = await opened(session, listStart, "from-list", "reconstruction", before);
        must(listed.cover, "The saved reconstruction opened from the list without progress");
        const listedExport = (await exportReconstructionMesh(session, "reconstruction-listed.glb", true)).witness;
        must(sameReconstructionWitnessV1(state.reconstructionExport, listedExport), "Listed reconstruction exported different geometry or an invalid texture");
        return { before, reloaded, listed, reloadedExport, listedExport, beforeThumbnail, listedThumbnail };
      },
    },
    {
      id: "shell-not-found",
      title: "a nested missing Pages URL offers a localized link back to Remodel",
      async run(state) {
        const page = await state.browser.newPage();
        try {
          const response = await page.goto(new URL("missing/nested/page", base).href);
          must(response?.status() === 404, `missing page returned ${response?.status()}`);
          const destinations = await page.getByRole("link").evaluateAll(links => links.map(link => link.href));
          const start = new URL("/", base).href;
          must(destinations.length === (state.authoredManifest ? 1 : 2) && destinations.every(url => url === start), `incorrect recovery links: ${JSON.stringify(destinations)}`);
          if (state.authoredManifest) {
            const messages = [];
            for (const locale of ["en", "de"]) {
              await page.locator(`[data-locale="${locale}"]`).click();
              await page.locator(`html[lang="${locale}"]`).waitFor();
              const alert = page.getByRole("alert");
              await alert.waitFor();
              messages.push((await alert.innerText()).trim());
            }
            must(messages.every(Boolean) && messages[0] !== messages[1], "the authored recovery notice did not change language");
          }
          const landing = await page.request.get(start);
          must(landing.ok(), `the recovery link returned ${landing.status()}`);
          return { status: response.status(), destinations };
        } finally {
          await page.close();
        }
      },
    },
    {
      id: "shell-model-controls",
      title: "the finished model renders and responds to pointer orbit and wheel zoom",
      async run(state) {
        const session = await open(state);
        const empty = await modelPicture(session);
        await kinds.finished(session);
        await session.idle({ quiet: 5, timeout: 180 });
        const before = await modelPicture(session);
        const drawnShare = await changedShare(session, empty, before);
        must(drawnShare > 0.02, `the finished model changed only ${drawnShare} of the empty view`);

        const canvas = session.page.locator('[data-slot="window"] canvas').first();
        const box = await canvas.boundingBox();
        must(box, "the finished model canvas is not visible");
        const x = box.x + box.width * 0.5;
        const y = box.y + box.height * 0.5;
        const mouse = session.page.mouse;
        await mouse.move(x, y);
        await mouse.down();
        await mouse.move(x + box.width * 0.2, y + box.height * 0.12, { steps: 15 });
        await mouse.up();
        await session.page.waitForTimeout(1000);
        const rotated = await modelPicture(session);
        const orbitShare = await changedShare(session, before, rotated);
        must(orbitShare > 0.01, `pointer orbit changed only ${orbitShare} of the view`);

        if (process.env.SEMIO_REMODEL_WHEEL_DIAGNOSTIC === "1") await session.page.evaluate(() => { window.__wheelEvidence = []; window.addEventListener("wheel", event => window.__wheelEvidence.push({ x: event.clientX, y: event.clientY, deltaY: event.deltaY, deltaMode: event.deltaMode, target: event.target?.tagName, prevented: event.defaultPrevented }), true); });
        await mouse.wheel(0, -400);
        await session.page.waitForTimeout(1000);
        const zoomed = await modelPicture(session);
        const zoomShare = await changedShare(session, rotated, zoomed);
        if (process.env.SEMIO_REMODEL_WHEEL_DIAGNOSTIC === "1") { writeFileSync(join(out, "wheel-before.png"), rotated); writeFileSync(join(out, "wheel-after.png"), zoomed); console.log("wheel diagnostic", JSON.stringify({ box, zoomShare, events: await session.page.evaluate(() => window.__wheelEvidence) })); }
        const original = PNG.sync.read(rotated), changed = PNG.sync.read(zoomed);
        must(original.width === changed.width && original.height === changed.height, "wheel images differ in size");
        const zoom = estimateZoomV1(original.data, changed.data, original.width, original.height);
        must(!isZoomInV1(estimateZoomV1(original.data, original.data, original.width, original.height)), "unchanged view falsely passed zoom registration");
        must(isZoomInV1(zoom), `wheel did not zoom the fixture in: ${JSON.stringify(zoom)}`);
        await session.healthy();
        must(!session.console.some(entry => entry.text.includes('dropped action "setHover"')), "orbit dispatched an undeclared hover action");
        await shot(session, "finished-model-controls");
        return { drawnShare, orbitShare, zoomShare, zoom };
      },
    },
    {
      id: "shell-export-finished",
      title: "the imported finished sample can be exported as a textured GLB",
      async run(state) {
        const session = await open(state);
        await kinds.finished(session);
        await session.idle({ quiet: 5, timeout: 180 });
        const file = await exportPanelGlbV1(session, out);
        return { file: file.path, ...readGlb(file.bytes) };
      },
    },
    {
      id: "shell-model-keyboard",
      title: "the focused Model viewport orbits the finished model with arrow keys",
      optional: true,
      async run(state) {
        const session = await open(state);
        await kinds.finished(session);
        await session.idle({ quiet: 5, timeout: 180 });
        const viewport = await see(session.page.locator('[tabindex="0"][aria-keyshortcuts~="ArrowRight"]:has(canvas)').first(), "keyboard-focusable Model viewport");
        await viewport.focus();
        must(await viewport.evaluate(element => element === document.activeElement), "the Model viewport did not receive focus");
        const before = await modelPicture(session);
        for (let turn = 0; turn < 4; turn++) await viewport.press("ArrowRight");
        await session.page.waitForTimeout(1000);
        const rotated = await changedShare(session, before, await modelPicture(session));
        must(rotated > 0.01, `arrow orbit changed only ${rotated} of the focused model view`);
        await session.healthy();
        await shot(session, "model-keyboard");
        return { rotated };
      },
    },
    {
      id: "shell-export-grid",
      title: "a large indexed GLB without normals can be imported and exported",
      async run(state) {
        const path = process.env.SEMIO_REMODEL_EXPORT_FIXTURE;
        must(path, "set SEMIO_REMODEL_EXPORT_FIXTURE to the generated grid GLB");
        const session = await open(state);
        await showMedia(session);
        await watchRefusals(session.page);
        const chooser = session.page.waitForEvent("filechooser", { timeout: 30000 });
        await session.page.getByText("Import model", { exact: true }).first().click();
        await (await chooser).setFiles(path);
        await session.show("remodeling.results");
        const displayed = await session.page.waitForFunction(
          () => document.body.innerText.includes("159500 triangles"),
          null,
          { timeout: 120000 },
        ).then(() => true, () => false);
        if (!displayed) {
          const notices = await session.page.evaluate(() => (window.__refusals ?? []).join("\n"));
          must(displayed, `the imported grid did not appear in Results\n${notices}`);
        }
        const file = await exportPanelGlbV1(session, out);
        const geometry = readGlb(file.bytes, process.env.SEMIO_REMODEL_EXPORT_FIXTURE_TEXTURE === "1");
        must(geometry.vertices === 80320 && geometry.triangles === 159500, JSON.stringify(geometry));
        return geometry;
      },
    },
    {
      id: "shell-reopen-finished",
      title: "the finished model is saved, reopens after a reload and from the list within 60 s under a cover with progress",
      run: state => reopen(state, "finished"),
    },
    {
      id: "shell-reopen-finished-german",
      title: "the finished model reopens from reload and the saved list with German status",
      run: state => reopen(state, "finished", { locale: "de-DE", requireBoth: true }),
    },
    {
      id: "shell-dismiss-finished",
      title: "Dismiss of a finished reconstruction of the sample takes under 5 s with autosave on, and Start goes past Starting",
      async run(state) {
        const session = await sampleDocument(state);
        await reconstruct(session);
        await shot(session, "dismiss-finished-run");
        const times = await timedDismiss(session, "finished");
        return { ...times, startAgainMs: await startsAgain(session, "finished") };
      },
    },
    {
      id: "shell-dismiss-aborted",
      title: "Dismiss of a run aborted after its first preview takes under 5 s with autosave on, and Start goes past Starting",
      async run(state) {
        const session = await sampleDocument(state);
        const empty = await modelPicture(session);
        await session.show("remodeling.run");
        await (await see(session.page.locator(START).first(), "Start")).click();
        const deadline = Date.now() + 900000;
        while ((await changedShare(session, empty, await modelPicture(session))) < 0.02) {
          must(Date.now() < deadline, "no preview shows within 900 s");
          await session.page.waitForTimeout(3000);
          await session.healthy();
        }
        await shot(session, "dismiss-aborted-preview");
        await session.page.locator(`${RUN}[id$=".toolRunAbort"]`).first().click({ timeout: 30000 });
        const times = await timedDismiss(session, "aborted");
        return { ...times, startAgainMs: await startsAgain(session, "aborted") };
      },
    },
    {
      id: "shell-empty-window",
      title: "the empty Model window's 3D view fills its window at three sizes, and with photos the Run panel offers Start",
      async run(state) {
        const sizes = [{ width: 1440, height: 900 }, { width: 1024, height: 768 }, { width: 390, height: 844, mobile: true }];
        const seen = [], wrong = [];
        for (const { mobile = false, ...viewport } of sizes) {
          const size = `${viewport.width}x${viewport.height}`;
          const session = await open(state, { viewport, mobile });
          await session.page.locator(`${OFFER} button`).filter({ hasText: session.words.close }).click({ timeout: 30000 });
          const share = await session.page.locator('[data-slot="window"]:has(canvas)').first().evaluate(window_ => {
            const canvas = [...window_.querySelectorAll("canvas")].sort((a, b) => b.clientHeight - a.clientHeight)[0];
            return { view: canvas.clientHeight, window: window_.clientHeight };
          });
          await shot(session, `empty-window-${size}`);
          if (share.view < 0.6 * share.window) wrong.push(`${size}: the 3D view is ${share.view} of ${share.window} px`);
          const drawer = async () => {
            if (mobile) await session.page.locator('[id$="ui.mobilePanel.toggle"]').first().click();
          };
          await drawer();
          await importPhotos(session, await smallPhotos(session, 0, 3), true);
          await holds(session, 3, 240, true);
          await session.show("remodeling.run");
          const start = await session.page.locator(START).first().waitFor({ timeout: 30000 }).then(() => true, () => false);
          await shot(session, `empty-window-start-${size}`);
          const tab = session.page.locator('[id="remodeling.run"]').first();
          const open_ = (await tab.getAttribute("aria-selected")) === "true" || (await tab.getAttribute("aria-pressed")) === "true";
          if (!start) wrong.push(`${size}: the Run panel (tab ${open_ ? "open" : "closed"}) offers no Start with 3 photos`);
          seen.push({ size, ...share, start });
          await session.healthy();
        }
        must(wrong.length === 0, wrong.join("; "));
        return { seen };
      },
    },
    {
      id: "shell-canonical-examples",
      title: "the standard navbar and mobile App tab offer and open the registered Remodel examples",
      async run(state) {
        const fixture = JSON.parse(readFileSync(new URL("../🧪️canonical-examples.json", import.meta.url), "utf8"));
        const results = [];
        for (const [locale, viewport, mobile] of [
          ["en-US", { width: 1440, height: 900 }, false],
          ["en-US", { width: 1280, height: 800 }, false],
          ["de-DE", { width: 390, height: 844 }, true],
        ]) {
          const session = await open(state, { locale, viewport, mobile });
          const selection = session.marks.exampleSelection = { locale, viewport, mobile };
          await session.healthy();
          const dismiss = session.page.locator(`${OFFER} button`).filter({ hasText: session.words.close });
          if (await dismiss.isVisible()) await dismiss.click();
          if (mobile) {
            await session.page.locator('[id$="ui.mobilePanel.toggle"]').first().click();
            const app = session.page.locator('[id="framework.mobile.app"]');
            await see(app, "mobile App tab");
            await app.click();
          }
          const picker = session.page.locator(`[id="${fixture.controlId}"]`);
          await see(picker, "canonical Examples dropdown", 10000);
          must(await picker.getAttribute("role") === "combobox", "the Examples control has no combobox role");
          const placement = await picker.evaluate(element => {
            const box = element.getBoundingClientRect();
            const top = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
            return { left: box.left, right: box.right, viewport: innerWidth, visible: top !== null && element.contains(top) };
          });
          must(placement.left >= 0 && placement.right <= placement.viewport && placement.visible,
            `the Examples dropdown needs horizontal scrolling or is covered: ${JSON.stringify(placement)}`);
          const waitForCommittedSelection = async (label, after) => {
            await session.page.waitForFunction(({ id, label, after }) => {
              const trigger = document.getElementById(id);
              return trigger?.textContent?.trim() === label && Number(trigger.dataset.commitSequence) > after;
            }, { id: fixture.controlId, label, after }, { timeout: 60000 });
            return Number(await picker.getAttribute("data-commit-sequence"));
          };
          const before = Number(await picker.getAttribute("data-commit-sequence"));
          await picker.focus();
          await picker.press("Enter");
          const language = session.words.language;
          const live = fixture.examples.map(row => session.page.getByRole("option", { name: row[language], exact: true }));
          for (const [i, option] of live.entries()) await see(option, fixture.examples[i][language], 10000);
          const chosen = fixture.examples[1][language];
          selection.requested = chosen;
          await live[1].click();
          selection.clicked = chosen;
          const selectedSequence = await waitForCommittedSelection(chosen, before);
          selection.committed = chosen;
          const opening = language === "de" ? /^Beispiel .+ wird geöffnet/ : /^Opening example /;
          await gone(session.page.getByText(opening).first(), "example opening notice after selection", 60000);
          const failure = language === "de" ? /^Beispiel .*konnte nicht geöffnet werden/ : /^Example .*could not be opened/;
          must(!(await session.page.getByText(failure).first().isVisible()), `${chosen} was refused`);
          await session.healthy();
          await shot(session, `canonical-examples-${language}-${viewport.width}`);
          const empty = fixture.empty[language];
          await picker.focus();
          await picker.press("Enter");
          const emptyOption = session.page.getByRole("option", { name: empty, exact: true });
          await see(emptyOption, empty);
          selection.requested = empty;
          await emptyOption.click();
          selection.clicked = empty;
          const emptySequence = await waitForCommittedSelection(empty, selectedSequence);
          selection.committed = empty;
          must(!(await session.page.getByText(failure).first().isVisible()), `${empty} was refused`);
          await session.healthy();
          results.push({ locale, viewport, mobile, selected: chosen, selectedSequence, empty, emptySequence });
        }
        return results;
      },
    },
    {
      id: "shell-examples-keyboard-only",
      title: "keyboard alone reaches and selects a registered example",
      optional: true,
      async run(state) {
        const fixture = JSON.parse(readFileSync(new URL("../🧪️canonical-examples.json", import.meta.url), "utf8"));
        const session = await open(state, { locale: "en-US" });
        const { page } = session;
        await session.healthy();
        const reach = async (target, name) => {
          for (let i = 0; i < 160; i++) {
            if (await target.evaluate(element => document.activeElement === element)) return;
            await page.keyboard.press("Tab");
          }
          must(false, "keyboard could not reach " + name);
        };
        const dismiss = page.locator(OFFER + " button").filter({ hasText: session.words.close }).first();
        if (await dismiss.isVisible()) {
          await reach(dismiss, "sample offer close");
          await page.keyboard.press("Enter");
          await gone(dismiss, "sample offer close");
        }
        const picker = await see(page.locator('[id="' + fixture.controlId + '"]'), "Examples picker");
        await reach(picker, "Examples picker");
        const before = Number(await picker.getAttribute("data-commit-sequence"));
        const chosen = fixture.examples[1].en;
        await page.keyboard.press("Enter");
        must(await picker.getAttribute("aria-expanded") === "true", "Examples did not expand");
        const list = await see(page.getByRole("listbox").last(), "Examples listbox");
        await see(list.getByRole("option", { name: chosen, exact: true }), chosen);
        await page.keyboard.press("Home");
        let active = "";
        for (let i = 0; i < fixture.examples.length + 2; i++) {
          active = await list.evaluate(element => document.getElementById(element.getAttribute("aria-activedescendant"))?.textContent?.trim() ?? "");
          if (active === chosen) break;
          await page.keyboard.press("ArrowDown");
        }
        must(active === chosen, "keyboard did not reach " + chosen + "; active " + active);
        await page.keyboard.press("Enter");
        await page.waitForFunction(({ id, chosen, before }) => {
          const element = document.getElementById(id);
          return element?.textContent?.trim() === chosen && Number(element.dataset.commitSequence) > before;
        }, { id: fixture.controlId, chosen, before }, { timeout: 60000 });
        await gone(page.getByText(/^Opening example /).first(), "example opening notice", 60000);
        must(!(await page.getByText(/^Example .*could not be opened/).first().isVisible()), chosen + " was refused");
        must(!(await picker.evaluate(element => document.activeElement === element)), "selection unexpectedly returned focus to Examples");
        await reach(picker, "Examples picker after selection");
        await page.keyboard.press("Enter");
        await see(page.getByRole("listbox").last(), "reopened Examples listbox");
        await page.keyboard.press("Escape");
        await page.waitForFunction(id => document.activeElement === document.getElementById(id), fixture.controlId);
        await session.healthy();
        return { chosen, before, committed: Number(await picker.getAttribute("data-commit-sequence")), escapeFocus: true };
      },
    },
    {
      id: "shell-examples-touch",
      title: "touch selects a registered example from the mobile App tab",
      optional: true,
      async run(state) {
        const fixture = JSON.parse(readFileSync(new URL("../🧪️canonical-examples.json", import.meta.url), "utf8"));
        const session = await open(state, { locale: "de-DE", viewport: { width: 390, height: 844 }, mobile: true });
        const { page } = session;
        await session.healthy();
        const dismiss = page.locator(OFFER + " button").filter({ hasText: session.words.close }).first();
        if (await dismiss.isVisible()) await dismiss.tap();
        await page.locator('[id$="ui.mobilePanel.toggle"]').first().tap();
        const app = await see(page.locator('[id="framework.mobile.app"]'), "mobile App tab");
        await app.tap();
        const picker = await see(page.locator('[id="' + fixture.controlId + '"]'), "mobile Examples picker");
        must(await picker.getAttribute("role") === "combobox", "Examples has no combobox role");
        const before = Number(await picker.getAttribute("data-commit-sequence"));
        const chosen = fixture.examples[1].de;
        await picker.tap();
        must(await picker.getAttribute("aria-expanded") === "true", "Examples did not expand from touch");
        const option = await see(page.getByRole("option", { name: chosen, exact: true }), chosen);
        await option.tap();
        await page.waitForFunction(({ id, chosen, before }) => {
          const element = document.getElementById(id);
          return element?.textContent?.trim() === chosen && Number(element.dataset.commitSequence) > before;
        }, { id: fixture.controlId, chosen, before }, { timeout: 60000 });
        await gone(page.getByText(/^Beispiel .+ wird geöffnet/).first(), "example opening notice", 60000);
        must(!(await page.getByText(/^Beispiel .*konnte nicht geöffnet werden/).first().isVisible()), chosen + " was refused");
        await session.healthy();
        return { chosen, before, committed: Number(await picker.getAttribute("data-commit-sequence")), touch: true };
      },
    },
    {
      id: "shell-canonical-examples-catalog",
      title: "the desktop Examples control commits all Remodel examples with their declared media",
      optional: true,
      async run(state) {
        const fixture = JSON.parse(readFileSync(new URL("../🧪️canonical-examples.json", import.meta.url), "utf8"));
        const session = await open(state, { locale: "en-US", viewport: { width: 1440, height: 900 } });
        const dismiss = session.page.locator(`${OFFER} button`).filter({ hasText: session.words.close });
        if (await dismiss.isVisible()) await dismiss.click();
        const picker = session.page.locator(`[id="${fixture.controlId}"]`);
        await see(picker, "canonical Examples dropdown");
        must(await picker.getAttribute("role") === "combobox", "Examples is not a combobox");
        const results = [];
        for (const id of ["demo-session", "synthetic-orbit", "demo"]) {
          const example = fixture.examples.find(row => row.id === id);
          must(example, `missing declared example ${id}`);
          const label = example.en;
          const sequence = await picker.getAttribute("data-commit-sequence");
          must(sequence !== null && Number.isFinite(Number(sequence)), "Examples has no commit sequence");
          const before = Number(sequence);
          await picker.focus();
          must(await picker.evaluate(element => document.activeElement === element), "Examples did not receive focus");
          await picker.press("Enter");
          const option = session.page.getByRole("option", { name: label, exact: true });
          await see(option, label);
          await option.click();
          await session.page.waitForFunction(({ controlId, label, before }) => {
            const trigger = document.getElementById(controlId);
            return trigger?.textContent?.trim() === label && Number(trigger.dataset.commitSequence) > before;
          }, { controlId: fixture.controlId, label, before }, { timeout: 180000 });
          await gone(session.page.getByText(/^Opening example /).first(), "example opening notice", 180000);
          must(!(await session.page.getByText(/^Example .*could not be opened/).first().isVisible()), `${label} was refused`);
          await holds(session, example.frames, 60);
          for (const streamId of example.streamIds) {
            await see(session.page.locator(`[id$="remodeling-media.stream.${streamId}"]`).first(), `${label}'s ${streamId} media stream`, 60000);
          }
          if (example.streamIds.length === 0) {
            await see(session.page.getByText("No photos or video imported yet", { exact: true }).first(), `${label}'s empty media status`, 60000);
          }
          await session.healthy();
          results.push({ id, label, before, committed: Number(await picker.getAttribute("data-commit-sequence")), frames: example.frames, streamIds: example.streamIds });
          await shot(session, `canonical-catalog-${id}`);
        }
        return results;
      },
    },
    {
      id: "shell-menu-keyboard-focus",
      title: "the standard menu returns focus to the category selected from the keyboard",
      async run(state) {
        const session = await open(state);
        const dismiss = session.page.locator(`${OFFER} button`).filter({ hasText: session.words.close });
        if (await dismiss.isVisible()) await dismiss.click();
        const menubar = session.page.getByRole("menubar");
        const file = menubar.getByRole("menuitem", { name: "File", exact: true });
        const edit = menubar.getByRole("menuitem", { name: "Edit", exact: true });
        await see(file, "File menu trigger");
        await file.focus();
        await session.page.keyboard.press("Enter");
        must(await file.getAttribute("aria-expanded") === "true", "File did not open from the keyboard");
        await session.page.keyboard.press("ArrowRight");
        must(await edit.getAttribute("aria-expanded") === "true", "right arrow did not open Edit");
        await session.page.keyboard.press("Escape");
        await session.page.waitForFunction(() => document.activeElement?.textContent?.trim() === "Edit", undefined, { timeout: 5000 });
        must(await edit.getAttribute("aria-expanded") === "false", "Escape did not close Edit");
        await session.page.keyboard.press("ArrowLeft");
        must(await file.evaluate(element => element === document.activeElement), "left arrow did not continue from Edit to File");
        await session.healthy();
        return { returnedTo: "Edit", continuedTo: "File" };
      },
    },
    {
      id: "shell-menu-tab-dismissal",
      title: "Tab dismisses the shared menu and allows focus to continue through the shell",
      async run(state) {
        const session = await open(state);
        const dismiss = session.page.locator(`${OFFER} button`).filter({ hasText: session.words.close });
        if (await dismiss.isVisible()) await dismiss.click();
        const file = session.page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
        await see(file, "File menu trigger");
        for (const key of ["Tab", "Shift+Tab"]) {
          await file.focus();
          await session.page.keyboard.press(key);
          const destination = await session.page.evaluateHandle(() => document.activeElement);
          try {
            must(await file.evaluate((element, expected) => element !== expected, destination), `regular ${key} stayed on the menu trigger`);
            await file.focus();
            await session.page.keyboard.press("ArrowDown");
            must(await file.getAttribute("aria-expanded") === "true", "File did not open with ArrowDown");
            await session.page.keyboard.press(key);
            must(await file.getAttribute("aria-expanded") === "false", `${key} left File open`);
            must(await session.page.evaluate((expected) => document.activeElement === expected, destination), `${key} skipped its ordinary tab stop`);
          } finally {
            await destination.dispose();
          }
        }
        await session.healthy();
        return {};
      },
    },
    { id: "shell-reopen-photos", title: "the 24 photos reopen within 60 s, after a reload and from the list", run: state => reopen(state, "photos") },
    { id: "shell-reopen-glb", title: "a document with an imported GLB reopens within 60 s, after a reload and from the list", run: state => reopen(state, "glb") },
    {
      id: "shell-reopen-hidden",
      title: "the finished model and the 24 photos reopen within 60 s while the tab is throttled as a hidden one",
      async run(state) {
        return { finished: await reopen(state, "finished", { hidden: true }), photos: await reopen(state, "photos", { hidden: true }) };
      },
    },
    {
      id: "shell-sample",
      title: "the sample choices are the first Tab stops in English and German, load 24 photos, and survive a reload",
      async run(state) {
        const sample = photoSample();
        const german = await open(state, { locale: "de-DE" });
        await sampleCard(german, sample);
        await shot(german, "sample-card-de");
        const session = await open(state, { setup: context => context.addInitScript(watchCover, { selector: COVER, band: BAND }) });
        await sampleCard(session, sample);
        await shot(session, "sample-card-en");
        await loadSample(session, sample);
        await shot(session, "sample-loaded-en");
        await band(session, "saved", session.words.saved, 300000);
        await forgetCover(session, false);
        const started = Date.now();
        await reload(session);
        await opened(session, started, "after-reload", "photo-sample", { photos: sample.files.length, results: null });
        await shot(session, "sample-reopened-en");
        return { photos: sample.files.length };
      },
    },
    {
      id: "shell-autosave",
      title: "three small photos are saved in the browser and are back after a reload",
      async run(state) {
        const session = await open(state);
        await threeSaved(session);
        must(!(await warnsOnLeave(session)), "a saved document asks before leaving");
        await shot(session, "autosave-saved-en");
        await reload(session);
        await holds(session, 3);
        await band(session, "saved", session.words.saved);
        await shot(session, "autosave-reloaded-en");
        return {};
      },
    },
    {
      id: "shell-library-duplicate",
      title: "the Documents list duplicates photos into an independent saved document",
      async run(state) {
        const { nativeArchiveIdentityV1, completeNativeCopyRootsV1, copiedDocumentIdsV1 } = await import("./📜️copy-witness.mjs");
        const session = await open(state, { setup: context => context.addInitScript(() => {
          Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: undefined });
        }) });
        const { page } = session;
        await importPhotos(session, await smallPhotos(session, 0, 3));
        await holds(session, 3);
        const saved = () => see(page.locator('[data-semio-save-state="saved"]').first(), "saved browser document", 120000);
        await saved();
        const showLibrary = async () => {
          await page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true }).click();
          await page.getByRole("menuitem", { name: "Documents in this browser…", exact: true }).click();
          return see(page.locator("[data-semio-document-library]"), "Documents in this browser");
        };
        const library = await showLibrary();
        const rows = library.locator("[data-semio-document-id]");
        const ids = () => rows.evaluateAll(items => items.map(item => item.getAttribute("data-semio-document-id")));
        await see(rows.first(), "saved source document", 120000);
        const originalIds = await ids();
        must(originalIds.length === 1 && originalIds[0], "the source library entry is ambiguous");
        const row = id => rows.filter({ has: page.locator(`[data-semio-focus="open:${id}"]`) });
        const fromRow = async (id, name) => {
          const pending = page.waitForEvent("download", { timeout: 120000 });
          await row(id).locator('[data-semio-action="save"]').click();
          const path = join(out, name);
          await (await pending).saveAs(path);
          await library.locator('[aria-busy="true"]').waitFor({ state: "hidden", timeout: 120000 });
          return nativeArchiveIdentityV1(readFileSync(path));
        };
        const original = await fromRow(originalIds[0], "library-duplicate-source.semio-document");
        await row(originalIds[0]).locator('[data-semio-action="duplicate"]').click();
        await page.waitForFunction(() => document.querySelectorAll("[data-semio-document-library] [data-semio-document-id]").length === 2);
        await library.locator('[aria-busy="true"]').waitFor({ state: "hidden", timeout: 120000 });
        const identities = copiedDocumentIdsV1(originalIds, await ids());
        const copy = await fromRow(identities.copy, "library-duplicate-copy.semio-document");
        const retained = await fromRow(identities.original, "library-duplicate-retained.semio-document");
        const nativeRoots = { original: original.id, copy: copy.id, retained: retained.id, schema: original.schema };
        must(completeNativeCopyRootsV1(nativeRoots), "Duplicate reused the source native root or changed the source");
        await row(identities.copy).locator('[data-semio-action="open"]').click();
        await library.waitFor({ state: "hidden" });
        await holds(session, 3);
        await saved();
        await reload(session);
        await holds(session, 3);
        await saved();
        const reopened = await showLibrary();
        const active = await reopened.locator('[aria-current="true"][data-semio-action="open"]').getAttribute("data-semio-focus");
        must(active === `open:${identities.copy}`, "the duplicate did not remain the opened document after reload");
        await session.healthy();
        return { identities, nativeRoots, reopenedPhotos: 3 };
      },
    },
    {
      id: "shell-documents",
      title: "Create, reopen and remove a saved browser document",
      async run(state) {
        const session = await open(state);
        await threeSaved(session);
        let library = await showDocumentLibraryV1(session);
        const original = currentBrowserDocumentRowV1(library);
        await original.waitFor({ state: "visible", timeout: 120000 });
        const id = await original.getAttribute("data-semio-document-id");
        must(id, "the current browser document has no catalogue identity");
        await library.getByRole("button", { name: session.words.create, exact: true }).click();
        await library.waitFor({ state: "hidden", timeout: 120000 });
        await showMedia(session);
        must((await photoCount(session)) === 0, "the new document still holds photos");
        await shot(session, "documents-new-en");
        library = await showDocumentLibraryV1(session);
        await browserDocumentRowV1(library, id).locator('[data-semio-action="open"]').click();
        await library.waitFor({ state: "hidden", timeout: 120000 });
        await holds(session, 3);
        await band(session, "saved", session.words.saved);
        await shot(session, "documents-reopened-en");
        library = await showDocumentLibraryV1(session);
        await library.getByRole("button", { name: session.words.create, exact: true }).click();
        await library.waitFor({ state: "hidden", timeout: 120000 });
        library = await showDocumentLibraryV1(session);
        const old = browserDocumentRowV1(library, id);
        await old.locator('[data-semio-action="delete"]').click();
        await old.waitFor({ state: "hidden", timeout: 120000 });
        await session.page.keyboard.press("Escape");
        await library.waitFor({ state: "hidden" });
        await showMedia(session);
        must((await photoCount(session)) === 0, "the removed document is still open");
        await shot(session, "documents-forgotten-en");
        return { removedDocumentId: id };
      },
    },
    {
      id: "shell-storage-full",
      title: "a full browser storage is named, keeps a backup on offer and warns before leaving",
      async run(state) {
        const { makeLargeArchiveBackupV1 } = await import("./📜️large-archive-fixture.mjs");
        const fixture = await makeLargeArchiveBackupV1();
        let patched = 0;
        const session = await open(state, {
          setup: async context => {
            await context.addInitScript(() => Object.defineProperty(window, "showOpenFilePicker", { configurable: true, value: undefined }));
            await context.route(url => /\.m?js$/.test(url.pathname), async route => {
              const response = await route.fetch();
              const body = await response.text();
              if (!body.includes(DATABASE)) return route.fulfill({ response, body });
              patched++;
              const headers = { ...response.headers() };
              delete headers["content-length"];
              delete headers["content-encoding"];
              return route.fulfill({ response, headers, body: FULL_STORAGE + body });
            });
          },
        });
        const { page, words } = session;
        await threeSaved(session);
        must(patched > 0, `no served script names ${DATABASE}: storage could not be overridden`);
        session.expectsFailure = true;
        await page.evaluate(name => new BroadcastChannel(name).postMessage("full"), SWITCH);
        await importPhotos(session, await smallPhotos(session, 3, 1));
        await holds(session, 4);
        await band(session, "full", words.full);
        await see(page.locator(BAND).getByRole("button", { name: "Save as file", exact: true }), "Save as file");
        must(await warnsOnLeave(session), "leaving with unsaved changes is not warned");
        const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
        await page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true }).click();
        await page.getByRole("menuitem", { name: "Import Document…", exact: true }).click();
        await (await chooser).setFiles({ name: fixture.name, mimeType: fixture.mimeType, buffer: fixture.buffer });
        const dialog = await see(page.getByRole("alertdialog", { name: "Save this document first?" }), "unsaved document question");
        await shot(session, "storage-full-en");
        await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
        await dialog.waitFor({ state: "hidden" });
        await holds(session, 4);
        must(await page.evaluate(() => document.activeElement !== null && document.activeElement !== document.body && document.activeElement.isConnected), "focus did not return after cancel");
        return { patched };
      },
    },
    {
      id: "shell-storage-refused",
      title: "a window that may not store anything says so in German and warns before leaving",
      async run(state) {
        const session = await open(state, { locale: "de-DE", setup: context => context.addInitScript(refuseStorage, DATABASE) });
        session.expectsFailure = true;
        await band(session, "unavailable", session.words.unavailable);
        await importPhotos(session, await smallPhotos(session, 0, 1));
        await holds(session, 1);
        await band(session, "unavailable", session.words.unavailable);
        await session.page.waitForTimeout(3000);
        must(await warnsOnLeave(session), "leaving without storage is not warned after an edit");
        await shot(session, "storage-refused-de");
        return {};
      },
    },
    {
      id: "shell-two-tabs",
      title: "a second tab follows, takes over, and saves its own edit",
      async run(state) {
        const first = await open(state);
        await threeSaved(first);
        await captureSavedArchive(first, "current-three-photos");
        const second = await open(state, { context: first.context });
        await holds(second, 3);
        await band(second, "follower", second.words.follower);
        await shot(second, "two-tabs-follower-en");
        await first.page.bringToFront();
        await importPhotos(first, await smallPhotos(first, 3, 1));
        await holds(first, 4);
        await band(first, "saved", first.words.saved);
        await shot(first, "two-tabs-writer-en");
        await second.page.bringToFront();
        await holds(second, 4);
        await second.page.locator(BAND).getByRole("button", { name: "Edit here (take over from the other tab)", exact: true }).click();
        await band(second, "saved", second.words.saved, 120000);
        await band(first, "follower", first.words.follower, 120000);
        await holds(second, 4);
        await importPhotos(second, await smallPhotos(second, 4, 1));
        await holds(second, 5);
        await band(second, "saved", second.words.saved);
        await reload(second);
        await holds(second, 5);
        await band(second, "saved", second.words.saved);
        await shot(second, "two-tabs-taken-over-en");
        return {};
      },
    },
    {
      id: "shell-two-tabs-pending-edit",
      title: "a writer retains an unsaved edit when a viewer requests takeover",
      async run(state) {
        let patched = 0;
        const writer = await open(state, { setup: context => context.route(url => /\.m?js$/.test(url.pathname), async route => {
          const response = await route.fetch();
          const body = await response.text();
          if (!body.includes(DATABASE)) return route.fulfill({ response, body });
          patched++;
          const headers = { ...response.headers() };
          delete headers["content-length"];
          delete headers["content-encoding"];
          return route.fulfill({ response, headers, body: FULL_STORAGE + body });
        }) });
        await threeSaved(writer);
        must(patched > 0, `no served script names ${DATABASE}: storage could not be overridden`);
        const follower = await open(state, { context: writer.context });
        await holds(follower, 3);
        await band(follower, "follower", follower.words.follower);
        writer.expectsFailure = true;
        await writer.page.evaluate(name => new BroadcastChannel(name).postMessage("full"), SWITCH);
        await importPhotos(writer, await smallPhotos(writer, 3, 1));
        await holds(writer, 4);
        await band(writer, "full", writer.words.full);
        await follower.page.locator(BAND).getByRole("button", { name: "Edit here (take over from the other tab)", exact: true }).click();
        await see(follower.page.locator('[data-semio-save-state="busy"]'), "busy handover", 30000);
        await holds(writer, 4);
        must(await warnsOnLeave(writer), "the writer no longer warns about its unsaved edit");
        await band(writer, "full", writer.words.full);
        await holds(follower, 3);
        await shot(writer, "two-tabs-pending-edit-retained-en");
        await shot(follower, "two-tabs-pending-edit-busy-en");
        await writer.page.evaluate(name => new BroadcastChannel(name).postMessage("available"), SWITCH);
        await importPhotos(writer, await smallPhotos(writer, 4, 1));
        await holds(writer, 5);
        await band(writer, "saved", writer.words.saved, 120000);
        await follower.page.locator(BAND).getByRole("button", { name: "Edit here (take over from the other tab)", exact: true }).click();
        await band(follower, "saved", follower.words.saved, 120000);
        await holds(follower, 5);
        await reload(follower);
        await holds(follower, 5);
        await band(follower, "saved", follower.words.saved);
        await shot(follower, "two-tabs-pending-edit-reloaded-en");
        return { patched };
      },
    },
    {
      id: "shell-download-500",
      title: "a component download answered with 500 shows a message, and Reload recovers",
      run: state => failedDownload(state, "en-US", "500"),
    },
    {
      id: "shell-download-manifest",
      title: "a temporary packed manifest failure names the problem and Retry restores the editor",
      run: state => failedDownload(state, "en-US", "manifest"),
    },
    {
      id: "shell-download-cut",
      title: "a component download cut off halfway shows a German message, and Reload recovers",
      run: state => failedDownload(state, "de-DE", "cut"),
    },
    {
      id: "shell-width-768",
      title: "at 768 px the window tabs Model and Frames are whole and nothing scrolls sideways",
      async run(state) {
        const session = await open(state, { viewport: { width: 768, height: 1024 } });
        const names = await session.page.locator('[data-slot="mode-dock-tab"] [data-slot="inline-label"]').evaluateAll(labels => labels.map(label => ({ text: label.textContent.trim(), cut: label.scrollWidth > label.clientWidth })));
        await shot(session, "width-768-en");
        for (const name of ["Model", "Frames"]) {
          const found = names.find(label => label.text === name);
          must(found, `no window tab "${name}": ${JSON.stringify(names)}`);
          must(!found.cut, `the window tab "${name}" is cut off`);
        }
        must(await session.page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), "the page scrolls sideways at 768 px");
        return { names };
      },
    },
    {
      id: "shell-width-375",
      title: "at 375 px the sample card fits uncovered and the panel drawer is not covered by it",
      async run(state) {
        const sample = photoSample();
        const session = await open(state, { viewport: { width: 375, height: 812 }, mobile: true });
        const { page } = session;
        const card = await see(page.locator(`${OFFER}[role="region"]`), "sample card");
        const box = await card.boundingBox();
        must(box.x >= 0 && box.y >= 0 && box.x + box.width <= 375 && box.y + box.height <= 812, `the card leaves the screen: ${JSON.stringify(box)}`);
        const uncovered = selector => page.locator(selector).first().evaluate(element => {
          const { x, y, width, height } = element.getBoundingClientRect();
          return element.contains(document.elementFromPoint(x + width / 2, y + height / 2));
        });
        must(await uncovered(`[data-semio-sample="${sample.id}"]`), "the sample button is covered");
        await shot(session, "width-375-card-en");
        const toggle = await see(page.locator('[id$="ui.mobilePanel.toggle"]').first(), "ui.mobilePanel.toggle");
        await toggle.click();
        await see(page.locator('[data-panel="mobilePanel"]'), "panel drawer");
        await gone(page.locator(OFFER), "sample card over the open drawer");
        must(await uncovered('[data-panel="mobilePanel"]'), "the panel drawer is covered");
        await shot(session, "width-375-drawer-en");
        await toggle.click();
        await see(page.locator(`${OFFER}[role="region"]`), "sample card after closing the drawer");
        return { box };
      },
    },
  ];
}

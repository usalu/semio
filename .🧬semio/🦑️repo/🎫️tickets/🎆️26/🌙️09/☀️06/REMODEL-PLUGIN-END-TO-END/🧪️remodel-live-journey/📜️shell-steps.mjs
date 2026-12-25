/** 🐚️ Journey steps for the shell of the static site: sample card, browser autosave, saved documents, refused storage, two tabs,
 * failed component download and narrow widths. Every step opens its own browser context as a visitor would (no query), takes
 * `shell-<name>.png` pictures into `--out`. The reopen, dismiss and empty-window steps are proofs of one build: reopen times a saved
 * document back to "saved" (red above 60 s), dismiss times a run's Dismiss (red above 5 s, `📓️dismiss-2026-12-25.md`), and the
 * hidden variant emulates a throttled tab in the page (timers clamped to 1 s, no animation frames; workers are untouched).
 * Registered by `📜️journey.mjs`, which hands in its helpers. */
import { readFileSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";

/** 🔠️ The words the steps expect, per browser locale, as the shell's own sources spell them. */
const WORDS = {
  "en-US": {
    language: "en",
    photos: "Import photos",
    heading: "No photos of your own yet? Try a sample.",
    own: "Your own photos and videos stay on this device.",
    close: "Close",
    minutes: count => `Reconstruction takes about ${count} min on a desktop computer.`,
    saved: "Saved in this browser.",
    follower: "Also open in another tab, which saves it. This tab follows.",
    full: "Browser storage is full. Your latest changes are not saved.",
    unavailable: "This browser window cannot save documents",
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
    saved: "In diesem Browser gespeichert.",
    follower: "Auch in einem anderen Tab geöffnet, der speichert. Dieser Tab folgt.",
    full: "Der Browserspeicher ist voll. Ihre letzten Änderungen sind nicht gespeichert.",
    unavailable: "Dieses Browserfenster kann keine Dokumente speichern",
    discard: "Nicht gespeicherte Änderungen gehen verloren.",
    create: "Neues Dokument",
    reopen: "Letztes Dokument wieder öffnen",
    forget: "Gespeicherte Kopie vergessen",
  },
};

const OFFER = "[data-semio-sample-offer]";
const BAND = "[data-semio-browser-documents]";
const DATABASE = "semio-browser-documents";
const SWITCH = "semio-journey-storage";

/** 🈵️ Runs before a script that names the document database: while switched to `full`, writing an archive exceeds the quota. */
const FULL_STORAGE = `;(()=>{let full=false;new BroadcastChannel("${SWITCH}").onmessage=event=>{full=event.data==="full"};const put=IDBObjectStore.prototype.put;IDBObjectStore.prototype.put=function(...args){if(full&&this.name==="archives")throw new DOMException("journey","QuotaExceededError");return put.apply(this,args)}})();\n`;

/** 🚫️ Refuses the document database to the page, as a window without storage does. */
function refuseStorage(name) {
  const open = IDBFactory.prototype.open;
  IDBFactory.prototype.open = function (database, ...rest) {
    if (database === name) throw new DOMException("journey", "SecurityError");
    return open.call(this, database, ...rest);
  };
}

const OPEN_LIMIT_MS = 60_000;
const DISMISS_LIMIT_MS = 5_000;
const COVER = "[data-semio-browser-document-opening]";

/** 👀️ Records, across reloads, whether the opening cover showed, its progress values and when it left. */
function watchCover(selector) {
  const key = "journey-cover";
  const note = () => {
    const cover = document.querySelector(selector), known = JSON.parse(sessionStorage.getItem(key) ?? "null");
    if (cover) {
      const bar = cover.querySelector("progress"), value = bar?.getAttribute("value") ?? null, row = known ?? { bar: false, values: [], gone: false };
      row.bar ||= !!bar;
      row.gone = false;
      if (value !== null && row.values.at(-1) !== value) row.values.push(value);
      sessionStorage.setItem(key, JSON.stringify(row));
    } else if (known && !known.gone) sessionStorage.setItem(key, JSON.stringify({ ...known, gone: true }));
  };
  new MutationObserver(note).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["value"] });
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

/** 🪜️ The shell steps, built on the helpers of the journey. */
export function shellSteps({ paint, orbitFrames, must, out, repo, base, reconstruct, modelPicture, changedShare }) {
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
    await session.page.locator("[data-semio-os-ready]").first().waitFor({ timeout: 180000 });
    await session.page.waitForTimeout(2000);
  };

  const open = async (state, { locale = "en-US", viewport = { width: 1440, height: 900 }, context, setup, wait = true, mobile = false } = {}) => {
    if (!context) {
      await state.session?.close();
      state.session = undefined;
      context = await state.browser.newContext({ viewport, locale, acceptDownloads: true, hasTouch: mobile, isMobile: mobile });
      await setup?.(context);
    }
    const page = await context.newPage();
    const console_ = [], started = Date.now();
    const record = (kind, value) => console_.push({ at: (Date.now() - started) / 1000, kind, text: String(value).slice(0, 1500) });
    page.on("console", message => message.type() === "error" && record("error", message.text()));
    page.on("pageerror", error => record("pageerror", error.stack ?? error));
    const session = {
      context,
      page,
      locale,
      words: WORDS[locale],
      console: console_,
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
      close: () => context.close(),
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
    await page.goto(base, { timeout: 120000 });
    if (wait) await ready(session);
    return session;
  };

  const reload = async session => {
    await session.page.reload({ timeout: 120000 });
    await ready(session);
  };
  const reloadBy = async (session, control) => {
    await Promise.all([session.page.waitForEvent("load", { timeout: 120000 }), control.click()]);
    await ready(session);
  };
  const showMedia = async session => {
    const tab = session.page.locator('[id="remodeling.media"]').first();
    await see(tab, "Media panel tab");
    if ((await tab.getAttribute("aria-selected")) !== "true" && (await tab.getAttribute("aria-pressed")) !== "true") await tab.click();
    await session.page.waitForTimeout(800);
  };
  const photoCount = async session => Number(/(\d+) (?:photos|Fotos)\b/.exec(await session.healthy())?.[1] ?? 0);
  const holds = async (session, count, timeout = 240) => {
    await showMedia(session);
    const deadline = Date.now() + timeout * 1000;
    while ((await photoCount(session)) !== count) {
      must(Date.now() < deadline, `the document holds ${await photoCount(session)} photos, not ${count}, after ${timeout} s`);
      await session.page.waitForTimeout(1000);
    }
  };
  const smallPhotos = (session, from, count) => paint(session, Array.from({ length: count }, (_, at) => ({ width: 320, height: 240, type: "image/jpeg", frame: from + at, name: `shell-photo-${from + at}.jpg` })));
  const importPhotos = async (session, files) => {
    await showMedia(session);
    const chooser = session.page.waitForEvent("filechooser", { timeout: 30000 });
    await session.page.getByText(session.words.photos, { exact: true }).first().click();
    await (await chooser).setFiles(files);
  };
  const band = async (session, state, words, timeout = 120000) => {
    const found = await see(session.page.locator(`[data-semio-browser-documents="${state}"]`), `saved state "${state}"`, timeout);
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
    await page.keyboard.press("Tab");
    const focused = await page.evaluate(() => document.activeElement?.closest("[data-semio-sample]")?.getAttribute("data-semio-sample") ?? document.activeElement?.outerHTML.slice(0, 200));
    must(focused === sample.id, `${session.locale}: the first Tab stop is ${focused}, not the sample button`);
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
    const bodies = new Map(), cut = await cutServer(bodies);
    let failing = true, hits = 0;
    try {
      const listed = await fetch(new URL("/%F0%9F%A7%BE%EF%B8%8Fpacked.json", base)).then(response => (response.ok && response.headers.get("content-type")?.includes("json") ? response.json() : null));
      const parts = new Set((listed?.files ?? []).filter(file => file.path.includes("plugin-modules/📸️remodel/")).flatMap(file => file.parts.map(part => `/${part.path}`)));
      const component = url => {
        const path = decodeURIComponent(url.pathname);
        return parts.has(path) || (path.includes("plugin-modules/📸️remodel/") && /\.wasm(\.gz\.bin)?$/.test(path));
      };
      const session = await open(state, {
        locale,
        wait: false,
        setup: context =>
          context.route(component, async route => {
            if (!failing) return route.continue();
            hits++;
            if (kind === "500") return route.fulfill({ status: 500, body: "journey" });
            const key = String(hits);
            const answer = await fetch(route.request().url());
            bodies.set(key, Buffer.from(await answer.arrayBuffer()));
            return route.continue({ url: `http://127.0.0.1:${cut.port}/${key}` });
          }),
      });
      session.expectsFailure = true;
      const { page } = session;
      const alert = page.locator('#semio-boot[role="alert"], [data-semio="packed-load"]:has([role="alert"])').first();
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
      return { said, hits };
    } finally {
      cut.close();
    }
  };


  /** 🧮️ What the document shows of itself right now: the photo count of the Media panel and the Results lines (cameras, vertices, triangles). */
  const glance = async session => {
    await showMedia(session);
    const photos = await photoCount(session);
    await session.show("remodeling.results");
    const text = await session.healthy();
    const at = text.search(/RESULTS|ERGEBNISSE/);
    const end = text.indexOf(" Projection", at);
    return { photos, results: at < 0 ? "" : text.slice(at, end > at ? end : at + 500) };
  };
  const summary = async session => {
    await session.show("remodeling.results");
    await session.idle({ quiet: 3, timeout: 120 });
    const shown = await glance(session);
    must(shown.results, "no Results section");
    return shown;
  };
  const figure = () => {
    const sample = manifest().samples.find(entry => entry.action === "importModel" && entry.enabled !== false);
    must(sample, "the sample manifest offers no finished model");
    return sample;
  };
  const kinds = {
    finished: async session => {
      await session.page.locator(`[data-semio-sample="${figure().id}"]`).click();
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
  const coverRow = session => session.page.evaluate(() => JSON.parse(sessionStorage.getItem("journey-cover") ?? "null"));
  /** ⏱️ Waits until the document that was saved is on screen again: "saved", no cover, and the same photos and results. The band alone is no proof, an empty editor may call itself saved. */
  const opened = async (session, start, label, name, before) => {
    let shown = null, ms = 0, unopenedSince = null, falseAlarmMs = 0;
    for (;;) {
      ms = Date.now() - start;
      const state = await session.page.locator(BAND).first().getAttribute("data-semio-browser-documents").catch(() => null);
      if (state === "saved" && (await session.page.locator(COVER).count()) === 0) {
        shown = await glance(session).catch(error => ({ photos: -1, results: String(error.message ?? error).slice(0, 200) }));
        if (shown.photos === before.photos && shown.results === before.results) break;
      }
      if (state === "unopened") unopenedSince ??= Date.now();
      else if (unopenedSince !== null) [falseAlarmMs, unopenedSince] = [falseAlarmMs + Date.now() - unopenedSince, null];
      const failed = (unopenedSince !== null && Date.now() - unopenedSince > 5000) || ms > OPEN_LIMIT_MS;
      if (failed) await shot(session, `reopen-${name}-${label}`);
      must(!failed, `${label}: not reopened after ${ms} ms: the band (${state}) reads "${await session.page.locator(BAND).first().innerText().catch(() => "nothing")}", the document shows ${JSON.stringify(shown)} instead of ${JSON.stringify(before)}`);
      await session.page.waitForTimeout(500);
    }
    await shot(session, `reopen-${name}-${label}`);
    const cover = await coverRow(session);
    await session.healthy();
    must(falseAlarmMs < 1000, `${label}: reopened in ${ms} ms, but it first said for ${falseAlarmMs} ms that the document could not be opened`);
    return { ms, cover: cover?.bar === true, progress: cover?.values.slice(-5) ?? [] };
  };
  const forgetCover = (session, hidden) => session.page.evaluate(flag => {
    sessionStorage.removeItem("journey-cover");
    sessionStorage.setItem("journey-hidden", flag ? "1" : "0");
  }, hidden);
  const reopen = async (state, kind, { hidden = false } = {}) => {
    const name = `${kind}${hidden ? "-hidden" : ""}`;
    const session = await open(state, { setup: async context => {
      await context.addInitScript(throttleAsHidden);
      await context.addInitScript(watchCover, COVER);
    } });
    await kinds[kind](session);
    await band(session, "saved", session.words.saved, 600000);
    await session.idle({ quiet: 5, timeout: 600 });
    const before = await summary(session);
    await shot(session, `reopen-${name}-before`);
    await forgetCover(session, hidden);
    let start = Date.now();
    await session.page.reload({ timeout: 120000 });
    const reloaded = await opened(session, start, "after-reload", name, before);
    await session.page.evaluate(() => sessionStorage.setItem("journey-hidden", "0"));
    await reloadBy(session, action(session, "new"));
    await action(session, "list").click();
    const row = await see(session.page.locator(`${BAND} [data-semio-browser-document-action="open"]:not([disabled])`).first(), "Open in the list of saved documents");
    await forgetCover(session, hidden);
    start = Date.now();
    await row.click();
    const listed = await opened(session, start, "from-list", name, before);
    must(reloaded.cover && listed.cover, `reopened after a reload in ${reloaded.ms} ms and from the list in ${listed.ms} ms, but no opening cover with progress was seen (${reloaded.cover}, ${listed.cover})`);
    return { before, reloaded, listed };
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
      id: "shell-reopen-finished",
      title: "the finished model is saved, reopens after a reload and from the list within 60 s under a cover with progress",
      run: state => reopen(state, "finished"),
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
          await importPhotos(session, await smallPhotos(session, 0, 3));
          await holds(session, 3);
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
      title: "the sample card is the first Tab stop in English and German, loads 24 photos, and they survive a reload",
      async run(state) {
        const sample = photoSample();
        const german = await open(state, { locale: "de-DE" });
        await sampleCard(german, sample);
        await shot(german, "sample-card-de");
        const session = await open(state);
        await sampleCard(session, sample);
        await shot(session, "sample-card-en");
        await loadSample(session, sample);
        await shot(session, "sample-loaded-en");
        await band(session, "saved", session.words.saved, 300000);
        await reload(session);
        await holds(session, sample.files.length, 600);
        await band(session, "saved", session.words.saved, 300000);
        await shot(session, "sample-reopened-en");
        return { photos: sample.files.length };
      },
    },
    {
      id: "shell-autosave",
      title: "three small photos are saved in the browser and are back after a reload",
      async run(state) {
        const session = await open(state);
        must((await session.page.locator(BAND).count()) === 0, "an untouched page already shows the saved documents band");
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
      id: "shell-documents",
      title: "New document, Reopen last document and Forget saved copy",
      async run(state) {
        const session = await open(state);
        const { page, words } = session;
        await threeSaved(session);
        must((await action(session, "new").innerText()) === words.create, "New document is not labelled");
        await reloadBy(session, action(session, "new"));
        await showMedia(session);
        must((await photoCount(session)) === 0, "the new document still holds photos");
        const reopen = await see(action(session, "reopen"), words.reopen);
        must((await reopen.innerText()) === words.reopen, `reopen reads "${await reopen.innerText()}"`);
        await shot(session, "documents-new-en");
        await reloadBy(session, reopen);
        await holds(session, 3);
        await band(session, "saved", words.saved);
        await shot(session, "documents-reopened-en");
        const forget = await see(action(session, "forget"), words.forget);
        must((await forget.innerText()) === words.forget, `forget reads "${await forget.innerText()}"`);
        await forget.click();
        const confirm = await see(action(session, "confirm-delete"), "delete confirmation");
        await shot(session, "documents-forget-confirm-en");
        await reloadBy(session, confirm);
        await page.waitForTimeout(5000);
        await showMedia(session);
        must((await photoCount(session)) === 0, "the forgotten document is still open");
        must((await action(session, "reopen").count()) === 0, "the forgotten document is still offered");
        must((await page.locator("[data-semio-browser-document]").count()) === 0, "the forgotten document is still listed");
        await shot(session, "documents-forgotten-en");
        return {};
      },
    },
    {
      id: "shell-storage-full",
      title: "a full browser storage is named, keeps a backup on offer and warns before leaving",
      async run(state) {
        let patched = 0;
        const session = await open(state, {
          setup: context =>
            context.route(url => /\.m?js$/.test(url.pathname), async route => {
              const response = await route.fetch();
              const body = await response.text();
              if (!body.includes(DATABASE)) return route.fulfill({ response, body });
              patched++;
              const headers = { ...response.headers() };
              delete headers["content-length"];
              delete headers["content-encoding"];
              return route.fulfill({ response, headers, body: FULL_STORAGE + body });
            }),
        });
        const { page, words } = session;
        await threeSaved(session);
        must(patched > 0, `no served script names ${DATABASE}: storage could not be overridden`);
        session.expectsFailure = true;
        await page.evaluate(name => new BroadcastChannel(name).postMessage("full"), SWITCH);
        await importPhotos(session, await smallPhotos(session, 3, 1));
        await holds(session, 4);
        await band(session, "full", words.full);
        await see(action(session, "backup"), "Download backup");
        must(await warnsOnLeave(session), "leaving with unsaved changes is not warned");
        await action(session, "new").click();
        const dialog = await see(page.locator(`${BAND} [role="alertdialog"]`), "discard question");
        must((await dialog.innerText()).includes(words.discard), `the question reads "${await dialog.innerText()}"`);
        await shot(session, "storage-full-en");
        await action(session, "cancel").click();
        await holds(session, 4);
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
      title: "a second tab follows the saving one and takes over when it closes",
      async run(state) {
        const first = await open(state);
        await threeSaved(first);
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
        await first.page.close();
        await band(second, "saved", second.words.saved);
        await shot(second, "two-tabs-taken-over-en");
        return {};
      },
    },
    {
      id: "shell-download-500",
      title: "a component download answered with 500 shows a message, and Reload recovers",
      run: state => failedDownload(state, "en-US", "500"),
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

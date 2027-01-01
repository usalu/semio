import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { createContext, Script } from "node:vm";
import { JSDOM } from "jsdom";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import { browserCanKeepV1, browserSupportV1, noticeObstaclesV1, programStartedV1 } from "../🩺️support/🟨️.js";
import observations from "./🔣️.json" with { type: "json" };
import obstacles from "./🔣️notice-obstacles.json" with { type: "json" };
import cacheCases from "./startup-cache.json" with { type: "json" };
import fallbackCases from "./startup-fallback.json" with { type: "json" };
import controlCases from "./startup-control.json" with { type: "json" };
import progressFocus from "./progress-focus.json" with { type: "json" };
import startupStorage from "./startup-storage.json" with { type: "json" };
import offlineReadiness from "./offline-readiness.json" with { type: "json" };
import offlineNotices from "./offline-notices.json" with { type: "json" };
import storageNotice from "../../📴️offline/🧪️tests/offline-storage-notice.json" with { type: "json" };
import retryTransport from "./offline-retry-transport.json" with { type: "json" };
import pauseTransport from "./offline-pause-transport.json" with { type: "json" };

test("background offline preparation waits for a stable mounted drawing", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM('<div id="root"></div>');
  const controller = {};
  const registrations: string[] = [];
  let tick = () => undefined;
  let offlineRequests = 0;
  try {
    await new Script(boot + "\nboot();").runInNewContext({
      document: window.document, programStartedV1, describe() {}, remember() {}, announce() {},
      browserSupportV1: () => "full", window, keeps: async () => true,
      release: async () => ({ entry: "drawing.js", files: [] }), importEntry: async () => undefined,
      navigator: { serviceWorker: {
        controller, addEventListener() {},
        register: async () => ({ active: controller }),
      } },
      BASE: "https://draw.example/", URL,
      show() {}, view: null,
      offer: () => registrations.push("updates"),
      keepTheRest: () => { offlineRequests++; },
      setInterval: (callback: () => undefined) => { tick = callback; },
      clearInterval: () => { tick = () => undefined; },
    });
    assert.deepEqual(registrations, ["updates"]);
    const root = window.document.querySelector("#root")!;
    for (const observation of observations) {
      root.innerHTML = observation.markup;
      for (let count = 0; count < observation.ticks; count++) tick();
      assert.equal(offlineRequests, observation.offlineRequests);
    }
  } finally {
    window.close();
  }
});


test("starts without an update offer when registration returns no worker", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<div id=\"root\"></div>");
  const events: string[] = [], errors: unknown[] = [];
  try {
    await new Script(boot + "\nboot();").runInNewContext({
      document: window.document, programStartedV1, describe() {}, remember() {}, announce() {},
      browserSupportV1: () => "full", window, keeps: async () => true,
      release: async () => ({ entry: "drawing.js", files: [] }), importEntry: async () => { events.push("start"); },
      navigator: { serviceWorker: { controller: null, addEventListener: (type: string) => events.push(type), register: async () => undefined } },
      BASE: "https://draw.example/", URL, AbortController, download: async () => { events.push("download"); return true; }, controlled: async () => events.push("controlled"),
      show() {}, view: null, offer: () => events.push("offer"), keepTheRest: () => events.push("background"),
      setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout, console: { error: (error: unknown) => errors.push(error) },
    });
    assert.deepEqual(errors, []);
    assert.deepEqual(events, ["download", "controllerchange", "start"]);
  } finally { window.close(); }
});

test("a floating notice keeps off controls, text windows, the view gizmo and the middle of the drawing", () => {
  const { page, taken } = obstacles;
  const { window } = new JSDOM(page);
  try {
    for (const node of window.document.querySelectorAll("[data-box]")) {
      const [left, top, right, bottom] = node.getAttribute("data-box")!.split(",").map(Number) as [number, number, number, number];
      node.getBoundingClientRect = () => ({ left, top, right, bottom, width: right - left, height: bottom - top }) as DOMRect;
    }
    assert.deepEqual(noticeObstaclesV1(window.document).map((box: DOMRect) => [box.left, box.top, box.right, box.bottom]), taken);
  } finally {
    window.close();
  }
});

for (const fixture of cacheCases) test(`boots with ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const startupCache ="), source.indexOf("const remember ="))
    + source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const bytes = "export {};";
  const manifest = { entry: "drawing.js", files: [{
    path: "drawing.js", start: true, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"),
  }] };
  const events: string[] = [];
  let attempts = 0;
  let watching = false;
  let decide!: (value: string) => void;
  const nextDecision = () => new Promise<string>(resolve => { decide = resolve; });
  const firstDecision = nextDecision();
  let cancel: (() => void) | undefined;
  let retry: (() => void) | undefined;
  const cache = {
    async match() { if (fixture.refused === "match") throw new DOMException("unavailable", "SecurityError"); },
    async put() {
      if (fixture.cancelAt === "put" && attempts === 1) {
        await Promise.resolve();
        assert.ok(cancel);
        cancel();
      }
      if (fixture.refused === "put") throw new DOMException("full", "QuotaExceededError");
    },
  };
  const starting = new Script(boot + "\nboot();").runInNewContext({
    AbortController, URL, setTimeout, clearTimeout, BASE: "https://draw.example/", window: {}, caches: { open: async () => {
      if (fixture.refused === "open") throw new DOMException("unavailable", "SecurityError");
      return cache;
    } },
    describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full",
    release: async () => manifest,
    fillReleaseV1: (input: typeof manifest, options: Parameters<typeof fillReleaseV1>[1]) => fillReleaseV1(input, {
      ...options,
      fetchFile: async (_url, init) => {
        attempts++;
        if (fixture.first === "cancelled" && fixture.cancelAt !== "put" && attempts === 1) {
          assert.ok(cancel);
          cancel();
          init?.signal?.throwIfAborted();
        }
        return new Response(fixture.first === "failed" && attempts === 1 ? bytes.toUpperCase() : bytes);
      },
    }),
    importEntry: async () => {
      events.push("start");
      decide("start");
      if (fixture.entryFailure) throw new Error("entry unavailable");
    },
    navigator: { serviceWorker: {
      controller: null, addEventListener() {},
      register: async () => { events.push("register"); return { active: {} }; },
    } },
    show: (state: { text: string; action?: { run: () => void } } | null) => {
      if (state?.text === "loading" || state?.text === "verifyingDownload") cancel = state.action?.run;
      if (state?.text === "failed" || state?.text === "cancelled") {
        retry = state.action?.run;
        events.push(state.text);
        decide(state.text);
      }
    },
    view: null, offer() {}, keepTheRest() {},
    requestAnimationFrame: setImmediate, cancelAnimationFrame: clearImmediate,
    setInterval: () => { watching = true; return 1; },
    clearInterval: () => { watching = false; },
    console: { warn() {}, error() {} },
  });
  assert.equal(await Promise.race([firstDecision, starting]), fixture.first ?? "start");
  if (fixture.first) {
    assert.ok(retry);
    const retried = nextDecision();
    retry();
    assert.equal(await Promise.race([retried, starting]), "start");
  }
  if (fixture.entryFailure) {
    await assert.rejects(starting, /entry unavailable/);
    assert.equal(watching, false);
  } else {
    await starting;
  }
  assert.deepEqual(events, fixture.events);
  assert.equal(attempts, fixture.attempts);
});

for (const fixture of progressFocus) test(`download updates retain focus on ${fixture.focused}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = source.slice(source.indexOf("const LOCALE_KEY"), source.indexOf("const release ="))
    .replace("import.meta.url", '"https://draw.example/semio-boot.js"');
  const { window } = new JSDOM('<html lang="en"><body></body></html>', { url: "https://draw.example/" });
  type View = { text: string; done?: number; total?: number; action: { label: string; run: () => void } };
  let abortCalls = 0, retries = 0;
  try {
    const show = new Script(controls + "\nshow;").runInNewContext({
      SITE: { text: {
        en: { title: "Draw", loading: "Downloading draw" },
        de: { title: "Draw", loading: "Draw wird heruntergeladen" },
      } },
      URL, document: window.document, navigator: { languages: ["en-US"] }, localStorage: window.localStorage,
      getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }), setInterval: () => 1,
    }) as (view: View) => void;

    const loading = { text: "loading", total: 8_000_000, action: { label: "cancel", run: () => { abortCalls++; } } };
    show({ ...loading, done: 0 });
    const target = Array.from(window.document.querySelectorAll("button")).find(button => button.textContent === fixture.focused);
    assert.ok(target);
    target.focus();
    for (const done of [262_144, 524_288, 786_432]) show({ ...loading, done });
    assert.equal(window.document.querySelector("progress")?.value, 786_432);
    assert.equal(window.document.activeElement, target);

    show({ text: "cancelled", action: { label: "retry", run: () => { retries++; } } });
    assert.equal(target.textContent, fixture.afterSettle);
    assert.equal(window.document.activeElement, target);
    target.click();
    assert.equal(abortCalls, 0);
    assert.equal(retries, fixture.retryCalls);
    assert.equal(window.document.documentElement.lang, fixture.locale);
    assert.equal(window.document.activeElement, target);

    show({ text: "refused", action: { label: "reload", run() {} } });
    assert.ok(window.document.body.textContent?.includes(fixture.saveNotice));
    assert.equal(window.document.activeElement, target);
  } finally { window.close(); }
});

for (const fixture of startupStorage) test(`startup and save status when ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const remember ="), source.indexOf("const controlled ="))
    + source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const browser = {
    Worker: class {
      constructor(_url: string, options: { type: string }) {
        void options.type;
        if (fixture.refusal === "worker") throw new DOMException("Worker disabled", "SecurityError");
      }
      terminate() {}
    },
    WebAssembly: { Suspending() {}, promising() {}, compileStreaming() {} },
    DecompressionStream: class extends globalThis.DecompressionStream {
      constructor(format: CompressionFormat) {
        if (fixture.refusal === "gzip") throw new TypeError("Unsupported compression format");
        super(format);
      }
    },
    indexedDB: fixture.indexedDB ? {} : undefined,
    navigator: { locks: {} },
    get localStorage(): Storage { throw new DOMException("Preferences blocked", "SecurityError"); },
    get sessionStorage(): Storage { throw new DOMException("Preferences blocked", "SecurityError"); },
  };
  const notices: { text: string; alert?: boolean }[] = [];
  let releases = 0, entries = 0;
  await new Script(boot + "\nboot();").runInNewContext({
    BASE: "https://draw.example/", URL, window: browser, navigator: browser.navigator, browserCanKeepV1, browserSupportV1,
    describe() {}, announce() {}, release: async () => { releases++; return { entry: "drawing.js" }; }, keeps: async () => false,
    importEntry: async () => { entries++; },
    show: (state: { text: string; alert?: boolean }) => notices.push(state), setInterval: () => 1,
  });
  if (fixture.refusal) {
    assert.deepEqual(notices.map(({ text, alert }) => [text, alert]), [["unsupported", true]]);
    assert.deepEqual([releases, entries], [0, 0]);
    return;
  }
  assert.deepEqual([releases, entries], [1, 1]);
  assert.equal(notices.some(notice => notice.text === "unsaved"), fixture.unsaved);
  browser.localStorage.setItem("locale", "de");
  assert.equal(browser.localStorage.getItem("locale"), "de");
});

for (const fixture of (await import("./update-reload.json", { with: { type: "json" } })).default) test(`reload waits for latest work: ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<div id=\"root\"></div>");
  const listeners: Record<string, () => void> = {};
  let reloads = 0, retry: (() => void) | undefined;
  let settle: (() => void) | undefined, fail: (() => void) | undefined;
  let pending: Promise<void> = Promise.resolve();
  const serviceWorker = { controller: fixture.first ? null as object | null : {}, addEventListener: (name: string, callback: () => void) => { listeners[name] = callback; }, register: async () => ({ active: {} }) };
  window.addEventListener("semio:before-update", (event) => {
    (event as CustomEvent<{ waitUntil: (promise: Promise<void>) => void }>).detail.waitUntil(pending);
  });
  try {
    await new Script(boot + "\nboot();").runInNewContext({
      document: window.document, window, CustomEvent: window.CustomEvent, programStartedV1, describe() {}, remember() {}, announce() {},
      browserSupportV1: () => "full", keeps: async () => true, release: async () => ({ entry: "drawing.js", files: [] }), importEntry: async () => undefined,
      navigator: { serviceWorker },
      BASE: "https://draw.example/", URL, AbortController, download: async () => true, location: { reload: () => { reloads++; } },
      show: (state: { action?: { run: () => void } } | null) => { retry = state?.action?.run; }, view: null, offer() {}, keepTheRest() {}, setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout,
    });
    if (fixture.first) { serviceWorker.controller = {}; listeners.controllerchange(); assert.equal(reloads, 0); }
    const acknowledgements: Promise<void>[] = [];
    window.dispatchEvent(new window.CustomEvent("semio:before-update", { detail: { waitUntil: (work: Promise<void>) => acknowledgements.push(work) } }));
    await Promise.all(acknowledgements);
    pending = new Promise<void>((resolve, reject) => { settle = resolve; fail = () => reject(new Error("save failed")); });
    serviceWorker.controller = {};
    listeners.controllerchange();
    await Promise.resolve();
    assert.equal(reloads, fixture.initialReloads);
    if (fixture.reject) {
      fail!();
      await new Promise(resolve => setTimeout(resolve, 0));
      assert.equal(reloads, 0);
      assert.ok(retry);
      pending = Promise.resolve();
      retry();
    } else settle!();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.equal(reloads, fixture.finalReloads);
  } finally { window.close(); }
});

for (const fixture of offlineReadiness) test(`offline readiness: ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  const events: Record<string, (event: { data?: { type: string }; source?: unknown }) => void> = {};
  const requests: string[] = [];
  const current = { postMessage: (message: { type: string }) => requests.push(message.type) }, other = {};
  const workers = { controller: fixture.controller ? current : null, ready: Promise.resolve({ active: current }), addEventListener: (name: string, handler: typeof events[string]) => { events[name] = handler; }, startMessages() {} };
  try {
    new Script(code + "\nkeepTheRest();").runInNewContext({ navigator: { serviceWorker: workers }, window, document: window.document, show() {}, view: null, reloadWhenSaved() {}, setTimeout });
    await Promise.resolve();
    if (fixture.previous) window.document.documentElement.dataset.semioOffline = "ready";
    const before = requests.length;
    if (fixture.message === "controllerchange") events.controllerchange({});
    else for (let occurrence = 0; occurrence < (fixture.repeats ?? 1); occurrence++) {
      events.message({ data: { type: fixture.message }, source: fixture.source === "current" ? current : fixture.source === "other" ? other : null });
    }
    assert.equal(window.document.documentElement.dataset.semioOffline === "ready", fixture.expected);
    if (fixture.repairs !== undefined) assert.deepEqual(requests.slice(before), Array(fixture.repairs).fill("semio.rest"));
  } finally { window.close(); }
});

test("offline confirmation resumes when the first controller arrives", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  const events: Record<string, (event: { data?: { type: string }; source?: unknown }) => void> = {};
  const requests: string[] = [];
  const worker = { postMessage: (message: { type: string }) => requests.push(message.type) };
  const workers = { controller: null as typeof worker | null, ready: Promise.resolve({ active: worker }), addEventListener: (name: string, handler: typeof events[string]) => { events[name] = handler; }, startMessages() {} };
  try {
    new Script(code + "\nkeepTheRest();").runInNewContext({ navigator: { serviceWorker: workers }, window, document: window.document, show() {}, view: null, reloadWhenSaved() {}, setTimeout });
    await Promise.resolve();
    assert.deepEqual(requests, []);
    workers.controller = worker;
    events.controllerchange({});
    await Promise.resolve();
    assert.deepEqual(requests, ["semio.rest"]);
    events.message({ data: { type: "semio.ready" }, source: worker });
    assert.equal(window.document.documentElement.dataset.semioOffline, "ready");
  } finally { window.close(); }
});

for (const fixture of offlineNotices) test(`offline notices: ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  const events: Record<string, (event: { data?: { type: string; fetched?: boolean }; source?: unknown }) => void> = {};
  const original = { postMessage() {} };
  const workers = { controller: original, addEventListener: (name: string, handler: typeof events[string]) => { events[name] = handler; }, startMessages() {} };
  try {
    const notices: (string | null)[] = [];
    const timers: (() => void)[] = [];
    const context: ReturnType<typeof createContext> = createContext({
      navigator: { serviceWorker: workers }, window, document: window.document,
      view: fixture.initial ? { text: fixture.initial } : null,
      reloadWhenSaved() {}, setTimeout: (callback: () => void) => timers.push(callback),
      show: (state: { text: string; quiet?: boolean } | null) => { context.view = state; notices.push(state?.text ?? null); },
    });
    new Script(code + "\nkeepTheRest();").runInContext(context);
    for (const event of fixture.events) {
      const { type, fetched } = event;
      if (type === "controllerchange") {
        workers.controller = { postMessage() {} };
        events.controllerchange({});
      } else if (type === "timeout") {
        timers.shift()?.();
      } else {
        events.message({ data: { type, fetched }, source: "otherWorker" in event && event.otherWorker ? original : workers.controller });
      }
    }
    assert.deepEqual(notices, fixture.notices);
    assert.equal(window.document.documentElement.dataset.semioOffline === "ready", fixture.ready);
  } finally { window.close(); }
});

for (const fixture of fallbackCases) test(`stops speculative downloads when ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const startupCache ="), source.indexOf("const remember ="))
    + source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const bodies = new Map(Array.from({ length: 8 }, (_, index) => [`file-${index}.js`, `export default ${index};`]));
  const files = [...bodies].map(([path, body]) => ({ path, start: true, bytes: body.length, sha256: createHash("sha256").update(body).digest("hex") }));
  const cacheNames: string[] = [];
  let prefetch = 0, imports = 0, registrations = 0;
  const cache = {
    async match() { if (fixture.refused === "match") throw new DOMException("blocked", "SecurityError"); },
    async put() { if (fixture.refused === "put") throw new DOMException("full", "QuotaExceededError"); },
  };
  await new Script(boot + "\nboot();").runInNewContext({
    AbortController, URL, setTimeout, clearTimeout, BASE: "https://draw.example/", window: {}, caches: { open: async (name: string) => { cacheNames.push(name); if (fixture.refused === "open") throw new DOMException("blocked", "SecurityError"); return cache; } },
    describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full", release: async () => ({ entry: files[0].path, files }),
    fillReleaseV1: (input: { files: typeof files }, options: Parameters<typeof fillReleaseV1>[1]) => fillReleaseV1(input, { ...options, fetchFile: async (url, init) => {
      prefetch++;
      if (fixture.refused === "put" && !String(url).endsWith("file-0.js")) await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(resolve, 30);
        init?.signal?.addEventListener("abort", () => { clearTimeout(timer); reject(init.signal!.reason); }, { once: true });
      });
      return new Response(bodies.get(new URL(url).pathname.slice(1)), { headers: { "cache-control": "no-store" } });
    } }),
    importEntry: async () => { imports++; }, navigator: { serviceWorker: { controller: null, addEventListener() {}, register: async () => { registrations++; return { active: {} }; } } },
    show() {}, view: null, offer() {}, keepTheRest() {}, setInterval: () => 1, clearInterval() {},
    requestAnimationFrame: setImmediate, cancelAnimationFrame: clearImmediate, console: { warn() {}, error() {} },
  });
  assert.deepEqual(cacheNames, ["semio-content-v2"]);
  assert.equal(prefetch, fixture.prefetch);
  assert.equal(imports, 1);
  assert.equal(registrations > 0, fixture.registration);
});

for (const fixture of controlCases) test(`first installation handles ${fixture.name}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const controlled ="), source.indexOf("const offer ="))
    + source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const listeners = new Set<() => void>(), stateListeners = new Set<() => void>();
  const timers = new Map<number, () => void>();
  let nextTimer = 0, imports = 0, reloads = 0;
  const notice: { shown: { text: string; action?: { run: () => void } } | null } = { shown: null };
  const worker = { state: "installing", addEventListener: (_: string, callback: () => void) => stateListeners.add(callback), removeEventListener: (_: string, callback: () => void) => stateListeners.delete(callback) };
  const serviceWorker = { controller: null as object | null, addEventListener: (_: string, callback: () => void) => listeners.add(callback), removeEventListener: (_: string, callback: () => void) => listeners.delete(callback), register: async () => ({ active: null, installing: worker }) };
  const show = (next: typeof notice.shown) => { notice.shown = next; };
  const running = new Script(boot + "\nboot();").runInNewContext({
    URL, BASE: "https://draw.example/", AbortController, window: {}, navigator: { serviceWorker },
    describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full", keeps: async () => true, release: async () => ({ entry: "drawing.js", files: [] }),
    download: async () => { show({ text: "loading", action: { run() {} } }); return true; },
    importEntry: async () => { imports++; }, location: { reload: () => { reloads++; } },
    show, view: null, offer() {}, keepTheRest() {}, setInterval: () => 1, clearInterval() {},
    setTimeout: (callback: () => void) => { const id = ++nextTimer; timers.set(id, callback); return id; }, clearTimeout: (id: number) => timers.delete(id),
  }) as Promise<void>;
  for (let i = 0; i < 100 && stateListeners.size === 0; i++) await Promise.resolve();
  assert.equal(stateListeners.size, 1);
  assert.equal(imports, 0);
  assert.equal(notice.shown?.text, "starting");
  assert.equal(notice.shown?.action, undefined);
  if (fixture.event === "redundant") { worker.state = "redundant"; for (const listener of [...stateListeners]) listener(); }
  if (fixture.event === "controller") { serviceWorker.controller = {}; for (const listener of [...listeners]) listener(); }
  if (fixture.event === "timeout") { assert.equal(timers.size, 1); const [id, callback] = [...timers.entries()][0]; timers.delete(id); callback(); }
  await running;
  assert.equal(imports, 1);
  assert.equal(timers.size, 0);
  assert.equal(stateListeners.size, 0);
  assert.equal(listeners.size, 1);
  assert.equal(!!serviceWorker.controller, fixture.hasController);
  if (!fixture.hasController) {
    for (const listener of [...listeners]) listener();
    serviceWorker.controller = {};
    for (const listener of [...listeners]) listener();
  }
  await Promise.resolve();
  assert.equal(reloads, 0);
});

for (const row of storageNotice.locales) test(`offline cache refusal gives a localized retry in ${row.locale}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const ui = source.slice(source.indexOf("const LOCALE_KEY ="), source.indexOf("const release ="))
    .replace('const BASE = new URL("./", import.meta.url);', 'const BASE = new URL("https://draw.example/");');
  const offline = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>", { url: "https://draw.example/" });
  const events: Record<string, (event: any) => void> = {}, requests: any[] = [];
  let refusing = false;
  const worker = { postMessage: (message: { resume?: boolean }) => { if (refusing && message.resume) throw new Error("message refused"); requests.push(message); } };
  const workers = { controller: worker as unknown, addEventListener: (name: string, handler: typeof events[string]) => { events[name] = handler; }, startMessages() {} };
  try {
    const context = createContext({ SITE: { text: { en: {}, de: {} } }, navigator: { languages: [row.locale], serviceWorker: workers }, window, document: window.document,
      localStorage: window.localStorage, URL, getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
      setTimeout, clearTimeout, setInterval: () => 1, clearInterval() {}, reloadWhenSaved() {}, console: { warn() {}, error() {} } });
    new Script(ui + offline + "\nkeepTheRest(); globalThis.showTest = show;").runInContext(context);
    events.message({ data: { type: "semio.ready", fetched: false }, source: worker });
    events.message({ data: { type: "semio.rest-stopped", storage: true }, source: {} });
    assert.equal(window.document.documentElement.dataset.semioOffline, "ready");
    events.message({ data: { type: "semio.rest-stopped", storage: true }, source: worker });
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.message);
    const button = [...window.document.querySelectorAll("button")].find(node => node.textContent === row.retry)!;
    assert.ok(button); assert.equal(button.style.pointerEvents, "auto");
    refusing = true; button.click();
    assert.equal(window.document.querySelector('[role="status"]')?.textContent === row.message, retryTransport.refusedRetainsNotice);
    assert.equal(button.textContent, row.retry);
    refusing = false; button.click();
    assert.equal(window.document.querySelector('[role="status"]')?.textContent !== row.message, retryTransport.acceptedShowsSaving);
    assert.equal(requests.at(-1)?.type, "semio.rest");
    assert.equal(requests.at(-1)?.resume, true);
    events.message({ data: { type: "semio.rest-stopped" }, source: worker });
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.message);
    button.click();
    events.message({ data: { type: "semio.ready", fetched: false }, source: worker });
    assert.equal(window.document.documentElement.dataset.semioOffline, "ready");
    assert.notEqual(window.document.querySelector('[role="status"]')?.textContent, row.message);
    (context as any).showTest({ text: "update" });
    events.message({ data: { type: "semio.rest-stopped", storage: true }, source: worker });
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.locale === "en" ? "A new version is ready." : "Eine neue Version ist bereit.");
    (context as any).showTest(null);
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.message);
    workers.controller = null;
    button.click();
    assert.notEqual(window.document.querySelector('[role="status"]')?.textContent, row.locale === "en" ? "Saving for offline use" : "Wird für die Nutzung ohne Netz gespeichert");
    workers.controller = { postMessage() {} };
    events.controllerchange({});
    assert.notEqual(window.document.querySelector('[role="status"]')?.textContent, row.message);
  } finally { window.close(); }
});

for (const row of pauseTransport) test(`offline pause transport failure remains retryable in ${row.locale}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const ui = source.slice(source.indexOf("const LOCALE_KEY ="), source.indexOf("const release ="))
    .replace('const BASE = new URL("./", import.meta.url);', 'const BASE = new URL("https://draw.example/");');
  const offline = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>", { url: "https://draw.example/" });
  const events: Record<string, (event: any) => void> = {}, requests: any[] = [];
  let refusing = true;
  const worker = { postMessage: (message: { type: string }) => { if (refusing && message.type === "semio.rest-cancel") throw new Error("message refused"); requests.push(message); } };
  const workers = { controller: worker, addEventListener: (name: string, handler: typeof events[string]) => { events[name] = handler; }, startMessages() {} };
  try {
    const context = createContext({ SITE: { text: { en: {}, de: {} } }, navigator: { languages: [row.locale], serviceWorker: workers }, window, document: window.document,
      localStorage: window.localStorage, URL, getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
      setTimeout, clearTimeout, setInterval: () => 1, clearInterval() {}, reloadWhenSaved() {}, console: { warn() {}, error() {} } });
    new Script(ui + offline + "\nkeepTheRest();").runInContext(context);
    events.message({ data: { type: "semio.rest-started" }, source: worker });
    const find = (label: string) => [...window.document.querySelectorAll("button")].find(button => !button.hidden && button.textContent === label);
    find(row.cancel)!.click();
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.failed);
    const retry = find(row.retry); assert.ok(retry); assert.equal(retry.style.pointerEvents, "auto");
    events.message({ data: { type: "semio.rest-progress", done: 5, total: 10 }, source: worker });
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.failed);
    refusing = false; retry.click();
    assert.equal(requests.at(-1)?.type, "semio.rest-cancel");
    events.message({ data: { type: "semio.rest-cancelled" }, source: worker });
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.paused);
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    refusing = true;
    events.message({ data: { type: "semio.rest-started" }, source: worker });
    find(row.cancel)!.click();
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, row.failed);
    events.message({ data: { type: "semio.ready", fetched: false }, source: worker });
    assert.notEqual(window.document.querySelector('[role="status"]')?.textContent, row.failed);
    assert.equal(window.document.documentElement.dataset.semioOffline, "ready");
    events.message({ data: { type: "semio.rest-started" }, source: worker });
    find(row.cancel)!.click();
    workers.controller = { postMessage: (message: { type: string }) => requests.push(message) };
    events.controllerchange({});
    assert.notEqual(window.document.querySelector('[role="status"]')?.textContent, row.failed);
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    events.message({ data: { type: "semio.rest-progress", done: 5, total: 10 }, source: worker });
    assert.notEqual(window.document.querySelector('[role="status"]')?.textContent, row.failed);
  } finally { window.close(); }
});

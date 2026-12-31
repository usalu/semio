import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { createContext, Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixtures from "./offline-controller-ownership.json" with { type: "json" };

for (const row of fixtures.staleUpdate) test(`a stale offline refill preserves a ${row.waiting ? "waiting update" : "reload notice"}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = script.slice(script.indexOf("const offer ="), script.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  let posts = 0, reloads = 0;
  const active = { postMessage() {} };
  const waiting = Object.assign(new window.EventTarget(), { state: "installed", postMessage() { posts++; } });
  const workers = Object.assign(new window.EventTarget(), { controller: active, startMessages() {} });
  const registration = Object.assign(new window.EventTarget(), { waiting: row.waiting ? waiting : null, installing: null });
  type Notice = { text: string; action?: { run(): void } } | null;
  let view: Notice = null;
  const show = Object.assign((next: Notice) => { view = next; }, { waitingUpdate: undefined as (() => Notice | undefined) | undefined });
  const sendStale = () => {
    const event = new window.MessageEvent("message", { data: { type: "semio.stale" } });
    Object.defineProperty(event, "source", { value: active });
    workers.dispatchEvent(event);
  };
  try {
    new Script(code + "\noffer(registration); keepTheRest();").runInNewContext({
      registration, navigator: { serviceWorker: workers }, window, document: window.document, show,
      get view() { return view; }, prepareUpdate: async () => {},
      reloadWhenSaved() { reloads++; }, setTimeout: () => 1, clearTimeout() {},
    });
    sendStale();
    assert.equal((view as Notice)?.text, row.expected);
    if (row.waiting) {
      (view as Notice)?.action?.run();
      assert.equal(posts, 1);
      sendStale();
      assert.equal((view as Notice)?.text, "preparingUpdate");
      assert.equal(reloads, 0);
    }
  } finally { window.close(); }
});

for (const row of fixtures.mounted) test(`an older mounted Draw tab rejects replacement offline status ${row.replacement}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = script.slice(script.indexOf("const keepTheRest ="), script.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  let originalRequests = 0, replacementRequests = 0;
  const original = { postMessage() { originalRequests++; } };
  const replacement = { postMessage() { replacementRequests++; } };
  const before = row.replacement === "before store hookup";
  const workers = Object.assign(new window.EventTarget(), { controller: before ? replacement : original, startMessages() {} });
  const notices: (string | null)[] = [];
  const context = {
    original, navigator: { serviceWorker: workers }, window, document: window.document,
    view: null as { text: string } | null,
    show(next: { text: string } | null) { context.view = next; notices.push(next?.text ?? null); },
    reloadWhenSaved() {}, setTimeout,
  };
  const send = (source: typeof original, type: string, fetched = false) => {
    const event = new window.MessageEvent("message", { data: { type, fetched } });
    Object.defineProperty(event, "source", { value: source });
    workers.dispatchEvent(event);
  };
  try {
    const realm = createContext(context);
    new Script(code + "\nkeepTheRest(original);").runInContext(realm);
    if (!before) {
      send(original, "semio.ready");
      assert.equal(window.document.documentElement.dataset.semioOffline, "ready");
      workers.controller = replacement;
      workers.dispatchEvent(new window.Event("controllerchange"));
    }
    context.view = { text: "refused" };
    send(replacement, "semio.ready", true);
    send(replacement, "semio.stale");
    window.dispatchEvent(new window.Event("online"));
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    assert.equal(replacementRequests, 0);
    assert.equal(originalRequests, row.expectedOriginalRequests);
    assert.ok(!notices.includes("stale"));
    assert.equal(context.view.text, "refused");
  } finally { window.close(); }
});

for (const row of fixtures.duringManifest) test(`Draw rechecks its controller when the manifest request ${row.event} occurs`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<main></main>");
  const original = {};
  const workers = { controller: original as object | null };
  let reloads = 0, imports = 0;
  try {
    await new Script(boot + "\nboot();").runInContext(createContext({
      navigator: { serviceWorker: workers }, document: window.document, window, CustomEvent: window.CustomEvent, URL,
      BASE: "https://draw.example/", browserSupportV1: () => "full",
      describe() {}, remember() {}, announce() {}, show() {}, view: null,
      async release() {
        workers.controller = row.event === "replace" ? {} : null;
        return { entry: "draw.js", files: [] };
      },
      keeps: async () => false, importEntry: async () => { imports++; },
      location: { reload() { reloads++; } },
      setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout,
    }));
    assert.equal(imports, 0);
    assert.equal(reloads, row.retries);
  } finally { window.close(); }
});

for (const row of fixtures.duringStartup) test(`Draw preserves save-required recovery when its controller changes during ${row.phase}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const styles = row.phase === "styles";
  const { window } = new JSDOM(styles ? '<link rel="stylesheet" data-semio-startup-style="draw.css">' : "");
  const registration = Promise.withResolvers<object>();
  const workers = Object.assign(new window.EventTarget(), { controller: {}, register: () => registration.promise });
  const entry = Promise.withResolvers<void>();
  const save = Promise.withResolvers<void>();
  let reloads = 0, imports = 0, saveRequests = 0, offers = 0;
  let lastNotice: { text: string; action?: { run: () => void } } | undefined;
  window.addEventListener("semio:before-update", event => {
    saveRequests++;
    (event as CustomEvent).detail.waitUntil(saveRequests === 1 ? save.promise : Promise.resolve());
  });
  const context = createContext({
    navigator: { serviceWorker: workers }, document: window.document, window, CustomEvent: window.CustomEvent, URL,
    BASE: "https://draw.example/", browserSupportV1: () => "full",
    describe() {}, remember() {}, announce() {}, show(notice: typeof lastNotice) { lastNotice = notice; }, view: null,
    offer() { offers++; },
    release: async () => ({ entry: "draw.js", files: [] }),
    importEntry() { imports++; return entry.promise; },
    location: { reload() { reloads++; } },
    setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout,
  });
  try {
    const running = new Script(boot + "\nboot();").runInContext(context) as Promise<void>;
    await new Promise(resolve => setImmediate(resolve));
    for (let i = 0; i < 2; i++) {
      workers.controller = {};
      workers.dispatchEvent(new window.Event("controllerchange"));
    }
    save.reject(new Error("unsaved drawing"));
    await new Promise(resolve => setImmediate(resolve));
    if (styles) {
      window.document.querySelector('link[rel="stylesheet"]')!.dispatchEvent(new window.Event("load"));
      entry.resolve();
    } else entry.reject(new Error("previous release entry unavailable"));
    await running;
    assert.equal(imports, row.imports);
    assert.equal(saveRequests, 1);
    assert.equal(reloads, 0);
    await new Promise<void>(resolve => { registration.resolve({}); setImmediate(resolve); });
    assert.equal(offers, 0);
    assert.equal(lastNotice?.text, "refused");
    assert.ok(lastNotice.action);
    lastNotice.action.run();
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(reloads, 1);
    assert.equal(saveRequests, 2);
  } finally { window.close(); }
});

for (const row of fixtures.firstClaim) test(`a first worker claim verifies the release after ${row.phase} (${row.change})`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const styles = row.phase === "style preload";
  const { window } = new JSDOM(styles ? '<link rel="stylesheet" data-semio-startup-style="draw.css">' : "");
  const worker = {};
  const workers = Object.assign(new window.EventTarget(), { controller: null as object | null, async register() {} });
  const heldImport = Promise.withResolvers<void>();
  let manifests = 0, imports = 0, reloads = 0;
  try {
    const context = createContext({
      navigator: { serviceWorker: workers }, document: window.document, window, CustomEvent: window.CustomEvent, URL, AbortController,
      BASE: "https://draw.example/", browserSupportV1: () => "full",
      describe() {}, remember() {}, announce() {}, show() {}, view: null,
      async release() {
        manifests++;
        if (manifests > 1 && row.change === "detach") workers.controller = null;
        return { version: manifests > 1 && row.change === "replace" ? "b" : "a", entry: manifests > 1 && row.change === "entry" ? "new-draw.js" : "draw.js", files: [] };
      },
      keeps: async () => {
        if (!styles) workers.controller = worker;
        return {};
      },
      download: async () => false,
      importEntry() { imports++; return heldImport.promise; },
      location: { reload() { reloads++; } },
      setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout,
    });
    const running = new Script(boot + "\nboot();").runInContext(context) as Promise<void>;
    await new Promise(resolve => setImmediate(resolve));
    if (styles) {
      workers.controller = worker;
      workers.dispatchEvent(new window.Event("controllerchange"));
      window.document.querySelector('link[rel="stylesheet"]')!.dispatchEvent(new window.Event("load"));
    }
    heldImport.resolve();
    await running;
    assert.equal(manifests, 2);
    assert.equal(imports, row.imports);
    assert.equal(reloads, row.reloads);
  } finally { heldImport.resolve(); window.close(); }
});

for (const row of fixtures.mountedFirstClaim) test(`a mounted cold tab verifies the worker's first claim (${row.change})`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = script.slice(script.indexOf("const keepTheRest ="), script.indexOf("/** 🚧️ A preview"))
    + script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch")).replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<main></main>");
  const messages: string[] = [];
  const worker = { postMessage(message: { type: string }) { messages.push(message.type); } };
  const workers = Object.assign(new window.EventTarget(), {
    controller: null as typeof worker | null, async register() { return { active: worker }; }, startMessages() {},
  });
  const result = Promise.withResolvers<{version:string;entry:string;files:object[]}>();
  let manifests = 0, imports = 0, reloads = 0, tick = () => {};
  const view = { text: "starting" };
  const sendReady = () => {
    const event = new window.MessageEvent("message", { data: { type: "semio.ready", fetched: false } });
    Object.defineProperty(event, "source", { value: worker });
    workers.dispatchEvent(event);
  };
  try {
    await new Script(boot + "\nboot();").runInNewContext({
      navigator: { serviceWorker: workers }, document: window.document, window, CustomEvent: window.CustomEvent, URL, AbortController,
      BASE: "https://draw.example/", browserSupportV1: () => "full",
      describe() {}, remember() {}, announce() {}, show() {}, view,
      release: () => ++manifests === 1 ? Promise.resolve({ version:"a", entry:"draw.js", files:[] }) : result.promise,
      keeps: async () => ({}), download: async () => true, offer() {},
      importEntry: async () => { imports++; }, programStartedV1: () => imports > 0,
      setInterval: (update: () => void) => { tick = update; return 1; }, clearInterval() {},
      setTimeout, clearTimeout, location: { reload() { reloads++; } },
    });
    tick();
    tick();
    workers.controller = worker;
    workers.dispatchEvent(new window.Event("controllerchange"));
    sendReady();
    assert.equal(imports, 1);
    assert.deepEqual(messages, []);
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    assert.equal(manifests, 2);
    result.resolve({ version:row.change ? "b" : "a", entry:"draw.js", files:[] });
    await new Promise(resolve => setImmediate(resolve));
    sendReady();
    assert.deepEqual(messages, row.messages);
    assert.equal(window.document.documentElement.dataset.semioOffline ?? null, row.offline);
    if (row.change) {
      workers.controller = { ...worker };
      workers.dispatchEvent(new window.Event("controllerchange"));
      await new Promise(resolve => setImmediate(resolve));
    }
    assert.equal(reloads, row.reloads);
  } finally {
    result.resolve({ version:"a", entry:"draw.js", files:[] });
    window.close();
  }
});

for (const row of fixtures.deliveryRefusal) test(`an offline message refused during ${row.phase} leaves recovery available`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = script.slice(script.indexOf("const keepTheRest ="), script.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<main></main>");
  const sent: { type: string; reconnected?: boolean }[] = [];
  let refuse = true;
  const controller = {
    postMessage(message: typeof sent[number]) {
      if (refuse && message.type === row.type) {
        refuse = false;
        throw new window.DOMException("Worker message unavailable", "InvalidStateError");
      }
      sent.push(message);
    },
  };
  const workers = Object.assign(new window.EventTarget(), { controller, startMessages() {} });
  const context = {
    navigator: { serviceWorker: workers }, window, document: window.document, view: null as { action?: { run: () => void } } | null,
    show(next: typeof context.view) { context.view = next; },
    reloadWhenSaved() {}, setTimeout, console: { warn() {} },
  };
  const notify = (type: string) => {
    const event = new window.MessageEvent("message", { data: { type } });
    Object.defineProperty(event, "source", { value: controller });
    workers.dispatchEvent(event);
  };
  try {
    assert.doesNotThrow(() => new Script(code + "\nkeepTheRest();").runInNewContext(context));
    if (row.phase === "startup") window.dispatchEvent(new window.Event("online"));
    else {
      notify("semio.rest-started");
      assert.ok(context.view?.action);
      assert.doesNotThrow(() => context.view?.action?.run());
      context.view.action.run();
    }
    const last = sent.at(-1);
    assert.equal(last?.type, row.recovery);
    assert.equal(Boolean(last?.reconnected), row.reconnected);
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    notify("semio.ready");
    assert.equal(window.document.documentElement.dataset.semioOffline, "ready");
  } finally { window.close(); }
});

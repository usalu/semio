import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixtures from "./cache-startup-deadline.json" with { type: "json" };

for (const row of fixtures) test(`cold Draw startup recovers from ${row.phase}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const storageStart = script.indexOf("const startupCache =");
  const storage = script.slice(storageStart < 0 ? script.indexOf("const download =") : storageStart, script.indexOf("const remember ="));
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch")).replace("import(entry.href)", "importEntry()");
  const held = Promise.withResolvers<void>(), entered = Promise.withResolvers<void>();
  const timers = new Map<number, { fire: () => void; delay: number }>();
  let next = 0, imports = 0, opens = 0, registrations = 0;
  const show = Object.assign(() => {}, { offline: undefined as { text: string } | undefined });
  let transfer: AbortSignal | undefined;
  const wait = () => { entered.resolve(); return held.promise; };
  const manifest = { entry: "draw.js", files: [{ path: "draw.js", bytes: 42, start: true }] };
  const started = new Script(storage + boot + "\nboot();").runInNewContext({
    AbortController, URL, Response, window: {},
    navigator: { serviceWorker: {
      controller: null, addEventListener() {},
      register: async () => { registrations++; return { active: {} }; },
    } },
    BASE: "https://draw.example/", browserSupportV1: () => "full",
    describe() {}, remember() {}, announce() {}, show, view: null,
    offer() {}, keepTheRest() {}, setInterval: () => 1, clearInterval() {},
    release: async () => manifest,
    caches: { open: async () => {
      opens++;
      if (row.phase === "cache probe") await wait();
      return {
        match: async () => { if (row.phase === "cache match") await wait(); },
        put: async () => {
          if (row.phase === "cache write") await wait();
          if (row.phase === "cache quota") throw new DOMException("full", "QuotaExceededError");
        },
      };
    } },
    fillReleaseV1: async (release: unknown, options: { signal: AbortSignal; store: { match(key: string): Promise<unknown>; put(key: string, value: Response): Promise<void> } }) => {
      assert.equal(JSON.stringify(release), JSON.stringify(manifest));
      transfer = options.signal;
      await options.store.match("draw.js");
      await options.store.put("draw.js", new Response("verified fixture"));
    },
    setTimeout: (fire: () => void, delay: number) => { timers.set(++next, { fire, delay }); return next; },
    clearTimeout: (id: number) => { timers.delete(id); },
    console: { warn() {}, error() {} },
    importEntry: async () => { imports++; },
  }) as Promise<void>;
  try {
    if (row.deadline !== null) {
      await entered.promise;
      assert.equal(imports, 0);
      const deadline = [...timers.values()].find(timer => timer.delay === row.deadline);
      assert.ok(deadline, "the native cache operation must have a deadline");
      deadline.fire();
    }
    await started;
    assert.equal(imports, 1);
    assert.equal(opens, 1, "the cache probe's handle is reused");
    assert.equal(registrations, row.registrations);
    assert.equal(timers.size, 0);
    assert.equal(transfer?.aborted ?? false, row.transferCancelled);
    assert.equal(show.offline?.text, row.phase === "available storage" ? undefined : "offlineFailed");
  } finally { held.resolve(); await started; }
});

test("the mounted editor displays the offline storage failure", async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = script.slice(script.indexOf("const LOCALE_KEY"), script.indexOf("const release ="))
    .replace("import.meta.url", '"https://draw.example/semio-boot.js"');
  const storage = script.slice(script.indexOf("const startupCache ="), script.indexOf("const remember ="));
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<main></main>", { url: "https://draw.example/" });
  let tick = () => {}, imports = 0;
  try {
    await new Script(controls + storage + boot + "\nboot();").runInNewContext({
      AbortController, URL, document: window.document, window, localStorage: window.localStorage,
      SITE: { text: { en: { title: "Draw", starting: "Starting" }, de: { title: "Draw", starting: "Starten" } } },
      navigator: { languages: ["en"], serviceWorker: { controller: null, addEventListener() {} } },
      caches: { open: async () => { throw new DOMException("full", "QuotaExceededError"); } },
      release: async () => ({ entry: "draw.js", files: [] }), announce() {}, remember() {},
      browserSupportV1: () => "full", programStartedV1: () => imports > 0,
      getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
      setInterval: (update: () => void) => { tick = update; return 1; }, clearInterval() {},
      setTimeout, clearTimeout, console: { warn() {}, error() {} },
      importEntry: async () => { imports++; },
    });
    tick();
    tick();
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, "Could not save for offline use.");
    assert.ok([...window.document.querySelectorAll("button")].some(button => !button.hidden && button.textContent === "Try again"));
  } finally { window.close(); }
});

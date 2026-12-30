import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "./open-online.json" with { type: "json" };

for (const scenario of fixture) test(`can open online while bootstrap is ${scenario.mode}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = source.slice(source.indexOf("const LOCALE_KEY"), source.indexOf("const release ="))
    .replace("import.meta.url", '"https://draw.example/semio-boot.js"');
  const download = source.slice(source.indexOf("const startupCache ="), source.indexOf("/** 🗄️ Whether this browser"));
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<main></main>", { url: "https://draw.example/" });
  const { document } = window;
  let entered = 0, registrations = 0, signal!: AbortSignal, progress!: (stats: { done: number; total: number }) => void;
  let begin!: () => void, settle!: () => void, fail!: (error: Error) => void;
  const reachedDownload = new Promise<void>(resolve => { begin = resolve; });
  const blocked = new Promise<void>((resolve, reject) => { settle = resolve; fail = reject; });
  const findButton = (label: string) => [...document.querySelectorAll("button")].find(button => !button.hidden && button.textContent === label);
  const started = new Script(controls + download + boot + "\nboot();").runInNewContext({
    AbortController, URL, document, window, localStorage: window.localStorage,
    SITE: { text: {
      en: { title: "Draw", starting: "Starting the editor", loading: "Downloading" },
      de: { title: "Draw", starting: "Editor wird gestartet", loading: "Wird heruntergeladen" },
    } },
    navigator: { languages: [scenario.locale], serviceWorker: {
      controller: null, register: () => { registrations++; }, addEventListener() {}, removeEventListener() {},
    } },
    caches: { open: async () => ({}) }, release: async () => ({ entry: "draw.js", files: [{ path: "draw.js", bytes: 42, start: true }] }),
    keeps: async () => ({}), announce() {}, remember() {}, browserSupportV1: () => "full",
    getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
    setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout,
    fillReleaseV1: (_: unknown, options: { signal: AbortSignal; progress: typeof progress; largestFirst: boolean }) => {
      assert.equal(options.largestFirst, true);
      ({ signal, progress } = options);
      begin();
      return blocked;
    },
    importEntry: async () => { entered++; },
    console: { warn() {}, error() {} },
  }) as Promise<void>;
  try {
    await reachedDownload;
    if (scenario.mode === "cancelled") {
      const cancel = findButton(scenario.cancel!);
      assert.ok(cancel);
      cancel.click();
      assert.equal(signal.aborted, true);
      fail(signal.reason);
      await setImmediate();
    } else if (scenario.mode === "failed") {
      fail(new Error("download failed"));
      await setImmediate();
    }
    const online = findButton(scenario.button);
    assert.ok(online, "the current startup notice must offer online opening");
    online.click();
    assert.equal(await Promise.race([started.then(() => "editor"), setImmediate("still waiting")]), "editor");
    assert.equal(signal.aborted, true);
    assert.equal(registrations, 0);
    assert.equal(entered, 1);
    progress({ done: 42, total: 42 });
    settle();
    await setImmediate();
    assert.equal(entered, 1);
    assert.equal(findButton(scenario.button), undefined);
    assert.equal(document.querySelector('[role="status"]')?.textContent, scenario.starting);
  } finally { settle(); window.close(); }
});

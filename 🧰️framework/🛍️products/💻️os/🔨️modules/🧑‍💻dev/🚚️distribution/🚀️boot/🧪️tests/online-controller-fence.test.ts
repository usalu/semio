import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./online-controller-fence.json" with { type: "json" };

for (const row of fixture) test(`an online startup after leaving ${row.exit} still verifies its controller`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const source = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const listeners = new Set<() => void>();
  const workers = {
    controller: null as object | null,
    register: async () => { throw new Error("Browsing profile has disabled registration"); },
    addEventListener: (_: string, callback: () => void) => listeners.add(callback),
    removeEventListener: (_: string, callback: () => void) => listeners.delete(callback),
  };
  const page = new EventTarget(), saved = Promise.withResolvers<void>();
  let preparations = 0, reloads = 0, manifests = 0, imports = 0, refills = 0;
  let frame = () => {};
  page.addEventListener("semio:before-update", raw => {
    preparations++;
    const event = raw as CustomEvent<{ waitUntil: (work: Promise<void>) => void }>;
    event.detail.waitUntil(saved.promise);
  });
  const result = new Script(source + "\nboot();").runInNewContext({
    BASE: new URL("https://draw.example/"), window: page, document: {}, navigator: { serviceWorker: workers },
    URL, AbortController, CustomEvent, setTimeout, clearTimeout,
    setInterval: (update: () => void) => { frame = update; return 1; }, clearInterval() {},
    programStartedV1: () => imports > 0, importEntry: async () => { imports++; },
    location: { reload() { reloads++; } },
    show() {}, view: null, describe() {}, remember() {}, announce() {}, offlineUnavailable() {}, browserSupportV1: () => "full",
    release: async () => ({
      entry: "draw.js", files: [], version: ++manifests > 1 && row.first === "different" ? "b" : "a",
    }),
    keeps: async () => row.exit !== "cache", download: async () => row.exit !== "download",
    keepTheRest() { refills++; }, console: { warn() {}, error() {} },
  }) as Promise<void>;
  try {
    await result;
    assert.equal(imports, 1);
    frame();
    frame();
    const claim = () => {
      workers.controller = {};
      for (const listener of [...listeners]) listener();
    };
    claim();
    await setImmediate();
    assert.equal(manifests, 2);
    assert.equal(refills, 0);
    if (row.first === "same") {
      assert.equal(preparations, 0);
      claim();
      await setImmediate();
    }
    assert.equal(preparations, row.saveBeforeReload);
    assert.equal(reloads, 0);
    saved.resolve();
    await setImmediate();
    assert.equal(reloads, 1);
  } finally { saved.resolve(); }
});

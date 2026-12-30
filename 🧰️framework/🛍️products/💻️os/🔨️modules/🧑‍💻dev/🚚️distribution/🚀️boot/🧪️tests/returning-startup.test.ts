import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import scenarios from "./returning-startup.json" with { type: "json" };

for (const scenario of scenarios) test(`returning Draw starts independently of ${scenario.operation}`, async () => {
  const page = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = page.slice(page.indexOf("const watchStart ="), page.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const { window } = new JSDOM("<main></main>", { url: "https://draw.example/" });
  const listeners = new Set<string>();
  let importCount = 0, refill = 0, offers = 0, probes = 0, manifests = 0;
  let cacheReady!: (allowed: boolean) => void, registerReady!: (registration: { active: object }) => void, tick = () => {};
  const cache = new Promise<boolean>(resolve => { cacheReady = resolve; });
  const registration = new Promise<{ active: object }>(resolve => { registerReady = resolve; });
  const worker = { active: {} };
  const globals = {
    URL, window, AbortController, BASE: "https://draw.example/",
    navigator: { serviceWorker: {
      controller: {},
      addEventListener(name: string) { listeners.add(name); },
      async register() {
        if (scenario.operation === "worker registration") return registration;
        if (scenario.operation === "registration rejects") throw new Error("Cannot check for an update");
        return worker;
      },
    } },
    describe() {}, remember() {}, announce() {}, show() {}, view: null,
    browserSupportV1: () => "full", release: async () => { manifests++; return { entry: "draw.js", files: [] }; },
    keeps: async () => { probes++; return scenario.operation === "cache probe" ? cache : true; },
    download: () => assert.fail("A controlled page does not run first-install downloads"),
    importEntry: async () => { importCount++; },
    offer: (received: typeof worker) => { assert.equal(received, worker); offers++; },
    keepTheRest: () => { refill++; },
    programStartedV1: () => importCount > 0,
    document: window.document,
    setInterval(callback: () => void) { tick = callback; return 1; },
    clearInterval() {},
    console: { error() {} },
  };
  const running = new Script(boot + "\nboot();").runInNewContext(globals) as Promise<void>;
  try {
    assert.equal(await Promise.race([running.then(() => "editor"), setImmediate("waiting")]), "editor");
    assert.ok(listeners.has("controllerchange"));
    assert.equal(importCount, 1);
    assert.equal(manifests, 1, "an unchanged controller needs one manifest request");
    assert.equal(probes, 0);
    assert.equal(refill, 0);
    tick();
    assert.equal(refill, 0);
    tick();
    assert.equal(refill, 1);
    if (scenario.operation === "worker registration") {
      assert.equal(offers, 0);
      registerReady(worker);
    }
    await setImmediate();
    assert.equal(offers, scenario.offers);
  } finally { cacheReady(false); registerReady(worker); await running; window.close(); }
});

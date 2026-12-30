import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./cache-opt-out.json" with { type: "json" };

for (const scenario of fixture) test(`can open online before cache access is ${scenario.lateStorage}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const keeps = script.slice(script.indexOf("const startupCache ="), script.indexOf("const download ="))
    + script.slice(script.indexOf("const keeps ="), script.indexOf("const remember ="));
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  type Action = { label: string; run: () => void };
  const notices: { alternate?: Action }[] = [];
  const probe = Promise.withResolvers<unknown>(), access = Promise.withResolvers<void>();
  let entries = 0, registrations = 0, downloads = 0;
  const started = new Script(keeps + boot + "\nboot();").runInNewContext({
    AbortController, URL, setTimeout, clearTimeout, BASE: new URL("https://draw.example/"), window: {},
    navigator: { serviceWorker: {
      controller: null, register() { registrations++; }, addEventListener() {}, removeEventListener() {},
    } },
    caches: { open() { access.resolve(); return probe.promise; } },
    release: async () => ({ entry: "draw.js", files: [] }),
    describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full",
    download: async () => { downloads++; return false; }, view: null,
    show: (notice: { alternate?: Action } | null) => { if (notice) notices.push(notice); },
    setInterval: () => 1, clearInterval() {},
    importEntry: async () => { entries++; }, console: { warn() {}, error() {} },
  }) as Promise<void>;
  try {
    await access.promise;
    assert.equal(entries, 0);
    const online = notices.at(-1)?.alternate;
    assert.equal(online?.label, "online");
    online!.run();
    assert.equal(await Promise.race([started.then(() => "editor"), setImmediate("still waiting")]), "editor");
    assert.equal(entries, scenario.editorStarts);
    if (scenario.lateStorage === "available") probe.resolve({});
    else probe.reject(new Error("storage denied"));
    await setImmediate();
    assert.equal(entries, scenario.editorStarts);
    assert.equal(registrations, scenario.registerCalls);
    assert.equal(downloads, 0);
  } finally { probe.resolve({}); await started; }
});

test("opening online does not probe CacheStorage when there is no service worker API", async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = script.slice(script.indexOf("const startupCache ="), script.indexOf("const download ="))
    + script.slice(script.indexOf("const keeps ="), script.indexOf("const remember ="))
    + script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  let storage = 0, entries = 0;
  const started = new Script(code + "\nboot();").runInNewContext({
    URL, BASE: new URL("https://draw.example/"), window: {}, navigator: {},
    caches: { open: async () => { storage++; } }, release: async () => ({ entry: "draw.js", files: [] }),
    describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full",
    show() {}, view: null, setInterval: () => 1,
    importEntry: async () => { entries++; }, console: { warn() {}, error() {} },
  });
  await started;
  assert.equal(entries, 1);
  assert.equal(storage, 0);
});

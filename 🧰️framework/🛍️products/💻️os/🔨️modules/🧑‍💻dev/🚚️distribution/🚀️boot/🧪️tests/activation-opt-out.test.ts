import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./activation-opt-out.json" with { type: "json" };

for (const scenario of fixture) test(`can open online during service worker ${scenario.phase} via ${scenario.leave ?? "button"}`, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const controlled ="), source.indexOf("const offer ="))
    + source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  type Action = { label: string; run: () => void };
  const notices: { alternate?: Action }[] = [];
  const timers = new Map<number, () => void>();
  const controllerListeners = new Set<() => void>(), stateListeners = new Set<() => void>();
  const installing = {
    state: "installing",
    addEventListener: (_: string, callback: () => void) => stateListeners.add(callback),
    removeEventListener: (_: string, callback: () => void) => stateListeners.delete(callback),
  };
  const registration = { active: null, installing };
  let releaseRegistration!: () => void;
  const lateRegistration = new Promise<typeof registration>(resolve => { releaseRegistration = () => resolve(registration); });
  let entered = 0, offers = 0, nextTimer = 0, reloads = 0, preparations = 0;
  const refills: object[] = [];
  let tick = () => {};
  let saved!: () => void;
  const saving = new Promise<void>(resolve => { saved = resolve; });
  const workers = {
    controller: null as object | null,
    register: () => scenario.startsWaiting ? Promise.resolve(registration) : lateRegistration,
    addEventListener: (_: string, callback: () => void) => controllerListeners.add(callback),
    removeEventListener: (_: string, callback: () => void) => controllerListeners.delete(callback),
  };
  const started = new Script(boot + "\nboot();").runInNewContext({
    AbortController, CustomEvent, URL, document: {}, BASE: new URL("https://draw.example/"),
    location: { reload() { reloads++; } },
    window: { dispatchEvent(event: CustomEvent<{ waitUntil(pending: Promise<void>): void }>) {
      assert.equal(event.type, "semio:before-update");
      preparations++;
      event.detail.waitUntil(saving);
    } },
    navigator: { serviceWorker: workers },
    describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full",
    keeps: async () => true, release: async () => ({ entry: "draw.js", files: [] }), download: async () => true,
    show: (notice: { alternate?: Action } | null) => { if (notice) notices.push(notice); },
    view: null, offer() { offers++; }, keepTheRest(controller: object) { refills.push(controller); },
    programStartedV1: () => entered > 0,
    setTimeout: (callback: () => void) => { timers.set(++nextTimer, callback); return nextTimer; },
    clearTimeout: (id: number) => timers.delete(id),
    setInterval: (update: () => void) => { tick = update; return 1; }, clearInterval() {},
    importEntry: async () => { entered++; },
  }) as Promise<void>;
  try {
    await setImmediate();
    assert.equal(timers.size, 1, "registering and waiting for first control share a startup deadline");
    assert.equal(entered, 0);
    const online = notices.at(-1)?.alternate;
    assert.equal(online?.label, "online");
    if (scenario.leave === "deadline") {
      const deadline = [...timers.values()][0];
      assert.ok(deadline);
      deadline();
    } else online!.run();
    assert.equal(await Promise.race([started.then(() => "editor"), setImmediate("still waiting")]), "editor");
    assert.equal(entered, 1);
    assert.equal(timers.size, 0);
    assert.equal(stateListeners.size, 0);
    tick();
    tick();
    assert.deepEqual(refills, []);
    if (scenario.replaceBeforeRegistration) {
      workers.controller = {};
      for (const listener of controllerListeners) listener();
      assert.equal(preparations, 0, "the first claim does not reload a cold page");
      workers.controller = {};
      for (const listener of controllerListeners) listener();
      for (const listener of controllerListeners) listener();
      assert.equal(preparations, 1, "a replacement is save-gated even before registration resolves");
      assert.equal(reloads, 0);
      releaseRegistration();
      await setImmediate();
      assert.equal(offers, 0, "late registration cannot advertise over recovery");
      assert.deepEqual(refills, []);
      saved();
      await setImmediate();
      assert.equal(reloads, 1);
      return;
    }
    releaseRegistration();
    await setImmediate();
    assert.equal(entered, 1);
    assert.equal(offers, scenario.lateOffers);
    assert.equal(timers.size, 0);
    assert.equal(controllerListeners.size, 2);
    const first = workers.controller = {};
    for (const listener of controllerListeners) listener();
    await setImmediate();
    assert.equal(preparations, 0);
    assert.equal(reloads, scenario.firstReloads);
    assert.deepEqual(refills, scenario.refillsAfterFirst ? [first] : []);
    assert.equal(controllerListeners.size, 1);
    workers.controller = {};
    for (const listener of controllerListeners) listener();
    await setImmediate();
    assert.equal(preparations, scenario.replacementPreparations);
    assert.equal(reloads, scenario.firstReloads);
    saved();
    await setImmediate();
    assert.equal(reloads, scenario.replacementReloads);
  } finally {
    releaseRegistration();
    saved();
    for (const complete of timers.values()) complete();
  }
});

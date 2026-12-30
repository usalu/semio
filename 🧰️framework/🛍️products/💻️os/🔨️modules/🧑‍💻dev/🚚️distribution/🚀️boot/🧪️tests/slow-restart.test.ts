import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import { programStartedV1 } from "../🩺️support/🟨️.js";

test("slow-start reload waits for pending work and honours refusal", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("const boot ="));
  const { window } = new JSDOM('<div id="root"><div aria-busy="true"></div></div>');
  let tick = () => {}, now = 0, reloads = 0;
  let view: { text: string; action?: { run: () => void } } | null = null;
  let settle!: () => void, reject!: () => void;
  let pending = new Promise<void>((resolve, fail) => { settle = resolve; reject = () => fail(Error("save refused")); });
  window.addEventListener("semio:before-update", event => {
    (event as CustomEvent<{ waitUntil: (promise: Promise<void>) => void }>).detail.waitUntil(pending);
  });
  try {
    new Script(boot + "\nwatchStart();").runInNewContext({
      document: window.document, window, CustomEvent: window.CustomEvent, programStartedV1, setTimeout, clearTimeout,
      Date: { now: () => now }, setInterval: (callback: () => void) => { tick = callback; return 1; }, clearInterval() {},
      location: { reload: () => { reloads++; } },
      show: (next: typeof view) => { view = next; }, get view() { return view; },
    });
    now = 30001;
    tick();
    assert.equal(view?.text, "slow");
    view!.action!.run();
    assert.equal(reloads, 0);
    reject();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.equal(reloads, 0);
    assert.equal(view?.text, "refused");
    pending = new Promise<void>(resolve => { settle = resolve; });
    view!.action!.run();
    assert.equal(reloads, 0);
    settle();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.equal(reloads, 1);
  } finally { window.close(); }
});

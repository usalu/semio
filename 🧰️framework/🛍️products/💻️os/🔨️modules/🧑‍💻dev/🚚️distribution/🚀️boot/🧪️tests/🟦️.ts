import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import { programStartedV1 } from "../🩺️support/🟨️.js";
import observations from "./🔣️.json" with { type: "json" };

test("background offline preparation waits for a stable mounted drawing", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace(/import\(new URL\(manifest\.entry.*?\.href\)/, "importEntry()");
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


test("starts without update hooks when registration returns no worker", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const watchStart ="), source.indexOf("boot().catch"))
    .replace(/import\(new URL\(manifest\.entry.*?\.href\)/, "importEntry()");
  const { window } = new JSDOM("<div id=\"root\"></div>");
  const events: string[] = [], errors: unknown[] = [];
  try {
    await new Script(boot + "\nboot();").runInNewContext({
      document: window.document, programStartedV1, describe() {}, remember() {}, announce() {},
      browserSupportV1: () => "full", window, keeps: async () => true,
      release: async () => ({ entry: "drawing.js", files: [] }), importEntry: async () => { events.push("start"); },
      navigator: { serviceWorker: { controller: null, addEventListener: () => events.push("listener"), register: async () => undefined } },
      BASE: "https://draw.example/", URL, download: async () => events.push("download"), controlled: async () => events.push("controlled"),
      show() {}, view: null, offer: () => events.push("offer"), keepTheRest: () => events.push("background"),
      setInterval: () => 1, clearInterval() {}, console: { error: (error: unknown) => errors.push(error) },
    });
    assert.deepEqual(errors, []);
    assert.deepEqual(events, ["download", "start"]);
  } finally { window.close(); }
});

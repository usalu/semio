import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "./startup-style.json" with { type: "json" };

for (const condition of fixture.done) test(`activates startup styles before opening Draw after ${condition}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = script.slice(script.indexOf("const watchStart ="), script.indexOf("boot().catch"))
    .replace("import(entry.href)", "importEntry()");
  const markup = fixture.styles.map(href => `<link rel="stylesheet" data-semio-startup-style="${href}">`).join("");
  const { window } = new JSDOM("<head>" + markup + "</head><body></body>", { url: "https://draw.example/" });
  const { document } = window;
  let entered = 0, deadline = 0, expire: (() => void) | undefined;
  const started = new Script(boot + "\nboot();").runInNewContext({
    URL, BASE: new URL(window.location.href), window,
    navigator: {}, describe() {}, remember() {}, announce() {}, browserSupportV1: () => "full",
    keeps: async () => false, release: async () => ({ entry: "assets/drawing.js", files: [] }),
    show() {}, view: null, importEntry: async () => { entered++; },
    setInterval: () => 1, clearInterval() {},
    setTimeout: (callback: () => void, ms: number) => { expire = callback; deadline = ms; return 1; },
    clearTimeout: () => { expire = undefined; },
  }) as Promise<void>;
  try {
    assert.equal(document.querySelector("link[rel=stylesheet]")?.getAttribute("href"), null);
    await setImmediate();
    const links = [...document.querySelectorAll('link[rel="stylesheet"]')];
    assert.deepEqual(links.map(link => link.getAttribute("href")), fixture.styles);
    assert.equal(document.querySelector('link[rel="modulepreload"]')?.getAttribute("href"), fixture.entry);
    assert.equal(deadline, fixture.deadline);
    assert.equal(entered, 0);
    links[0]!.dispatchEvent(new window.Event("load"));
    await setImmediate();
    assert.equal(entered, 0);
    if (condition === "timeout") expire!();
    else links[1]!.dispatchEvent(new window.Event(condition));
    await started;
    assert.equal(entered, 1);
    assert.equal(expire, undefined);
  } finally { expire?.(); window.close(); }
});

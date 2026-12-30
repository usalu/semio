import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import scenarios from "./cancel-cache-startup.json" with { type: "json" };

for (const scenario of scenarios) test(`Cancel immediately releases startup controls while CacheStorage ${scenario.operation} stalls`, async () => {
  const page = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = page.slice(page.indexOf("const LOCALE_KEY"), page.indexOf("const release ="))
    .replace("import.meta.url", '"https://draw.example/semio-boot.js"');
  const download = page.slice(page.indexOf("const startupCache ="), page.indexOf("/** 🗄️ Whether this browser"));
  const { window } = new JSDOM("<main></main>", { url: "https://draw.example/" });
  const { document } = window;
  let entered!: () => void, rejectCache!: (error: Error) => void, releaseRetry!: () => void;
  const waiting = new Promise<void>(resolve => { entered = resolve; });
  const blocked = new Promise<void>((_, reject) => { rejectCache = reject; });
  const retryWait = new Promise<void>(resolve => { releaseRetry = resolve; });
  const pending = async () => { entered(); await blocked; };
  const button = (label: string) => {
    const found = [...document.querySelectorAll("button")].find(node => !node.hidden && node.textContent === label);
    assert.ok(found, `Visible ${label} button`);
    return found;
  };
  let opens = 0;
  const complete = new Script(controls + download + "\ndownload({files:[{bytes:42}]});").runInNewContext({
    AbortController, URL, document, window, localStorage: window.localStorage,
    SITE: { text: { en: { loading: "Downloading" }, de: { loading: "Wird heruntergeladen" } } },
    navigator: { languages: [scenario.locale] },
    caches: { open: async () => {
      if (++opens > 1) await retryWait;
      else if (scenario.operation === "open") await pending();
      const first = opens === 1;
      return {
        match: async () => { if (first && scenario.operation === "match") await pending(); },
        put: async () => { if (first && scenario.operation === "put") await pending(); },
      };
    } },
    fillReleaseV1: async (_manifest: unknown, { store }: { store: { match: (key: string) => Promise<void>; put: (key: string, value: Response) => Promise<void> } }) => {
      await store.match("example");
      await store.put("example", new Response("verified"));
    },
    getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
    setInterval: () => 1, clearInterval() {}, setTimeout, clearTimeout,
    console: { warn() {}, error() {} },
  }) as Promise<boolean>;
  try {
    await waiting;
    button(scenario.cancel).click();
    assert.equal(document.querySelector('[role="status"]')?.textContent, scenario.cancelled);
    button(scenario.retry).click();
    assert.equal(opens, 2);
    rejectCache(new Error("Late browser refusal"));
    await setImmediate();
    assert.equal(document.querySelector('[role="status"]')?.textContent, scenario.loading);
    button(scenario.online).click();
    assert.equal(await complete, false);
  } finally { rejectCache(new Error("Finished fixture")); releaseRetry(); window.close(); }
});

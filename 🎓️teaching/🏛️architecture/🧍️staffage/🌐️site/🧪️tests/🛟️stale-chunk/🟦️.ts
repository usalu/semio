/** 🛟️ Runs the production bootstrap with the DOM event and URL implementations provided by jsdom.
 * @see ./🥒️.feature — the scenarios
 * @see ../../🛟️recovery/🟦️.ts — the bootstrap
 * @see https://vite.dev/guide/build#load-error-handling — `vite:preloadError`, as Vite's build helper dispatches it in Chromium */
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { createServer, type Server } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { JSDOM } from "jsdom";
import type { Browser, Page } from "playwright";
import { loadPlaywrightV1 } from "../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { build } from "vite";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { RECOVERY_REVISION_ATTRIBUTE } from "../../../🎯️targets/⚛️react/🔨️modules/⚡️intent-preload/🟦️.ts";
import { STALE_CHUNK_BOOT_SCRIPT, STALE_CHUNK_ENTRY_ID, STALE_CHUNK_MOUNTED_EVENT, STALE_CHUNK_RECOVERY_PATH_PREFIX, STALE_CHUNK_RELOAD_KEY } from "../../🛟️recovery/🟦️.ts";

const original = "https://staffage.example/gall%65ry?letter=%7e&label=a%20b&flag&query=one&query=two#p%20n";
const nonce = "28a19556-407a-4ca2-9b37-09d45839ad0b";
const firstPath = "/__staffage_recovery-1000000-" + nonce;

function remember(window: Pick<Window, "sessionStorage">, returnPath = "/gall%65ry") {
  window.sessionStorage.setItem(STALE_CHUNK_RELOAD_KEY, JSON.stringify({ started: 1_000_000, recoveryPath: firstPath, returnPath }));
}

function page(url = original, now = 1_000_000) {
  const dom = new JSDOM(`<script id="${STALE_CHUNK_ENTRY_ID}" type="module" src="/assets/old.js"></script><img id="image" src="/old.webp">`, { url, runScripts: "outside-only" });
  const { window } = dom;
  const replaced: string[] = [];
  const replace = (target: string): void => void replaced.push(target);
  const host = {
    addEventListener: window.addEventListener.bind(window),
    document: window.document,
    get sessionStorage() { return window.sessionStorage; },
    crypto: { randomUUID: () => nonce },
    location: { get href() { return window.location.href; }, replace },
    history: window.history,
  };
  new Function("window", "Date", "URL", STALE_CHUNK_BOOT_SCRIPT)(host, { now: () => now }, window.URL);
  return {
    window,
    replaced,
    fail(target: "lazy" | "entry" | "image") {
      const event = new window.Event(target === "lazy" ? "vite:preloadError" : "error", { cancelable: true });
      const element = target === "lazy" ? window : window.document.getElementById(target === "entry" ? STALE_CHUNK_ENTRY_ID : "image")!;
      element.dispatchEvent(event);
      return event.defaultPrevented;
    },
    mount: () => window.dispatchEvent(new window.Event(STALE_CHUNK_MOUNTED_EVENT)),
  };
}

const tail = (url: string): string => { const parsed = new URL(url); return parsed.pathname + parsed.search + parsed.hash; };

const stored = (tab: ReturnType<typeof page>) => JSON.parse(tab.window.sessionStorage.getItem(STALE_CHUNK_RELOAD_KEY)!);

function replacesAfterMissing(target: "lazy" | "entry") {
  const tab = page();
  expect(tab.fail(target)).toBe(true);
  const expected = original.replace("/gall%65ry", firstPath);
  expect(tab.replaced).toEqual([expected]);
  const parsed = new tab.window.URL(expected);
  expect(parsed.pathname).toMatch(new RegExp("^" + STALE_CHUNK_RECOVERY_PATH_PREFIX));
  expect(parsed.searchParams.getAll("query")).toEqual(["one", "two"]);
  expect(parsed.hash).toBe("#p%20n");
  expect(stored(tab)).toEqual({ started: 1_000_000, recoveryPath: firstPath, returnPath: "/gall%65ry" });
  return { projection: { target, replacedWith: tail(expected), query: parsed.searchParams.getAll("query"), hash: parsed.hash, stored: stored(tab) } };
}


const BASE_TAIL = original.slice("https://staffage.example".length);
const FIRST_TAIL = BASE_TAIL.replace("/gall%65ry", firstPath);
const UNRELATED_TAIL = "/missing?__staffage_reload=123#detail";

type Missing = "entry" | "lazy" | "image" | "none";

type Harness = { readonly browser: Browser; readonly origin: string; readonly documents: string[]; missing: Missing; close(): Promise<void> };

let assets: Promise<{ readonly directory: string; readonly lazy: string }> | undefined;

/** 🏗️ Builds a tiny application with Vite: an entry that imports two lazy modules sharing a chunk, so the build helper wraps the dynamic import and dispatches `vite:preloadError` when it fails. */
function builtApplication(): Promise<{ readonly directory: string; readonly lazy: string }> {
  assets ??= (async () => {
    const directory = realpathSync(mkdtempSync(join(tmpdir(), "staffage-stale-")));
    writeFileSync(join(directory, "shared.js"), "export const shared = () => 'shared'.repeat(40);\n");
    writeFileSync(join(directory, "lazy-a.js"), "import { shared } from './shared.js';\nglobalThis.lazyA = shared();\n");
    writeFileSync(join(directory, "lazy-b.js"), "import { shared } from './shared.js';\nglobalThis.lazyB = shared();\n");
    writeFileSync(join(directory, "entry.js"), "if (new URL(import.meta.url).searchParams.has('lazy')) setTimeout(() => { import('./lazy-a.js'); import('./lazy-b.js'); }, 50);\n");
    await build({ configFile: false, envFile: false, logLevel: "silent", root: directory, cacheDir: join(directory, ".cache"), build: { outDir: join(directory, "out"), minify: false, modulePreload: { polyfill: false }, rollupOptions: { input: join(directory, "entry.js"), output: { entryFileNames: "assets/entry.js", chunkFileNames: "assets/[name].js" } } } });
    return { directory: join(directory, "out"), lazy: "lazy-a.js" };
  })();
  return assets;
}

/** 🌐️ Serves the document with the production bootstrap in front of the hashed entry from loopback; the module the scenario names answers 404, as after a release that removed it. */
async function withBrowser<T>(use: (harness: Harness) => Promise<T>): Promise<T> {
  const application = await builtApplication();
  const documents: string[] = [];
  const state = { missing: "none" as Missing };
  const server: Server = createServer((request, response) => {
    const url = request.url ?? "/";
    const pathname = url.split("?")[0]!;
    if (pathname.startsWith("/assets/")) {
      const name = pathname.slice("/assets/".length);
      const absent = (state.missing === "entry" && name === "entry.js") || (state.missing === "lazy" && name.startsWith("lazy-"));
      if (absent) return void response.writeHead(404).end();
      try {
        return void response.writeHead(200, { "Content-Type": "text/javascript" }).end(readFileSync(join(application.directory, "assets", name)));
      } catch {
        return void response.writeHead(404).end();
      }
    }
    if (pathname === "/old.webp" || pathname === "/favicon.ico") return void response.writeHead(404).end();
    documents.push(url);
    const script = state.missing === "lazy" ? "/assets/entry.js?lazy=1" : "/assets/entry.js";
    response.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" }).end(`<!doctype html><meta charset="utf-8"><script>${STALE_CHUNK_BOOT_SCRIPT}</script><script id="${STALE_CHUNK_ENTRY_ID}" type="module" src="${script}"></script><img id="image" src="/old.webp">`);
  });
  await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
  const address = server.address();
  const browser = await (await loadPlaywrightV1(resolve(import.meta.dirname, "../../../../../.."))).chromium.launch({ channel: process.env.TEACHING_ARCHITECTURE_STAFFAGE_BROWSER_CHANNEL ?? "chromium", args: ["--disable-crash-reporter", "--disable-crashpad"] });
  const harness: Harness = {
    browser,
    origin: `http://127.0.0.1:${typeof address === "object" && address !== null ? address.port : 0}`,
    documents,
    get missing() { return state.missing; },
    set missing(value: Missing) { state.missing = value; },
    close: async () => { await browser.close(); server.close(); },
  };
  try {
    return await use(harness);
  } finally {
    await harness.close();
  }
}

type Tab = { readonly page: Page; readonly url: () => string; readonly stored: () => Promise<unknown>; readonly settle: () => Promise<void> };

/** 🪟️ A real tab: the clock fixed at `now`, `crypto.randomUUID` answering the nonce, the recovery record and the storage failure of the scenario in place before the document runs. */
async function tab(harness: Harness, options: { readonly missing: Missing; readonly path: string; readonly now: number; readonly remembered?: { readonly returnPath: string }; readonly throwing?: "getItem" | "setItem" }): Promise<Tab> {
  harness.missing = options.missing;
  const context = await harness.browser.newContext();
  const page = await context.newPage();
  await page.clock.setFixedTime(options.now);
  await page.addInitScript(({ nonce: id, key, record, throwing }) => {
    Object.defineProperty(window.crypto, "randomUUID", { value: () => id });
    if (throwing !== undefined) Storage.prototype[throwing] = () => { throw new Error("denied"); };
    else if (record !== undefined && window.sessionStorage.getItem("__seeded") === null) {
      window.sessionStorage.setItem(key, JSON.stringify(record));
      window.sessionStorage.setItem("__seeded", "1");
    }
  }, { nonce, key: STALE_CHUNK_RELOAD_KEY, record: options.remembered === undefined ? undefined : { started: 1_000_000, recoveryPath: firstPath, returnPath: options.remembered.returnPath }, throwing: options.throwing });
  await page.goto(harness.origin + options.path, { waitUntil: "load" });
  return {
    page,
    url: () => tail(page.url()),
    stored: () => page.evaluate((key) => JSON.parse(window.sessionStorage.getItem(key) ?? "null"), STALE_CHUNK_RELOAD_KEY),
    settle: async () => { await page.waitForTimeout(1200); },
  };
}

const mounted = (page: Page) => page.evaluate((event) => void window.dispatchEvent(new Event(event)), STALE_CHUNK_MOUNTED_EVENT);

async function recoveredInChromium(missing: "lazy" | "entry") {
  return withBrowser(async (harness) => {
    const opened = await tab(harness, { missing, path: BASE_TAIL, now: 1_000_000 });
    await opened.page.waitForURL((url) => url.pathname.startsWith(STALE_CHUNK_RECOVERY_PATH_PREFIX), { timeout: 15_000 });
    await opened.settle();
    const parsed = new URL(harness.origin + opened.url());
    return { projection: { target: missing, replacedWith: opened.url(), query: parsed.searchParams.getAll("query"), hash: parsed.hash, stored: await opened.stored() } };
  });
}

const seeded = { returnPath: "/gall%65ry" };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "first-missing-entry-script": { subject: () => replacesAfterMissing("entry"), oracle: () => recoveredInChromium("entry") },
    "first-missing-lazy-chunk": { subject: () => replacesAfterMissing("lazy"), oracle: () => recoveredInChromium("lazy") },
    restore: {
      subject: () => {
        const tab = page(original.replace("/gall%65ry", firstPath), 1_020_000);
        remember(tab.window);
        tab.window.history.replaceState({ selection: "viewer" }, "");
        tab.mount();
        expect(tab.window.location.href).toBe(original);
        expect(tab.window.history.state).toEqual({ selection: "viewer" });
        expect(tab.window.history.length).toBe(1);
        expect(tab.replaced).toEqual([]);
        const revision = tab.window.document.documentElement.getAttribute(RECOVERY_REVISION_ATTRIBUTE);
        expect(revision).toBe(firstPath.slice(STALE_CHUNK_RECOVERY_PATH_PREFIX.length));
        return { projection: { restored: tail(tab.window.location.href), state: tab.window.history.state, historyEntriesAdded: tab.window.history.length - 1, revision } };
      },
      oracle: () => withBrowser(async (harness) => {
        const opened = await tab(harness, { missing: "none", path: FIRST_TAIL, now: 1_020_000, remembered: seeded });
        await opened.page.evaluate(() => window.history.replaceState({ selection: "viewer" }, ""));
        const before = await opened.page.evaluate(() => window.history.length);
        await mounted(opened.page);
        const revision = await opened.page.evaluate((attribute) => document.documentElement.getAttribute(attribute), RECOVERY_REVISION_ATTRIBUTE);
        return { projection: { restored: opened.url(), state: await opened.page.evaluate(() => window.history.state), historyEntriesAdded: (await opened.page.evaluate(() => window.history.length)) - before, revision } };
      }),
    },
    "unrelated-404": {
      subject: () => {
        const url = "https://staffage.example/missing?__staffage_reload=123#detail";
        const tab = page(url, 1_020_000);
        remember(tab.window);
        tab.mount();
        expect(tab.window.location.href).toBe(url);
        expect(tab.replaced).toEqual([]);
        const recoveryUrl = "https://staffage.example" + firstPath;
        const noAttempt = page(recoveryUrl, 1_020_000);
        noAttempt.mount();
        expect(noAttempt.window.location.href).toBe(recoveryUrl);
        expect(noAttempt.fail("entry")).toBe(false);
        expect(noAttempt.replaced).toEqual([]);
        const invalidTarget = page(recoveryUrl, 1_020_000);
        remember(invalidTarget.window, "https://example.org/");
        invalidTarget.mount();
        expect(invalidTarget.window.location.href).toBe(recoveryUrl);
        return { projection: { kept: [tail(tab.window.location.href), tail(noAttempt.window.location.href), tail(invalidTarget.window.location.href)] } };
      },
      oracle: () => withBrowser(async (harness) => {
        const unrelated = await tab(harness, { missing: "none", path: UNRELATED_TAIL, now: 1_020_000, remembered: seeded });
        await mounted(unrelated.page);
        const noAttempt = await tab(harness, { missing: "none", path: firstPath, now: 1_020_000 });
        await mounted(noAttempt.page);
        harness.missing = "entry";
        await noAttempt.page.reload({ waitUntil: "load" });
        await noAttempt.settle();
        const invalid = await tab(harness, { missing: "none", path: firstPath, now: 1_020_000, remembered: { returnPath: "https://example.org/" } });
        await mounted(invalid.page);
        return { projection: { kept: [unrelated.url(), noAttempt.url(), invalid.url()] } };
      }),
    },
    cooldown: {
      subject: () => {
        const url = original.replace("/gall%65ry", firstPath);
        const blocked = page(url, 1_059_999);
        remember(blocked.window);
        expect(blocked.fail("entry")).toBe(false);
        expect(blocked.fail("lazy")).toBe(false);
        expect(blocked.replaced).toEqual([]);
        const retry = page(url, 1_060_000);
        remember(retry.window);
        expect(retry.fail("lazy")).toBe(true);
        expect(retry.fail("entry")).toBe(false);
        const rotated = original.replace("/gall%65ry", "/__staffage_recovery-1060000-" + nonce);
        expect(retry.replaced).toEqual([rotated]);
        expect(stored(retry).returnPath).toBe("/gall%65ry");
        return { projection: { blockedReplaced: blocked.replaced, rotated: tail(rotated), returnPath: stored(retry).returnPath } };
      },
      oracle: () => withBrowser(async (harness) => {
        const blocked = await tab(harness, { missing: "entry", path: FIRST_TAIL, now: 1_059_999, remembered: seeded });
        await blocked.settle();
        const navigated = harness.documents.length;
        const retry = await tab(harness, { missing: "lazy", path: FIRST_TAIL, now: 1_060_000, remembered: seeded });
        await retry.page.waitForURL((url) => url.pathname.includes("-1060000-"), { timeout: 15_000 });
        await retry.settle();
        return { projection: { blockedReplaced: blocked.url() === FIRST_TAIL && navigated === 1 ? [] : [blocked.url()], rotated: retry.url(), returnPath: ((await retry.stored()) as { returnPath: string }).returnPath } };
      }),
    },
    storage: {
      subject: () => {
        const outcomes: string[] = [];
        for (const method of ["getItem", "setItem"] as const) {
          const tab = page();
          const prototype = tab.window.Storage.prototype as unknown as Record<string, unknown>;
          const real = prototype[method];
          prototype[method] = () => {
            throw new Error("denied");
          };
          try {
            expect(tab.fail("entry")).toBe(false);
            expect(tab.fail("lazy")).toBe(false);
            expect(tab.replaced).toEqual([]);
            expect(tab.mount).not.toThrow();
          } finally {
            prototype[method] = real;
          }
          outcomes.push(method);
        }
        return { projection: { throwing: outcomes, navigated: false } };
      },
      oracle: () => withBrowser(async (harness) => {
        const throwing: string[] = [];
        for (const method of ["getItem", "setItem"] as const) {
          for (const missing of ["entry", "lazy"] as const) {
            const before = harness.documents.length;
            const opened = await tab(harness, { missing, path: BASE_TAIL, now: 1_000_000, throwing: method });
            await opened.settle();
            if (opened.url() !== BASE_TAIL || harness.documents.length !== before + 1) throw new Error(`the page navigated with ${method} throwing and the ${missing} missing`);
          }
          throwing.push(method);
        }
        return { projection: { throwing, navigated: false } };
      }),
    },
    "unrelated-asset": {
      subject: () => {
        const tab = page("https://staffage.example/missing?__staffage_reload=123#detail", 1_020_000);
        remember(tab.window);
        expect(tab.fail("image")).toBe(false);
        expect(tab.replaced).toEqual([]);
        return { projection: { navigated: false } };
      },
      oracle: () => withBrowser(async (harness) => {
        const before = harness.documents.length;
        const opened = await tab(harness, { missing: "image", path: UNRELATED_TAIL, now: 1_020_000, remembered: seeded });
        await opened.settle();
        return { projection: { navigated: opened.url() !== UNRELATED_TAIL || harness.documents.length !== before + 1 } };
      }),
    },
  },
});

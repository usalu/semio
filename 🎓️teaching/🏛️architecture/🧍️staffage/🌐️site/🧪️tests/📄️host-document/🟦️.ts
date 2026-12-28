/** 📄️ The site's document assumes no language: it names itself in English then German and carries no `lang` of its own.
 * @see ../../🏗️builder/🌐️vite/🟦️.ts */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import { expect, it } from "vitest";
import { STAFFAGE_SITE_HEADERS, STAFFAGE_SITE_HOST, staffageContentSecurityPolicy, staffageHostDocument, staffageReleaseHtml } from "../../🏗️builder/🌐️vite/🟦️.ts";
import { STALE_CHUNK_BOOT_SCRIPT, STALE_CHUNK_ENTRY_ID } from "../../🛟️recovery/🟦️.ts";

it("states title, loading text and noscript in English first, then German", () => {
  for (const texts of [staffageHostDocument.title, staffageHostDocument.loading?.title, staffageHostDocument.noscript]) {
    expect(Array.isArray(texts)).toBe(true);
    expect((texts as readonly { readonly lang: string }[]).map((entry) => entry.lang)).toEqual(["en", "de"]);
  }
});

it("publishes under staffage.semio-tech.com", () => {
  expect(STAFFAGE_SITE_HOST).toBe("staffage.semio-tech.com");
  expect(staffageHostDocument.cnameHost).toBe(STAFFAGE_SITE_HOST);
  expect(STAFFAGE_SITE_HEADERS).toContain("Cache-Control: no-cache");
  const html = `<meta charset="UTF-8" />\n<title>t</title>\n<script>boot()</script>`;
  expect(staffageContentSecurityPolicy(html)).toContain("script-src 'self' 'wasm-unsafe-eval' 'sha256-");
  expect(staffageContentSecurityPolicy(html)).toContain("connect-src 'self'");
});

it("lets the DWG encoder compile WebAssembly without allowing eval", () => {
  const scripts = staffageContentSecurityPolicy("<title>t</title>").split("; ").find((directive) => directive.startsWith("script-src "))!;
  expect(scripts.split(" ")).toContain("'wasm-unsafe-eval'");
  expect(scripts.split(" ")).not.toContain("'unsafe-eval'");
});

it("ships a source document without a lang attribute", () => {
  expect(readFileSync(resolve(import.meta.dirname, "../../🌐️.html"), "utf8")).not.toMatch(/<html[^>]*\slang=/u);
});

it("installs recovery before the entry and authorizes the exact inline script in CSP", () => {
  const html = staffageReleaseHtml(`<head><meta charset="UTF-8" /><title>t</title><script type="module" crossorigin src="/assets/entry.js"></script></head>`);
  const { document } = new JSDOM(html).window;
  const policy = document.querySelector('meta[http-equiv="Content-Security-Policy"]')!;
  const entry = document.getElementById(STALE_CHUNK_ENTRY_ID)!;
  const boot = [...document.scripts].find((script) => script.text === STALE_CHUNK_BOOT_SCRIPT)!;
  expect(entry.getAttribute("src")).toBe("/assets/entry.js");
  expect(policy.nextElementSibling).toBe(boot);
  expect(boot.compareDocumentPosition(entry)).toBe(document.DOCUMENT_POSITION_FOLLOWING);
  expect(policy.getAttribute("content")).toContain(`'sha256-${createHash("sha256").update(boot.text).digest("base64")}'`);
});

it("offers a localized keyboard-operable retry when the entry still fails during recovery", () => {
  const url = "https://staffage.example/__staffage_recovery-previous?theme=dark#/humans/walking-commuter";
  const html = staffageReleaseHtml('<!doctype html><head><meta charset="UTF-8" /><title>t</title><link rel="icon" href="./🛡️favicon.svg" /><script type="module" src="/assets/entry.js"></script></head><body><div id="root">Loading</div></body>');
  const { window } = new JSDOM(html, { url });
  const { document } = window;
  const replaced: string[] = [];
  window.sessionStorage.setItem("staffage.stale-chunk-reload", JSON.stringify({ started: 100, recoveryPath: "/__staffage_recovery-previous", returnPath: "/gallery" }));
  const host = { document, navigator: { languages: ["de-CH"] }, sessionStorage: window.sessionStorage, location: { href: url, replace: (target: string) => replaced.push(target) }, crypto: { randomUUID: () => "new" }, addEventListener: window.addEventListener.bind(window) };
  new Function("window", "Date", "URL", STALE_CHUNK_BOOT_SCRIPT)(host, { now: () => 101 }, URL);
  expect(document.querySelector("#root button")).toBeNull();
  document.getElementById(STALE_CHUNK_ENTRY_ID)!.dispatchEvent(new window.Event("error", { cancelable: true }));
  const retry = document.querySelector<HTMLButtonElement>('#root [lang="de"] button')!;
  expect(retry?.textContent).toBe("Erneut versuchen");
  expect(document.activeElement).toBe(retry);
  expect(document.querySelector("#root [lang=en]")).toBeNull();
  expect(replaced).toEqual([]);
  retry.click();
  expect(replaced).toEqual(["https://staffage.example/__staffage_recovery-101-new?theme=dark#/humans/walking-commuter"]);
  expect(JSON.parse(window.sessionStorage.getItem("staffage.stale-chunk-reload")!).returnPath).toBe("/gallery");
  expect(document.querySelector<HTMLLinkElement>('link[rel="icon"]')!.getAttribute("href")).toBe("/🛡️favicon.svg");
});

it.each([
  { outcome: "recovered", required: false, navigates: false, observed: true },
  { outcome: "failed", required: false, navigates: true, observed: true },
  { outcome: "cancelled", required: false, navigates: false, observed: true },
  { outcome: "recovered", required: true, navigates: true, observed: true },
  { outcome: "failed", required: false, navigates: false, observed: false },
] as const)("arbitrates a $outcome fallback with required=$required and observed=$observed", ({ outcome, required, navigates, observed }) => {
  const url = "https://staffage.example/?view=plan#/humans/walking-commuter";
  const { window } = new JSDOM("", { url });
  const replaced: string[] = [];
  const timers: Array<() => void> = [];
  const host = { document: window.document, sessionStorage: window.sessionStorage, location: { href: url, replace: (target: string) => replaced.push(target) }, crypto: { randomUUID: () => "nonce" }, addEventListener: window.addEventListener.bind(window) };
  new Function("window", "Date", "URL", "setTimeout", STALE_CHUNK_BOOT_SCRIPT)(host, { now: () => 101 }, URL, (task: () => void) => timers.push(task));
  const error = new Error("module unavailable");
  function announce(name: string, detail: unknown): void { window.dispatchEvent(new window.CustomEvent(name, { detail })); }
  if (observed) {
    const event = new window.Event("vite:preloadError", { cancelable: true });
    window.dispatchEvent(Object.assign(event, { payload: error }));
  }
  const token = {};
  announce("staffage:preload-fallback", { error, token, outcome: "pending" });
  const secondConsumer = {};
  if (required) announce("staffage:preload-fallback", { error, token: secondConsumer, outcome: "pending" });
  for (const task of timers) task();
  expect(replaced).toEqual([]);
  announce("staffage:preload-fallback", { error, token, outcome });
  if (required) {
    announce("staffage:required-preload-failed", error);
    expect(replaced).toHaveLength(1);
    announce("staffage:preload-fallback", { error, token: secondConsumer, outcome: "cancelled" });
  }
  expect(replaced).toEqual(navigates ? ["https://staffage.example/__staffage_recovery-101-nonce?view=plan#/humans/walking-commuter"] : []);
});

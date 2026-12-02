/** 📄️ The site's document assumes no language: it names itself in English then German and carries no `lang` of its own; the release build names the host, ships the CDN files and seals its scripts.
 * @see ../../🏗️builder/🌐️vite/🟦️.ts */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import { expect, it } from "vitest";
import { VOLLEYBALL_ICON_SVG, VOLLEYBALL_MANIFEST, VOLLEYBALL_SITE_HEADERS, VOLLEYBALL_SITE_HOST, VOLLEYBALL_SITE_TITLE, volleyballContentSecurityPolicy, volleyballHostDocument, volleyballReleaseHtml } from "../../🏗️builder/🌐️vite/🟦️.ts";
import { STALE_CHUNK_BOOT_SCRIPT, STALE_CHUNK_ENTRY_ID } from "../../🛟️recovery/🟦️.ts";

it("states title, loading text and noscript in English first, then German", () => {
  for (const texts of [volleyballHostDocument.title, volleyballHostDocument.loading?.title, volleyballHostDocument.noscript]) {
    expect(Array.isArray(texts)).toBe(true);
    expect((texts as readonly { readonly lang: string }[]).map((entry) => entry.lang)).toEqual(["en", "de"]);
  }
  expect(VOLLEYBALL_SITE_TITLE.map((entry) => entry.lang)).toEqual(["en", "de"]);
});

it("publishes under volleyball.semio-tech.com", () => {
  expect(VOLLEYBALL_SITE_HOST).toBe("volleyball.semio-tech.com");
  expect(volleyballHostDocument.cnameHost).toBe(VOLLEYBALL_SITE_HOST);
  expect(VOLLEYBALL_SITE_HEADERS).toContain("Cache-Control: no-cache");
  expect(VOLLEYBALL_SITE_HEADERS).toContain("X-Frame-Options: DENY");
  expect(VOLLEYBALL_SITE_HEADERS).toContain("Cache-Control: public, max-age=31536000, immutable");
});

it("allows the 3D stage its workers and WebAssembly without allowing eval", () => {
  const policy = volleyballContentSecurityPolicy("<title>t</title>").split("; ");
  const scripts = policy.find((directive) => directive.startsWith("script-src "))!.split(" ");
  expect(scripts).toContain("'wasm-unsafe-eval'");
  expect(scripts).not.toContain("'unsafe-eval'");
  expect(policy).toContain("worker-src 'self' blob:");
  expect(policy).toContain("connect-src 'self'");
  expect(policy).toContain("object-src 'none'");
});

it("ships a source document without a lang attribute and with the safe-area viewport", () => {
  const source = readFileSync(resolve(import.meta.dirname, "../../🌐️.html"), "utf8");
  expect(source).not.toMatch(/<html[^>]*\slang=/u);
  expect(source).toContain("viewport-fit=cover");
});

it("installs recovery before the entry and authorizes the exact inline script in CSP", () => {
  const html = volleyballReleaseHtml(`<head><meta charset="UTF-8" /><title>t</title><script type="module" crossorigin src="/assets/entry.js"></script></head>`);
  const { document } = new JSDOM(html).window;
  const policy = document.querySelector('meta[http-equiv="Content-Security-Policy"]')!;
  const entry = document.getElementById(STALE_CHUNK_ENTRY_ID)!;
  const boot = [...document.scripts].find((script) => script.text === STALE_CHUNK_BOOT_SCRIPT)!;
  expect(entry.getAttribute("src")).toBe("/assets/entry.js");
  expect(policy.nextElementSibling).toBe(boot);
  expect(boot.compareDocumentPosition(entry)).toBe(document.DOCUMENT_POSITION_FOLLOWING);
  expect(policy.getAttribute("content")).toContain(`'sha256-${createHash("sha256").update(boot.text).digest("base64")}'`);
});

it("describes the site in both languages, for both colour schemes and as an installable app", () => {
  const html = volleyballReleaseHtml(`<head><meta charset="UTF-8" /><title>t</title><script type="module" src="/a.js"></script></head>`);
  const { document } = new JSDOM(html).window;
  expect([...document.querySelectorAll('meta[name="description"]')].map((meta) => meta.getAttribute("lang"))).toEqual(["en", "de"]);
  expect(document.querySelectorAll('meta[name="theme-color"]').length).toBe(2);
  expect(document.querySelector('link[rel="manifest"]')?.getAttribute("href")).toBe("/manifest.webmanifest");
  expect(document.querySelector('link[rel="apple-touch-icon"]')?.getAttribute("href")).toBe("/icon.svg");
  expect(VOLLEYBALL_MANIFEST.display).toBe("standalone");
  expect(VOLLEYBALL_MANIFEST.icons.map((icon) => icon.purpose)).toEqual(["any", "maskable"]);
  expect(new JSDOM(VOLLEYBALL_ICON_SVG, { contentType: "image/svg+xml" }).window.document.documentElement.getAttribute("viewBox")).toBe("0 0 512 512");
});

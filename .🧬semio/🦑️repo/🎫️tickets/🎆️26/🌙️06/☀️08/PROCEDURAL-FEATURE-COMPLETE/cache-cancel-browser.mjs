import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "@playwright/test";

const source = await readFile("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/⬇️download/🟦️.ts", "utf8");
const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source);
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const { pathname } = new URL(request.url);
  if (pathname === "/download.js") return new Response(code, { headers: { "content-type": "text/javascript" } });
  return new Response(pathname === "/" ? "<!doctype html>" : "a");
} });
let browser;
try {
  browser = await chromium.launch({ headless: true });
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const results = await page.evaluate(async () => {
    const { downloadFiles } = await import("/download.js");
    const cache = await caches.open("cancellation");
    const kept = new URL("/kept", location.href).href;
    await cache.put(kept, new Response("kept"));
    const cases = [];
    for (const operation of ["match", "put"]) {
      const url = new URL("/" + operation, location.href).href;
      const started = Promise.withResolvers();
      const gate = Promise.withResolvers();
      const abort = new AbortController();
      const cause = new DOMException("Cancelled", "AbortError");
      let requests = 0;
      const result = downloadFiles([{ url, bytes: 1 }], {
        fetch: (...args) => { requests++; return fetch(...args); },
        cache: {
          match: async (key) => {
            const found = await cache.match(key);
            if (operation === "match") { started.resolve(); await gate.promise; }
            return found;
          },
          put: async (key, response) => {
            await cache.put(key, response);
            started.resolve();
            await gate.promise;
          },
        },
      }, () => {}, abort.signal).then(() => false, (error) => error === cause);
      await started.promise;
      abort.abort(cause);
      const cancelled = await Promise.race([result, new Promise((resolve) => setTimeout(() => resolve("pending"), 500))]);
      gate.resolve();
      await result;
      cases.push({ operation, cancelled, requests, stored: Boolean(await cache.match(url)) });
    }
    return { cases, kept: await (await cache.match(kept)).text() };
  });
  assert.deepEqual(results, {
    cases: [
      { operation: "match", cancelled: true, requests: 0, stored: false },
      { operation: "put", cancelled: true, requests: 1, stored: true },
    ],
    kept: "kept",
  });
  console.log(JSON.stringify(results));
} finally {
  await browser?.close();
  server.stop(true);
}

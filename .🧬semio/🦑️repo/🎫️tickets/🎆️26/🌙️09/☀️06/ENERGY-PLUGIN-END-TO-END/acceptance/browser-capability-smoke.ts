import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {workerSupportsStartup} from "./startup-matrix-policy.ts";
import {probeStartupWorker} from "./worker-jspi.ts";
import workerFixture from "./startup-matrix-policy.json";
import {browserHome} from "./browser-home.ts";
import {args, repo} from "./site-context.ts";

const engine = process.argv[2] ?? "webkit";
assert(engine === "chromium" || engine === "firefox" || engine === "webkit", "Expected a managed browser engine");
const playwright = await loadPlaywrightV1(repo);
const home = browserHome(engine, resolve(import.meta.dirname, "..", "🗑️generated"));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch: () => new Response("<!doctype html><title>Browser capability smoke</title>", {
    headers: {"content-type": "text/html; charset=utf-8"},
  }),
});
try {
  const browser = await playwright[engine].launch({headless: true, timeout: 15_000, ...(engine === "chromium" ? {args} : {}), ...(home ? {env: home.env} : {})});
  try {
    const page = await browser.newPage();
    await page.goto(server.url.href, {waitUntil: "domcontentloaded"});
    const capabilities = await page.evaluate(() => {
      const wasm = globalThis.WebAssembly as typeof WebAssembly & {Suspending?: unknown; promising?: unknown};
      let decompression = false;
      try { new DecompressionStream("gzip"); decompression = true; } catch {}
      return {
        wasm: typeof wasm?.instantiate === "function",
        suspending: typeof wasm?.Suspending === "function",
        promising: typeof wasm?.promising === "function",
        workers: typeof globalThis.Worker === "function",
        decompression,
      };
    });
    const worker = await page.evaluate(probeStartupWorker, {timeoutMs: 10_000, ...workerFixture.deflate});
    console.log(JSON.stringify({engine, version: browser.version(), capabilities, worker}));
    assert(workerSupportsStartup(worker), "The managed module worker lacks JSPI or raw Deflate");
    assert(Object.values(capabilities).every(Boolean), "The managed browser lacks a required runtime API");
  } finally {
    await browser.close();
  }
} finally {
  server.stop(true);
  await home?.close();
}

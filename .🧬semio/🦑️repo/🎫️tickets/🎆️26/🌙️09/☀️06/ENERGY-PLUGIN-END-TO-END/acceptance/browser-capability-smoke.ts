import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {workerSupportsJspi} from "./startup-matrix-policy.ts";
import {probeWorkerJspi} from "./worker-jspi.ts";
import {browserHome} from "./browser-home.ts";
import {args, repo} from "./site-context.ts";

const engine = process.argv[2] ?? "webkit";
assert(engine === "chromium" || engine === "firefox" || engine === "webkit", "Expected a managed browser engine");
const playwright = await loadPlaywrightV1(repo);
const home = browserHome(engine, resolve(import.meta.dirname, "..", "🗑️generated"));
try {
  const browser = await playwright[engine].launch({headless: true, timeout: 15_000, ...(engine === "chromium" ? {args} : {}), ...(home ? {env: home.env} : {})});
  try {
    const page = await browser.newPage();
    const capabilities = await page.evaluate(() => {
      const wasm = globalThis.WebAssembly as typeof WebAssembly & {Suspending?: unknown; promising?: unknown};
      return {
        wasm: typeof wasm?.instantiate === "function",
        suspending: typeof wasm?.Suspending === "function",
        promising: typeof wasm?.promising === "function",
        workers: typeof globalThis.Worker === "function",
        decompression: typeof globalThis.DecompressionStream === "function",
      };
    });
    const worker = await page.evaluate(probeWorkerJspi, 10_000);
    console.log(JSON.stringify({engine, version: browser.version(), capabilities, worker}));
    assert(workerSupportsJspi(worker), "The managed module worker lacks JSPI");
    assert(Object.values(capabilities).every(Boolean), "The managed browser lacks a required runtime API");
  } finally {
    await browser.close();
  }
} finally {
  home?.close();
}

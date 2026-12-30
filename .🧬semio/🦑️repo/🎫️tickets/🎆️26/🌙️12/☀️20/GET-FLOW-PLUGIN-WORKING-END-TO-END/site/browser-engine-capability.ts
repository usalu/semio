import assert from "node:assert/strict";
import { join } from "node:path";
const workspace = process.cwd();
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(workspace, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, firefox, webkit } = await import(join(workspace, "node_modules/playwright/index.mjs"));
const { browserSupportV1, unsupportedBrowserScriptV1, UNSUPPORTED_BROWSER_TEXTS_V1 } =
  await import(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts"));
const wasm = Uint8Array.of(
  0,97,115,109,1,0,0,0, 1,5,1,96,0,1,127,
  2,14,1,3,101,110,118,6,97,110,115,119,101,114,0,0,
  3,2,1,0, 7,7,1,3,114,117,110,0,1, 10,6,1,4,0,16,0,11,
);
assert.ok(WebAssembly.validate(wasm));
const response = "<!doctype html><meta charset=utf-8><script>" + unsupportedBrowserScriptV1() + "</script><main>Capability probe</main>";
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  return new URL(request.url).pathname === "/" ? new Response(response, { headers: { "content-type": "text/html; charset=utf-8" } }) :
    new Response(wasm, {headers: {"content-type": "application/wasm"}});
}});
const requested = process.argv.slice(2);
assert.ok(requested.every(name => ["chrome", "firefox", "webkit"].includes(name)));
let failed = 0;
try {
  for (const [name, type, options] of [["chrome", chromium, { channel: "chrome" }], ["firefox", firefox, {}], ["webkit", webkit, {}]] as const) {
    if (requested.length && !requested.includes(name)) continue;
    try {
      const browser = await type.launch(options);
      try {
        for (const lang of ["en", "de"] as const) {
          const page = await browser.newPage({ locale: lang === "en" ? "en-US" : "de-DE" });
          try {
            await page.goto(server.url.href);
            const support = await page.evaluate(`(${browserSupportV1.toString()})(window)`);
            const runtime = await page.evaluate(async () => {
              const wasm = WebAssembly as typeof WebAssembly & {
                Suspending?: new (source: () => Promise<number>) => CallableFunction;
                promising?: (source: WebAssembly.ExportValue) => () => Promise<number>;
              };
              const module = await wasm.compileStreaming(fetch("/probe.wasm"));
              if (!wasm.Suspending || !wasm.promising) return { compileStreaming: true, asynchronousWasmValue: null };
              const wraps = new wasm.Suspending(async () => (await Promise.resolve(40)) + 2);
              const instance = await wasm.instantiate(module, {env: {answer: wraps as WebAssembly.ImportValue}});
              return { compileStreaming: true, asynchronousWasmValue: await wasm.promising(instance.exports.run!)() };
            });
            const banner = page.getByRole("alert");
            if (support === "none") {
              assert.equal(await banner.textContent(), UNSUPPORTED_BROWSER_TEXTS_V1[lang]);
              assert.equal(await banner.locator("p").getAttribute("lang"), lang);
            } else {
              assert.equal(await banner.count(), 0);
              assert.equal(runtime.asynchronousWasmValue, 42);
            }
            console.log(JSON.stringify({ engine: name, version: browser.version(), lang, support, ...runtime }));
            await page.addInitScript(() => Object.defineProperty(WebAssembly, "Suspending", { value: undefined, configurable: true }));
            await page.reload();
            assert.equal(await page.getByRole("alert").textContent(), UNSUPPORTED_BROWSER_TEXTS_V1[lang]);
            assert.equal(await page.getByRole("alert").locator("p").getAttribute("lang"), lang);
          } finally { await page.close(); }
        }
      } finally { await browser.close(); }
    } catch (error) {
      console.error(name, error);
      failed++;
    }
  }
} finally { await server.stop(true); }
if (failed) process.exitCode = 1;

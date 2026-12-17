/** 🧪️ Runs the Norm browser against locally served synthetic Play asset bytes. */
import { strict as assert } from "node:assert";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const { normRouteChromiumV1, openNormRoutePageV1 } = await import(pathToFileURL(join(process.cwd(), "✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🏃️driver/🟦️.ts")).href);
const requested: string[] = [];
const wasm = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0);
const modules = Bun.serve({
  hostname: "127.0.0.1", port: 0,
  fetch(request) {
    requested.push(new URL(request.url).pathname + new URL(request.url).search);
    return new Response(wasm, {headers: {"Content-Type": "application/wasm", "Access-Control-Allow-Origin": "*"}});
  },
});
const shell = Bun.serve({
  hostname: "127.0.0.1", port: 0,
  fetch: () => new Response("<!doctype html><title>Synthetic Play shell</title>", {headers: {"Content-Type": "text/html"}}),
});

try {
  const browser = await normRouteChromiumV1().launch({ timeout: 20_000 });
  try {
    const page = await openNormRoutePageV1(browser, {locale:"de"}, {
      PLAY_E2E_RELEASE_ORIGINS: JSON.stringify({"https://modules.assets.semio-tech.com": modules.url.origin}),
    });
    await page.goto(shell.url.href, {timeout: 10_000});
    const result = await page.evaluate(async () => {
      const response = await fetch("https://modules.assets.semio-tech.com/s.norm@1/synthetic.wasm?cohort=fixture");
      const bytes = await response.arrayBuffer();
      return {type: response.headers.get("content-type"), valid: WebAssembly.validate(bytes), bytes: [...new Uint8Array(bytes)]};
    });
    assert.deepEqual(result, {type:"application/wasm",valid:true,bytes:[...wasm]});
    assert.deepEqual(requested, ["/s.norm@1/synthetic.wasm?cohort=fixture"]);
    console.log("Chromium loaded the exact synthetic WASM bytes through the held Norm publication interceptor");
  } finally { await browser.close(); }
} finally { await Promise.all([shell.stop(true), modules.stop(true)]); }

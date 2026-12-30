/** 🏃 Measures the existing Pages worker and the same worker with the current bounded memory stream. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { grantWasmMemoryStreamV1 } from "../../../../../../../🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts";

const [origin, file, rw, ...options] = process.argv.slice(2);
const useWebkit = options.includes("--webkit");
const streamedOnly = options.includes("--streamed-only");
const base = new URL(origin);
const runs = Number(rw ?? "3");
const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const output = resolve(file);
const rel = relative(join(ticket, "🗑️generated"), output);
assert.ok(base.protocol === "http:" && base.hostname === "127.0.0.1" && /^[\w.-]+\/[\w.-]+\.json$/u.test(rel));
assert.ok(Number.isInteger(runs) && runs >= 1 && runs <= 6);
const worker = "/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
const source = await (await fetch(new URL(worker, base))).text();
const anchor = "async (bytes) => WebAssembly.compile(setWasmMemoryMaximum(new Uint8Array(await bytes.arrayBuffer()), memoryBytes))";
assert.equal(source.split(anchor).length, 2);
const rewritten = grantWasmMemoryStreamV1.toString() + "\n" + source.replace(
  anchor,
  'async (bytes) => WebAssembly.compileStreaming(new Response(grantWasmMemoryStreamV1(bytes.body, memoryBytes), { headers: { "content-type": "application/wasm" } }))',
);
assert.ok(rewritten.includes("grantWasmMemoryStreamV1(bytes.body"));
const variants = [
  ["buffered", source],
  ["streamed", rewritten],
];
const servers = variants.filter(([variant]) => !streamedOnly || variant === "streamed").map(([variant, code]) => [variant, Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  async fetch(request) {
    const url = new URL(request.url);
    if (decodeURIComponent(url.pathname) === worker) return new Response(code, { headers: { "content-type": "text/javascript" } });
    return fetch(new URL(url.pathname + url.search, base), { method: request.method });
  },
})]);
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit, expect } = await import("@playwright/test");
const browser = useWebkit ? await webkit.launch() : await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const report = { origin: base.href, browser: useWebkit ? "webkit" : "chromium", runs: [], error: null };
try {
  for (let step = 0; step < runs; step++) {
    for (const [variant, server] of step % 2 ? [...servers].reverse() : servers) {
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
      try {
        const page = await context.newPage();
        const errors = [];
        const started = performance.now();
        const results = { variant, elapsedMs: null, workerMs: null, finalCorePartMs: null, errors };
        report.runs.push(results);
        page.on("pageerror", error => errors.push(error.message));
        page.on("console", event => { if (event.type() === "error") errors.push(event.text()); });
        context.on("requestfinished", request => {
          const path = decodeURIComponent(new URL(request.url()).pathname);
          if (path === worker) results.workerMs = Math.round(performance.now() - started);
          if (path.includes(".core.wasm.gz.bin.gz.")) results.finalCorePartMs = Math.round(performance.now() - started);
        });
        await page.goto(server.url.href, { waitUntil: "commit", timeout: 60_000 });
        if (useWebkit) await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90_000 });
        const menu = page.locator('[id="ui.menuBar.file"]').first();
        await expect(menu).toBeVisible({ timeout: 90_000 });
        const close = page.locator("[data-semio-sample-offer]").getByRole("button", { name: "Close", exact: true });
        if (await close.isVisible()) await close.click();
        await menu.click();
        await expect(page.locator('[id$="#editor.importArtifactDocument"]')).toBeVisible();
        results.elapsedMs = Math.round(performance.now() - started);
        assert.ok(results.workerMs !== null && results.finalCorePartMs !== null);
        assert.deepEqual(errors, []);
        console.log(variant, results.elapsedMs, "ms");
      } finally {
        await context.close();
      }
    }
  }
} catch (error) {
  report.error = error.message;
  throw error;
} finally {
  await browser.close();
  for (const [, server] of servers) server.stop(true);
  await mkdir(dirname(output), { recursive: true });
  await writeFile(output, JSON.stringify(report, null, 2) + "\n");
}

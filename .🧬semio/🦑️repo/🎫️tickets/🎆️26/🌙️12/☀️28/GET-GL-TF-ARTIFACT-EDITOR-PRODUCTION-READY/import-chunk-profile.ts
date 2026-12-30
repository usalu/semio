
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const bundle = await Bun.build({
  entrypoints: [resolve("🧰️framework/🔨️modules/🎠️kernel/🗄️file-open-import/🟦️.ts")],
  target: "browser",
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const code = await bundle.outputs[0]!.text();
const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const page = await browser.newPage();
  await page.route("https://import-pages.invalid/**", async route => {
    const bundle = new URL(route.request().url()).pathname === "/kernel.js";
    await route.fulfill({ contentType: bundle ? "text/javascript" : "text/html", body: bundle ? code : "<!doctype html>" });
  });
  await page.goto("https://import-pages.invalid");
  const samples = await page.evaluate(async () => {
    const kernel = await import(new URL("/kernel.js", location.href).href);
    const plan = kernel.planImportPayloadChunks;
    const cases = [
      { name: "24 MiB data URL", payload: "data:model/gltf-binary;base64," + "QS14".repeat(6 * 1024 * 1024) },
      { name: "8 MiB mixed script", payload: "a€ß😸".repeat(838_860) },
    ];
    const encoder = new TextEncoder();
    return cases.map(({name, payload}) => {
      const elapsed: number[] = [];
      const longestSlice: number[] = [];
      for (let sample = 0; sample < 4; sample++) {
        const start = performance.now();
        let largest = 0;
        let pages: {payload: string}[];
        if (typeof plan === "function") {
          const steps = plan(payload);
          let next;
          do {
            const now = performance.now();
            next = steps.next();
            largest = Math.max(largest, performance.now() - now);
          } while (!next.done);
          pages = Array.from({length: next.value.chunkCount}, (_, index) => next.value.chunkAt(index));
        } else {
          pages = kernel.importPayloadChunks(payload);
          largest = performance.now() - start;
        }
        if (sample > 0) {
          elapsed.push(performance.now() - start);
          longestSlice.push(largest);
        }
        if (pages.some(page => encoder.encode(page.payload).length > kernel.IMPORT_CHUNK_BYTES)
          || pages.map(page => page.payload).join("") !== payload) throw new Error("Import chunk parity failed");
      }
      return { name, elapsed, longestSlice, planner: typeof plan === "function" };
    });
  });
  console.log(JSON.stringify(samples));
} finally { await browser.close(); }

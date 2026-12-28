/** 🧪️ Optional mounted Raster cold, warm and corrupted-cache boot probe: repo capacity run --memory=3072 --cpu=1 -- repo tools exec bun -- <this file> <packed-site>. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { chromium, type Page } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { serveStaticSite, closeStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { staticSitePartCacheV1, staticSitePartDigestV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";

const folder = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw Error("Provide the retained packed Raster site");
const site = JSON.parse(await readFile(join(folder, "semio-site.json"), "utf8"));
const part = site.files.flatMap((file: { parts: { path: string; bytes: number }[] }) => file.parts).find((row: { path: string; bytes: number }) => staticSitePartDigestV1(row.path) && row.bytes > 0);
const { server, origin } = await serveStaticSite(folder);
try {
  const browser = await chromium.launch({ headless: true, args: browserArgs });
  try {
    const context = await browser.newContext({ locale: "en-US" });
    try {
      const page = await context.newPage();
      const bootLimit = 180_000;
      const boot = async (label: string, navigate: (page: Page) => ReturnType<Page["goto"]>) => {
        const started = performance.now();
        assert.ok((await navigate(page))?.ok(), label + " navigation failed");
        await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { state: "attached", timeout: bootLimit });
        assert.equal(await page.locator("[data-semio-os-error]").count(), 0, label + " startup error");
        console.log(label + " ready " + Math.round(performance.now() - started) + " ms");
      };
      const navigation = { waitUntil: "commit", timeout: bootLimit } as const;
      await boot("cold", page => page.goto(origin, navigation));
      await boot("warm", page => page.reload(navigation));
      if (!part) {
        console.log("The package has no split parts. Skipped the cached-part recovery check.");
      } else {
        const cache = staticSitePartCacheV1(part.path), digest = staticSitePartDigestV1(part.path)!;
        await page.evaluate(async ({ cache, size }) => {
          const store = await caches.open(cache.name);
          const held = await store.match(cache.key);
          if (!held) throw Error("Selected part was not cached");
          const bytes = new Uint8Array(await held.arrayBuffer());
          if (bytes.length !== size) throw Error("Cached part has unexpected size");
          bytes[0] ^= 255;
          await store.put(cache.key, new Response(bytes));
        }, { cache, size: part.bytes });
        await boot("corrupt cache recovery", page => page.reload(navigation));
        const recovered = await page.evaluate(async ({ cache, digest }) => {
          const response = await (await caches.open(cache.name)).match(cache.key);
          if (!response) return false;
          const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", await response.arrayBuffer()));
          return Array.from(hash, byte => byte.toString(16).padStart(2, "0")).join("") === digest;
        }, { cache, digest });
        assert.equal(recovered, true, "Corrupt cache entry must be replaced with the verified part");
        console.log("Recovered verified part " + part.path);
      }
    } finally { await context.close(); }
  } finally { await browser.close(); }
} finally { await closeStaticSite(server); }

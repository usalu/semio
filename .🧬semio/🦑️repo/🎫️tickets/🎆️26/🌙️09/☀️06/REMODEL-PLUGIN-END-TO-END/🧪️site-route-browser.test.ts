import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import { shellSteps } from "./🧪️remodel-live-journey/📜️shell-steps.mjs";
import { renderStartPageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts";
import remodel from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🌐️site/🔣️.json" with { type: "json" };
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { servePagesV1 } from "./📜️pages-server.mjs";
import { verifyAuthoredCoreRouteInPageV1 } from "./🧪️remodel-live-journey/📜️authored-core-route.mjs";
import { runLocalRecoveryV1 } from "./🧪️remodel-live-journey/📜️local-recovery.mjs";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import fixture from "./🔣️local-site-audit.json" with { type: "json" };

const copy = process.env.SEMIO_PLAYGROUND_COPY;
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(resolve(import.meta.dir, "../../../../../../.."));
const { chromium } = createRequire(copy ? resolve(copy, "package.json") : import.meta.url)("@playwright/test");
const put = async (root: string, path: string, bytes: string | Uint8Array) => { await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), bytes); };

test("Chromium reads real packed direct and split synthetic core routes", async () => {
  const root = await mkdtemp(join(import.meta.dir, "🗑️generated/site-route-"));
  const wasm = Buffer.from(fixture.plainHex, "hex"), sha256 = createHash("sha256").update(wasm).digest("hex");
  const browser = await chromium.launch();
  try {
    for (const split of [false, true]) {
      const source = join(root, split ? "s1" : "s0"), candidate = join(root, split ? "p1" : "p0");
      await put(source, "index.html", `<html><body><script type="module" src="/assets/app.js"></script></body></html>`);
      await put(source, "assets/app.js", `const ready = document.createElement("div"); ready.id = "remodeling.media"; ready.textContent = "Synthetic fixture ready"; document.body.append(ready);`);
      await put(source, "favicon.ico", new Uint8Array());
      await put(source, "404.html", renderStartPageV1(remodel as never, { notFound: true }));
      await put(source, "site/icon.svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"/>");
      await put(source, "site/remodel.svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"/>");
      await put(source, fixture.core, gzipSync(wasm));
      await put(source, "assets/worker.js", `self.onmessage = async ({ data }) => {
        try {
          const url = new URL(data, self.location.href);
          const routed = typeof self.__semioRoutes === "function" && self.__semioRoutes(url);
          const response = await fetch(url);
          if (!response.ok || !response.body) throw Error("worker core request failed");
          const bytes = await new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
          const digest = Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), b => b.toString(16).padStart(2, "0")).join("");
          self.postMessage({ routed, bytes: bytes.byteLength, sha256: digest });
        } catch (error) { self.postMessage({ error: String(error) }); }
      };`);
      const manifest = await packStaticSite({ source, out: candidate, splitAboveBytes: split ? 1 : 10000, partBytes: 11 });
      const server = servePagesV1(candidate), page = await browser.newPage();
      try {
        const requests: string[] = [];
        page.on("request", request => requests.push(new URL(request.url()).pathname));
        await page.goto(server.url.href, { waitUntil: "load", timeout: 30000 });
        const url = new URL(fixture.core.split("/").map(encodeURIComponent).join("/"), server.url).href;
        const result = await page.evaluate(verifyAuthoredCoreRouteInPageV1, { url, split, gzip: true, bytes: wasm.length, sha256 });
        expect(result).toEqual({ bytes: wasm.length, sha256, split, contentType: "application/octet-stream" });
        expect(requests.some(path => path.startsWith("/semio-parts/"))).toBe(split);
        const must = (value: unknown, message: string) => { if (!value) throw new Error(message); };
        const steps = shellSteps({ base: server.url.href, must } as never);
        const notFound = steps.find((step: { id: string }) => step.id === "shell-not-found");
        expect(notFound).toBeDefined();
        const recovery = await notFound.run({ browser, authoredManifest: {} });
        expect(recovery.status).toBe(404);
        expect(recovery.destinations).toEqual([new URL("/", server.url).href]);
        if (split) {
          await page.evaluate(async () => { for (const key of await caches.keys()) await caches.delete(key); });
          let partRequests = 0;
          await page.context().route(url => url.pathname.startsWith("/semio-parts/"), route => { partRequests++; return route.continue(); });
          const workerResult = await page.evaluate((coreUrl) => new Promise((resolve, reject) => {
            const worker = new Worker("/assets/worker.js", { type: "module" });
            const timer = setTimeout(() => { worker.terminate(); reject(Error("worker route timed out")); }, 15000);
            worker.onerror = event => { clearTimeout(timer); worker.terminate(); reject(Error(event.message)); };
            worker.onmessage = event => { clearTimeout(timer); worker.terminate(); resolve(event.data); };
            worker.postMessage(coreUrl);
          }), url);
          expect(workerResult).toEqual({ routed: true, bytes: wasm.length, sha256 });
          expect(partRequests).toBeGreaterThan(0);
          await page.context().unrouteAll();
          for (const [mode, locale] of [["500", "en-US"], ["corrupt", "de-DE"]] as const) {
            const recovered = await runLocalRecoveryV1({ browser, base: server.url.href, manifest, mode, locale, timeout: 30000 });
            expect(recovered.target.kind).toBe("split");
            expect(recovered.hits).toBeGreaterThan(0);
            expect(recovered.recovered).toBe(true);
          }
        }
      } finally { await page.close(); await server.stop(true); }
    }
  } finally { await browser.close(); await rm(root, { recursive: true, force: true }); }
}, 60000);

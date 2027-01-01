/** 🧭️ Exercises the active Pages startup in each installed browser engine. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {browserHome} from "./browser-home.ts";
import {args, repo} from "./site-context.ts";
import {missingBrowserExecutable, startupMode, workerSupportsStartup} from "./startup-matrix-policy.ts";
import {probeStartupWorker} from "./worker-jspi.ts";
import workerFixture from "./startup-matrix-policy.json";
import {readFirstVisitFrame} from "./first-visit-frame.ts";
import {until} from "./lib.ts";
import {observeEnergyRequests} from "./engine-request-observer.ts";

const [folder, ...selection] = process.argv.slice(2);
assert.ok(folder, "Expected the installed Pages directory");
const engines = ["chromium", "firefox", "webkit"] as const;
assert.ok(selection.every(name => engines.some(engine => engine === name)), "Unknown browser engine");
const playwright = await loadPlaywrightV1(repo);
const {server, url} = await serveStaticSite(resolve(folder));
let tested = 0;
try {
  for (const name of engines.filter(name => selection.length === 0 || selection.includes(name))) {
    const engine = playwright[name];
    const requests = observeEnergyRequests(server);
    const home = browserHome(name, resolve(import.meta.dirname, "..", "🗑️generated"));
    let browser;
    try {
      browser = await engine.launch({headless: true, ...(name === "chromium" ? {args} : {}), ...(home ? {env: home.env} : {})});
    } catch (error) {
      requests.close();
      await home?.close();
      if (selection.length === 0 && missingBrowserExecutable(error)) {console.log(`SKIP ${name} has no installed binary`); continue;}
      throw error;
    }
    tested++;
    try {
      const page = await browser.newPage({locale: "de-DE", viewport: {width: 1440, height: 900}});
      const errors: string[] = [];
      page.on("pageerror", (error: Error) => errors.push(error.message));
      const started = performance.now();
      await page.goto(`${url}?plugin=energy`, {waitUntil: "domcontentloaded"});
      const capabilities = await page.evaluate(() => {
        const wasm = globalThis.WebAssembly as typeof WebAssembly & {Suspending?: unknown; promising?: unknown};
        let decompression = false;
        try { new DecompressionStream("gzip"); decompression = true; } catch {}
        return {wasm: typeof wasm?.instantiate === "function", suspending: typeof wasm?.Suspending === "function", promising: typeof wasm?.promising === "function", workers: typeof globalThis.Worker === "function", decompression};
      });
      if (startupMode(selection.length > 0, capabilities) === "mount") {
        assert.ok(Object.values(capabilities).every(Boolean), `${name} cannot mount Energy: ${JSON.stringify(capabilities)}`);
        try {
          await page.locator("html[data-semio-os-ready]").waitFor({state: "attached", timeout: 45_000});
        } catch (error) {
          const status = await page.locator("body").innerText({timeout: 1000}).catch(() => "");
          console.error(`[startup ${name}] ${status.replace(/\s+/gu, " ").slice(0, 400)}`, { requests: requests.paths.length, errors });
          throw error;
        }
        const worker = await page.evaluate(probeStartupWorker, {timeoutMs: 10_000, ...workerFixture.deflate});
        assert.ok(workerSupportsStartup(worker), `${name} module worker lacks JSPI or raw Deflate: ${JSON.stringify(worker)}`);
        const viewport = page.locator('[data-surface-id*="energy.model.3d"]').first();
        await viewport.waitFor({state: "attached", timeout: 15_000});
        const frame = await until(() => viewport.evaluate(readFirstVisitFrame, undefined, {timeout: 1000}).catch(() => null), 90_000, 200);
        assert.ok(frame, `${name} did not render the actor-generated example geometry`);
        console.log(`PASS ${name} ${browser.version()} mounted the Energy model and rendered example geometry in ${Math.round(performance.now() - started)} ms from navigation`);
      } else {
        await page.getByRole("alert").filter({hasText: /Browser/u}).waitFor({timeout: 10_000});
        assert.equal(await page.locator("html").getAttribute("lang"), "de");
        assert.deepEqual(requests.paths, []);
        console.log(`PASS ${name} ${browser.version()} showed the German browser requirement before fetching the engine ${JSON.stringify(capabilities)}`);
      }
      assert.deepEqual(errors, [], `${name} page errors`);
    } finally {
      try { await browser.close(); } finally { requests.close(); await home?.close(); }
    }
  }
  assert.ok(tested, "No selected browser engines are installed");
} finally {
  await new Promise<void>(done => server.close(() => done()));
}

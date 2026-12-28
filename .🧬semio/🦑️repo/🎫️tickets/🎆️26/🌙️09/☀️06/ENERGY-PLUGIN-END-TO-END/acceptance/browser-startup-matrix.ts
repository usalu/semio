/** 🧭️ Exercises the active Pages startup in each installed browser engine. */
import {strict as assert} from "node:assert";
import {existsSync} from "node:fs";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {browserHome} from "./browser-home.ts";
import {args, repo} from "./site-context.ts";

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
    if (!existsSync(engine.executablePath())) {
      assert.equal(selection.length, 0, `${name} was explicitly required but its binary is missing`);
      console.log(`SKIP ${name} has no installed binary`);
      continue;
    }
    tested++;
    const home = browserHome(name, resolve(import.meta.dirname, "..", "🗑️generated"));
    const browser = await engine.launch({headless: true, ...(name === "chromium" ? {args} : {}), ...(home ? {env: home.env} : {})}).catch((error: unknown) => {
      home?.close();
      throw error;
    });
    try {
      const page = await browser.newPage({locale: "de-DE", viewport: {width: 1440, height: 900}});
      const errors: string[] = [], engineRequests: string[] = [];
      page.on("pageerror", (error: Error) => errors.push(error.message));
      page.on("request", request => {
        const path = decodeURIComponent(new URL(request.url()).pathname);
        if (path.includes("/🔋️energy/") && path.endsWith(".core.wasm.gz.bin")) engineRequests.push(path);
      });
      await page.goto(`${url}?plugin=energy`, {waitUntil: "domcontentloaded"});
      const capabilities = await page.evaluate(() => {
        const wasm = globalThis.WebAssembly as typeof WebAssembly & {Suspending?: unknown; promising?: unknown};
        return {wasm: typeof wasm?.instantiate === "function", suspending: typeof wasm?.Suspending === "function", promising: typeof wasm?.promising === "function", workers: typeof globalThis.Worker === "function", decompression: typeof globalThis.DecompressionStream === "function"};
      });
      if (Object.values(capabilities).every(Boolean)) {
        await page.locator("html[data-semio-os-ready]").waitFor({state: "attached", timeout: 45_000});
        await page.locator('[data-surface-id*="energy.model.3d"]').first().waitFor({state: "attached", timeout: 15_000});
        console.log(`PASS ${name} ${browser.version()} mounted the Energy model`);
      } else {
        await page.getByRole("alert").filter({hasText: /Browser/u}).waitFor({timeout: 10_000});
        assert.equal(await page.locator("html").getAttribute("lang"), "de");
        assert.deepEqual(engineRequests, []);
        console.log(`PASS ${name} ${browser.version()} showed the German browser requirement before fetching the engine ${JSON.stringify(capabilities)}`);
      }
      assert.deepEqual(errors, [], `${name} page errors`);
    } finally {
      try { await browser.close(); } finally { home?.close(); }
    }
  }
  assert.ok(tested, "No selected browser engines are installed");
} finally {
  await new Promise<void>(done => server.close(() => done()));
}

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, realpathSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const [site, expectedSource, expectedWasm, built2d, built3d, ...nativeResults] = process.argv.slice(2);
if (process.argv.includes("--help")) {
  console.log("Usage: mount-smoke.mjs STAGE EXPECTED_COMPONENT_SOURCE_DIGEST EXPECTED_COMPONENT_SHA256 BUILD_2D BUILD_3D [NATIVE_RESULT_2D NATIVE_RESULT_3D]");
  process.exit(0);
}
assert.ok(site && built2d && built3d && /^[0-9a-f]{64}$/.test(expectedSource ?? "") && /^[0-9a-f]{64}$/.test(expectedWasm ?? ""),
  "A staged site, independently accepted component digests and managed browser output roots are required.");
assert.ok(nativeResults.length === 0 || nativeResults.length === 2, "Supply both native browser release results.");
const root = realpathSync(site);
const verification = spawnSync("repo", ["tools", "exec", "--light", "python", "--", join(here, "verify.py"), root, expectedSource, expectedWasm, realpathSync(built2d), realpathSync(built3d), ...nativeResults.map(path => realpathSync(path))], {
  stdio: "inherit",
  env: { ...process.env, PYTHONDONTWRITEBYTECODE: "1" },
});
if (verification.error) throw verification.error;
if (verification.status !== 0) process.exit(verification.status ?? 1);

const { chromium } = createRequire(resolve("package.json"))("playwright");
const output = join(here, "..", "🗑️generated");
mkdirSync(output, { recursive: true });

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    if (request.method !== "GET" && request.method !== "HEAD") {
      return new Response(null, { status: 405 });
    }
    try {
      const path = decodeURIComponent(new URL(request.url).pathname);
      const requested = join(root, path);
      const resolved = realpathSync(statSync(requested).isDirectory() ? join(requested, "index.html") : requested);
      const within = relative(root, resolved);
      if (isAbsolute(within) || within.split(/[\\/]/)[0] === "..") {
        return new Response(null, { status: 404 });
      }
      const file = Bun.file(resolved);
      return request.method === "HEAD"
        ? new Response(null, { headers: { "content-type": file.type, "content-length": String(file.size) } })
        : new Response(file);
    } catch {
      return new Response(null, { status: 404 });
    }
  },
});

let browser;
try {
  browser = await chromium.launch({
    ...(process.env.NEST_BROWSER_CHANNEL ? { channel: process.env.NEST_BROWSER_CHANNEL } : {}),
    headless: true,
  });
  for (const [dimension, inventory] of [["2d", "stock"], ["3d", "containers"]]) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    const wasm = new Set();
    const failures = [];
    const origin = server.url.origin;
    const nestModule = new URL("/🔌️plugin-modules/🪺️nest/", origin).pathname;
    page.on("pageerror", (error) => failures.push(error.message));
    page.on("requestfailed", (request) => {
      if (new URL(request.url()).origin === origin) failures.push(request.url() + " " + request.failure()?.errorText);
    });
    page.on("response", (response) => {
      const address = new URL(response.url());
      if (address.origin !== origin) return;
      if (response.status() >= 400) failures.push(response.status() + " " + address.pathname);
      if (address.pathname.startsWith(nestModule) && address.pathname.endsWith(".wasm.gz.bin") && response.ok()) wasm.add(address.pathname);
    });
    try {
      const response = await page.goto(new URL(dimension + "/", server.url).href, { waitUntil: "domcontentloaded" });
      assert.ok(response?.ok(), "Nest route did not return HTTP success");
      assert.match(await page.title(), new RegExp("Nest " + dimension, "i"));
      const tab = (name) => page.locator('[data-slot="mode-dock-tab"][data-window-id="nest' + dimension + "-" + name + '"]').first();
      await tab("layout").waitFor({ state: "visible", timeout: 90000 });
      for (const window of [inventory, "parts", "layout"]) {
        await tab(window).click();
        await page.locator('[data-slot="mode-dock-tab"][data-window-id="nest' + dimension + "-" + window + '"][data-active="true"]').first()
          .waitFor({ state: "visible", timeout: 30000 });
      }
      await page.locator("canvas:visible").first().waitFor({ state: "visible", timeout: 30000 });
      assert.ok(wasm.size > 0, "Nest " + dimension + " did not load a published WebAssembly core");
      assert.deepEqual(failures, [], "Mounted Nest route reported errors");
      await page.screenshot({ path: join(output, "nest-" + dimension + "-mounted.png") });
      console.log("Mounted Nest " + dimension + " with working inventory, Parts and Layout tabs.");
    } finally {
      await context.close();
    }
  }
} finally {
  await browser?.close();
  server.stop(true);
}

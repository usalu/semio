/** 🌍️ Opens the published Layout editor on a static host without cross-origin isolation headers. */
import assert from "node:assert/strict";
import { pagesRouteFixture } from "./pages-route-fixture.mjs";
import { createHash } from "node:crypto";
import { open, readFile, stat } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const [destination, browserName = "chromium", mode, hold] = process.argv.slice(2);
assert.ok(destination, "Pass a site or release build directory");
assert.ok(mode === undefined || mode === "--candidate" || mode === "--staged");
assert.ok(hold === undefined || ((mode === "--candidate" || mode === "--staged") && hold === "--serve"));
assert.ok(["chromium", "firefox", "webkit"].includes(browserName), `Unsupported browser ${browserName}`);
const site = resolve(destination);
if (mode !== "--staged") {
  const { files } = JSON.parse(await readFile(join(site, ".semio-site.json"), "utf8"));
  const paths = new Set(files.map(({ path }) => path));
  assert.equal(paths.size, files.length);
  for (const path of [".nojekyll", "index.html", "404.html", "site/icon.svg", "site/layout.svg"]) assert.ok(paths.has(path), path);
  if (mode === undefined) assert.equal((await readFile(join(site, "CNAME"), "utf8")).trim(), "layout.semio-tech.com");
  let totalBytes = 0;
  let largestFile = { path: "", bytes: 0 };
  for (const { path, bytes, sha256 } of files) {
    totalBytes += bytes;
    if (bytes > largestFile.bytes) largestFile = { path, bytes };
    assert.ok(bytes < 100 * 1024 * 1024, `GitHub file size limit: ${path}`);
    const file = join(site, path);
    assert.ok(file.length <= 256, path);
    assert.equal((await stat(file)).size, bytes, path);
    const hash = createHash("sha256");
    const handle = await open(file);
    for await (const chunk of handle.createReadStream()) hash.update(chunk);
    assert.equal(hash.digest("hex"), sha256, path);
  }
  console.log(JSON.stringify({ publishedFiles: files.length, totalBytes, largestFile }));
}

async function openLayout(page, origin, language) {
  if (process.env.SEMIO_PAGES_ATTACH_WITHOUT_CANVAS_PAINT === "1") {
    await page.addInitScript(() => {
      const context = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function(kind, ...args) {
        return kind === "2d" ? null : context.call(this, kind, ...args);
      };
    });
  }
  const errors = [];
  const warnings = [];
  const startupNetwork = [];
  const workers = [];
  const responses = [];
  const siteOrigin = new URL(origin).origin;
  await page.addInitScript(() => {
    const progress = [];
    window.addEventListener("semio:catalog-progress", event => {
      progress.push(event.detail);
      if (progress.length > 4) progress.shift();
    });
    Object.defineProperty(window, "semioPagesProofProgress", { value: progress });
  });
  page.on("worker", worker => workers.push(worker.url()));
  page.context().on("requestfailed", request => {
    startupNetwork.push({ path: new URL(request.url()).pathname, failure: request.failure()?.errorText });
  });
  page.context().on("response", response => {
    const url = new URL(response.url());
    if (url.origin === siteOrigin && /(?:wasm|plugin-modules|chunk|entry-)/u.test(url.pathname)) {
      startupNetwork.push({ path: url.pathname, status: response.status() });
    }
    if (url.origin !== siteOrigin || response.status() !== 200) return;
    const bytes = Number(response.headers()["content-length"]);
    if (Number.isSafeInteger(bytes) && bytes >= 0) responses.push({ path: url.pathname, bytes });
  });
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
    if (message.type() === "warning") warnings.push(message.text().slice(0, 500));
  });
  page.on("response", (response) => {
    if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
  });
  const started = performance.now();
  const isolated = process.env.SEMIO_PAGES_ROUTE_FIXTURE === "1";
  if (isolated) {
    page.on("pageerror", error => console.log("pages-proof: page error " + error.message.slice(0, 900)));
    page.on("console", message => {
      if (message.type() === "error" || message.type() === "warning") console.log("pages-proof: " + message.type() + " " + message.text().slice(0, 800));
    });
    page.context().on("requestfailed", request => {
      console.log("pages-proof: failed resource " + new URL(request.url()).pathname.slice(0, 300) + " " + request.failure()?.errorText);
    });
    for (const milliseconds of [10_000, 30_000, 60_000]) {
      setTimeout(() => {
        if (page.isClosed()) return;
        void page.evaluate(() => ({
          support: document.documentElement.getAttribute("data-semio-browser-support"),
          error: document.documentElement.getAttribute("data-semio-os-error-detail"),
          ready: document.documentElement.getAttribute("data-semio-os-ready"),
          status: [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => node.textContent?.trim().slice(0, 340)),
          resources: performance.getEntriesByType("resource").length,
        })).then(state => console.log("pages-proof: document state " + JSON.stringify(state))).catch(() => undefined);
      }, milliseconds).unref();
    }
  }
  const response = await page.goto(origin, { waitUntil: isolated ? "commit" : "domcontentloaded", timeout: isolated ? 20_000 : 90_000 });
  assert.ok(response?.ok(), "The site root responds successfully");
  assert.equal(await page.evaluate(() => crossOriginIsolated), false);
  const startupDetails = async () => {
    const state = await page.evaluate(() => ({
      detail: document.documentElement.getAttribute("data-semio-os-error-detail"),
      startup: document.body?.innerText.slice(0, 1200),
      catalogProgress: window.semioPagesProofProgress,
    })).catch(() => undefined);
    return JSON.stringify({ url: origin, ...state, errors, warnings: warnings.slice(-8), workers: workers.slice(-8), network: startupNetwork.slice(-20) });
  };
  try {
    await page.waitForFunction(() => {
      const root = document.documentElement;
      return root.dataset.semioOsReady === "layout" || root.querySelector("[data-semio-os-ready]") !== null || root.hasAttribute("data-semio-os-error");
    }, null, { timeout: isolated ? 80_000 : 180_000, polling: 150 });
  } catch (error) {
    throw new Error(await startupDetails(), { cause: error });
  }
  const html = page.locator("html");
  if (await html.getAttribute("data-semio-os-error") !== null) throw new Error(await startupDetails());
  assert.equal(await page.locator("html").getAttribute("lang"), language);
  const canvas = page.locator('[data-surface-id*="blueprint"] canvas:not([aria-hidden="true"]):visible').first();
  await canvas.waitFor({ timeout: 30_000 });
  const bounds = await canvas.boundingBox();
  assert.ok(bounds && bounds.width > 100 && bounds.height > 100, "The page canvas is visible");
  assert.deepEqual(errors, []);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), page.viewportSize().width);
  const resources = await page.evaluate(() => {
    const entries = performance.getEntriesByType("resource");
    return { count: entries.length, bytes: entries.reduce((sum, entry) => sum + entry.encodedBodySize, 0) };
  });
  const surface = process.env.SEMIO_PAGES_ATTACH_WITHOUT_CANVAS_PAINT === "1" ? "unpainted canvas" : "canvas";
  console.log(`Layout booted in ${browserName} in ${Math.round(performance.now() - started)} ms in ${language} with a ${Math.round(bounds.width)}×${Math.round(bounds.height)} ${surface} after ${resources.count} page-timing requests and ${resources.bytes} response bytes`);
  console.log(JSON.stringify({ language, contextResponses: responses.length, advertisedBodyBytes: responses.reduce((sum, row) => sum + row.bytes, 0), largestResponses: responses.toSorted((a, b) => b.bytes - a.bytes).slice(0, 5) }));
}

process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const playwright = await import("playwright");
const softwareControl = process.env.SEMIO_PAGES_SOFTWARE_CANVAS_CONTROL === "1";
const browser = await playwright[browserName].launch({
  headless: true,
  ...(browserName === "chromium" && process.env.SEMIO_PAGES_CHROMIUM_SHELL !== "1" ? { channel: "chromium" } : {}),
  ...(browserName === "chromium" && process.env.SEMIO_PAGES_LAYOUT_PANEL_WIRING === "1" ? { args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--disable-accelerated-2d-canvas", "--disable-oop-rasterization"] } : {}),
});

async function exerciseSite(root, query = "") {
  const fixture = process.env.SEMIO_PAGES_ROUTE_FIXTURE === "1" ? await pagesRouteFixture(root) : undefined;
  const host = fixture ?? await serveStaticSite(root);
  const url = host.origin + query;
  console.log(`Checking ${browserName} boot at ${url}`);
  try {
    const desktop = await browser.newPage({ viewport: { width: 1440, height: 1000 }, locale: "en-US" });
    if (fixture) {
      desktop.on("console", message => {
        if (message.text().startsWith("pages-proof:")) console.log(message.text());
      });
      await desktop.goto("data:text/html,<main>Layout browser fixture</main>", { waitUntil: "domcontentloaded", timeout: 10_000 });
      assert.equal(await desktop.locator("main").textContent(), "Layout browser fixture");
      console.log(browserName + " rendered the no-network control page");
      if (process.env.SEMIO_PAGES_LAYOUT_PANEL_WIRING === "1" || softwareControl) {
        await desktop.locator("main").evaluate((main, software) => {
          console.log("pages-proof: control Canvas2D context requested");
          const canvas = document.createElement("canvas");
          main.append(canvas);
          const context = software ? canvas.getContext("2d", { willReadFrequently: true, alpha: false }) : canvas.getContext("2d");
          console.log("pages-proof: control Canvas2D context received " + Boolean(context));
          context.fillStyle = "#123456";
          context.fillRect(0, 0, 3, 3);
          console.log("pages-proof: control Canvas2D fill returned");
          if (context.getImageData(1, 1, 1, 1).data.join(",") !== "18,52,86,255") throw Error("Canvas2D control pixels differed");
        }, softwareControl, { timeout: 10_000 });
        console.log(browserName + " drew and read back pixels from the Canvas2D control");
      }
      if (browserName === "chromium" && process.env.SEMIO_PAGES_LAYOUT_LEASE_WIRING === "1") {
        const debuggerSession = await desktop.context().newCDPSession(desktop);
        const modules = new Map();
        debuggerSession.on("Debugger.scriptParsed", event => modules.set(event.scriptId, event.url));
        debuggerSession.on("Debugger.paused", event => {
          if (event.reason === "other" || String(event.data?.description ?? "").includes("flatMap")) {
            const locations = event.callFrames.slice(0, 12).map(frame => ({
              name: frame.functionName,
              url: modules.get(frame.location.scriptId),
              line: frame.location.lineNumber,
              column: frame.location.columnNumber,
            }));
            console.log("pages-proof: boot stack " + JSON.stringify({ reason: event.reason, detail: event.data?.description, locations }));
          }
          void debuggerSession.send("Debugger.resume").catch(() => undefined);
        });
        await debuggerSession.send("Debugger.enable");
        await debuggerSession.send("Debugger.setPauseOnExceptions", { state: "all" });
        if (process.env.SEMIO_PAGES_LAYOUT_PANEL_WIRING === "1") {
          setTimeout(() => {
            if (!desktop.isClosed()) void debuggerSession.send("Debugger.pause").catch(() => undefined);
          }, 20_000).unref();
        }
      }
      await desktop.addInitScript(software => {
        const detail = "data-semio-os-error-detail";
        const failure = "data-semio-os-error";
        new MutationObserver(records => {
          for (const record of records) {
            console.log("pages-proof: boot attribute " + JSON.stringify({
              name: record.attributeName, previous: record.oldValue,
              value: record.target.getAttribute(record.attributeName),
              detail: record.target.getAttribute(detail),
            }).slice(0, 1100));
          }
        }).observe(document, { subtree: true, attributes: true, attributeOldValue: true, attributeFilter: [detail, failure] });
        window.addEventListener("unhandledrejection", event => console.log("pages-proof: unhandled rejection " + String(event.reason?.stack ?? event.reason).slice(0, 900)));
        const getContext = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (kind, ...args) {
          if (kind === "webgl2" || kind === "2d") console.log("pages-proof: " + kind + " context started");
          const result = software && kind === "2d" ? getContext.call(this, kind, { ...args[0], willReadFrequently: true }) : getContext.call(this, kind, ...args);
          if (kind === "webgl2" || kind === "2d") console.log("pages-proof: " + kind + " context returned " + Boolean(result));
          return result;
        };
        window.Worker = new Proxy(window.Worker, {
          construct(target, args, receiver) {
            console.log("pages-proof: worker constructor started");
            try { return Reflect.construct(target, args, receiver); }
            finally { console.log("pages-proof: worker constructor returned"); }
          },
        });
        document.addEventListener("DOMContentLoaded", () => console.log("pages-proof: document content loaded"));
      }, softwareControl);
      await fixture.attach(desktop);
    }
    await openLayout(desktop, url, "en");
    await desktop.close();
    const mobile = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "de-CH", hasTouch: true, ...(browserName === "firefox" ? {} : { isMobile: true }) });
    await fixture?.attach(mobile);
    await openLayout(mobile, url, "de");
    await mobile.close();
    if (hold === "--serve") {
      await browser.close();
      console.log(`Staged Layout URL ${url}`);
      await new Promise((finish) => {
        const close = () => {
          process.off("SIGINT", close);
          process.off("SIGTERM", close);
          finish();
        };
        process.once("SIGINT", close);
        process.once("SIGTERM", close);
      });
    }
  } finally {
    if ("server" in host) {
      host.server.closeAllConnections();
      await new Promise((closed) => host.server.close(closed));
    }
  }
}

try {
  if (mode === "--staged") {
    const workspace = process.cwd();
    const dev = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
    const { loadDevContribution, resolveDevContributionFile } = await import(join(dev, "🧩️contribution/📥️loading/🟦️.ts"));
    const { packSiteV1, publishSiteV1 } = await import(join(dev, "🌐️site/📤️publication/🟦️.ts"));
    const contribution = loadDevContribution(workspace, { devContribution: "✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json" });
    const siteFile = resolveDevContributionFile(workspace, contribution.site, contribution.ownerRoot);
    const report = await publishSiteV1({
      buildOutput: site,
      assetRoot: workspace,
      site: JSON.parse(await readFile(siteFile, "utf8")),
      siteRoot: dirname(siteFile),
      destination: resolve(workspace, "../layout.semio-tech.com"),
      dryRun: true,
      pack: async (folder, signal) => {
        const files = await packSiteV1(folder, signal);
        await exerciseSite(folder, "/?plugin=layout&example=demo");
        return files;
      },
    });
    console.log(`Validated staging and dry-run packaging for ${report.files.length} files`);
  } else {
    await exerciseSite(site);
  }
} finally {
  if (browser.isConnected()) await browser.close();
}

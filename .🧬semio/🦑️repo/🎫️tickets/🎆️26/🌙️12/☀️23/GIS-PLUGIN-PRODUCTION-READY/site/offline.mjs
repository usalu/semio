/** 🛟 Checks that a visited editor can reopen an imported document with browser networking disabled. */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";
import { assertMarkdownDemand } from "./tests/markdown-demand.mjs";
import { serverReady } from "./tests/server-ready.mjs";

const [folder, selection, out, online = "18", family = "chromium", port = "7325", outage = "network"] = process.argv.slice(2);
const routes = selection === "both" ? ["map", "terrain"] : [selection];
const firstPort = Number(port);
if (!folder || !out || !routes.every(route => ["map", "terrain"].includes(route)) || !Number.isInteger(firstPort) || firstPort <= 0 || firstPort + routes.length - 1 > 65535 || !["network", "origin", "disconnect"].includes(outage)) {
  throw new Error("Usage: offline.mjs <assembled folder> <map|terrain|both> <output folder> [<seconds online>] [chromium|firefox|webkit] [<port>] [network|origin|disconnect]");
}
const here = dirname(fileURLToPath(import.meta.url));
mkdirSync(out, { recursive: true });
for (const [index, route] of routes.entries()) {
  const routePort = String(firstPort + index);
  const firefoxHome = family === "firefox" && process.platform === "darwin"
    ? mkdtempSync(join(resolve(out), "firefox-state-")) : undefined;
  const unavailable = outage !== "network" ? join(mkdtempSync(join(resolve(out), "origin-")), "unavailable") : undefined;
  const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", join(here, "serve.py"), folder, routePort, unavailable ?? "", "--ready"], { stdio: ["ignore", "pipe", "pipe"] });

  let browser;
  try {
    await serverReady(server);
    browser = await launchBrowser(family, firefoxHome);
    const { context } = browser;
    const page = context.pages()[0] ?? await context.newPage();
    const failures = [];
    page.on("pageerror", ({ message }) => failures.push(message));
    page.on("requestfailed", (request) => failures.push(`${request.failure()?.errorText} ${request.url()}`));
    const ready = () => document.body.innerText.includes("semio · gis ·")
      && document.body.innerText.includes("Inspection")
      && document.querySelector("canvas") !== null && document.querySelector("[data-editor-cover]") === null
      && !/editor stopped|Loading semio|can’t be reached/.test(document.body.innerText);
    const oneDocument = async () => {
      await page.getByRole("menubar", { name: "Menu bar" }).getByRole("menuitem", { name: "File", exact: true }).click();
      await page.getByRole("menuitem", { name: /^Documents in this browser/ }).click();
      const library = page.locator("[data-semio-document-library]");
      await library.getByRole("heading", { name: "Documents in this browser" }).waitFor();
      await page.waitForFunction(() => document.querySelectorAll("[data-semio-document-library] [data-semio-document-id]").length === 1, null, { timeout: 20000 });
      const active = library.locator("[data-semio-document-id]:has(button[aria-current=true])");
      const count = await active.count();
      if (count !== 1) throw new Error(`Expected one active saved document, found ${count}`);
      const id = await active.getAttribute("data-semio-document-id");
      if (!id) throw new Error("The active document has no identity");
      await library.getByRole("button", { name: "Back to the document" }).click();
      await library.waitFor({ state: "hidden" });
      return id;
    };
    const selectedCount = async (expected) => {
      const canvas = page.locator("canvas[role=application]:visible");
      await canvas.focus();
      if (!await canvas.evaluate((node) => document.activeElement === node)) throw new Error("Map canvas did not receive focus");
      await page.keyboard.press("ControlOrMeta+a");
      const result = await page.waitForFunction((wanted) => {
        const texts = [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent);
        for (const text of texts) { const match = text.match(/(?:^|\D)(\d+) features selected\b/); if (match && (wanted === null || Number(match[1]) === wanted)) return Number(match[1]); }
        return false;
      }, expected ?? null, { timeout: 15000 });
      return result.jsonValue();
    };
    const expectTerrainGrid = async () => {
      const inspection = page.getByRole("button", { name: "Inspection", exact: true });
      if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
      await page.getByText("129 × 129", { exact: true }).filter({ visible: true }).first().waitFor({ timeout: 20000 });
    };
    const coldStart = performance.now();
    await page.goto(`http://localhost:${routePort}/${route}/`);
    await page.waitForFunction(ready, undefined, { timeout: 45000 });
    const coldMilliseconds = Math.round(performance.now() - coldStart);
    const initialCount = route === "map" ? await selectedCount() : null;
    await page.evaluate(readFileSync(join(here, "page", route === "map" ? "drop.js" : "asc.js"), "utf8"));
    if (route === "map") await selectedCount(initialCount + 3);
    else await expectTerrainGrid();
    await page.getByText("Saved in this browser", { exact: false }).first().waitFor({ timeout: 30000 });
    const documentId = await oneDocument();
    const checkStdio = process.env.SEMIO_VERIFY_STDIO === "1";
    const modules = checkStdio ? ["🌍️gis", "🗄️stdio"] : ["🌍️gis"];
    const verified = await page.waitForFunction(async (names) => {
      const cache = await caches.open("semio-gis-offline");
      const paths = (await cache.keys()).map(({ url }) => decodeURIComponent(new URL(url).pathname));
      const required = names.every((name) => {
        const prefix = `/🔌️plugin-modules/${name}/`;
        const files = paths.filter(path => path.startsWith(prefix));
        return paths.includes(prefix + "🔣️.json") && paths.includes(prefix + "🌉️bridge.js")
          && paths.includes(prefix + "🟨️.js")
          && [".core.wasm.gz.bin", ".core2.wasm.gz.bin", ".core3.wasm.gz.bin"]
            .every(suffix => files.some(path => path.endsWith(suffix)));
      });
      return required && paths.length;
    }, modules, { polling: 250, timeout: Number(online) * 1000 });
    console.log(family, route, "cached", await verified.jsonValue(), "assets for", modules.join(", "));
    if (unavailable) writeFileSync(unavailable, outage);
    else await context.setOffline(true);
    const offlineStart = performance.now();
    await page.reload({ waitUntil: "domcontentloaded" });
    try {
      await page.waitForFunction(ready, undefined, { timeout: 45000 });
      if (await oneDocument() !== documentId) throw new Error("Offline reopen changed the saved document identity");
      if (route === "map") await selectedCount(initialCount + 3);
      else await expectTerrainGrid();
    } catch (error) {
      const probe = await page.evaluate(async () => {
        const cache = await caches.open("semio-gis-offline");
        const descriptor = (await cache.keys()).find((request) => decodeURIComponent(request.url).endsWith("/🌍️gis/🔣️.json"));
        const result = await Promise.all(["HEAD", "GET"].map((method) => fetch(descriptor.url, { method, cache: "no-store", signal: AbortSignal.timeout(3500) }).then((response) => response.status, (error) => String(error))));
        return { controlled: !!navigator.serviceWorker.controller, result };
      }).catch(String);
      console.error(family, route, probe, (await page.locator("body").innerText({ timeout: 5000 })).slice(0, 2500), failures.slice(-16));
      throw error;
    }
    const offlineMilliseconds = Math.round(performance.now() - offlineStart);
    if (checkStdio) await assertMarkdownDemand(page, family + " " + route + " offline");
    await page.screenshot({ path: join(out, `${family}-${route}.jpg`), quality: 60 });
    console.log(family, route, "reopened after", outage, "failure", { coldMilliseconds, offlineMilliseconds });
  } finally {
    server.kill();
    await browser?.close();
    if (unavailable) rmSync(dirname(unavailable), { recursive: true, force: true });
  }
}

/** 🛟 Checks that a visited editor can reopen an imported document with browser networking disabled. */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";

const [folder, selection, out, online = "18", family = "chromium", port = "7325", outage = "network"] = process.argv.slice(2);
const routes = selection === "both" ? ["map", "terrain"] : [selection];
const firstPort = Number(port);
if (!folder || !out || !routes.every(route => ["map", "terrain"].includes(route)) || !Number.isInteger(firstPort) || firstPort <= 0 || firstPort + routes.length - 1 > 65535 || !["network", "origin", "disconnect"].includes(outage)) {
  throw new Error("Usage: offline.mjs <assembled folder> <map|terrain|both> <output folder> [<seconds online>] [chromium|firefox|webkit] [<port>] [network|origin|disconnect]");
}
const here = dirname(fileURLToPath(import.meta.url));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
mkdirSync(out, { recursive: true });
for (const [index, route] of routes.entries()) {
  const routePort = String(firstPort + index);
  const firefoxHome = family === "firefox" && process.platform === "darwin"
    ? mkdtempSync(join(resolve(out), "firefox-state-")) : undefined;
  const unavailable = outage !== "network" ? join(mkdtempSync(join(resolve(out), "origin-")), "unavailable") : undefined;
  const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", join(here, "serve.py"), folder, routePort, ...(unavailable ? [unavailable] : [])], { stdio: "ignore" });

  let browser;
  try {
    for (let attempt = 0; attempt < 120 && !(await fetch(`http://localhost:${routePort}/`).then((reply) => reply.ok, () => false)); attempt++) await wait(250);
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
      const active = await library.locator("[data-semio-document-id] button[aria-current=true]").count();
      if (active !== 1) throw new Error(`Expected one active saved document, found ${active}`);
      await library.getByRole("button", { name: "Back to the document" }).click();
      await library.waitFor({ state: "hidden" });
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
    const coldStart = performance.now();
    await page.goto(`http://localhost:${routePort}/${route}/`);
    await page.waitForFunction(ready, undefined, { timeout: 45000 });
    const coldMilliseconds = Math.round(performance.now() - coldStart);
    const initialCount = route === "map" ? await selectedCount() : null;
    await page.evaluate(readFileSync(join(here, "page", route === "map" ? "drop.js" : "asc.js"), "utf8"));
    if (route === "map") await selectedCount(initialCount + 3);
    else await page.getByText(/129 × 129/).first().waitFor({ timeout: 20000 });
    await page.getByText("Saved in this browser", { exact: false }).first().waitFor({ timeout: 30000 });
    await oneDocument();
    const modules = process.env.SEMIO_VERIFY_STDIO === "1" ? ["🌍️gis", "🗄️stdio"] : ["🌍️gis"];
    const verified = await page.waitForFunction(async (names) => {
      const cache = await caches.open("semio-gis-offline");
      const paths = (await cache.keys()).map(({ url }) => decodeURIComponent(new URL(url).pathname));
      const required = names.every((name) => {
        const prefix = `/🔌️plugin-modules/${name}/`;
        return paths.includes(prefix + "🔣️.json")
          && paths.some((path) => path.startsWith(prefix) && path.endsWith(".core.wasm.gz.bin"));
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
      await oneDocument();
      if (route === "map") await selectedCount(initialCount + 3);
      else await page.getByText(/129 × 129/).first().waitFor({ timeout: 15000 });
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
    await page.screenshot({ path: join(out, `${family}-${route}.jpg`), quality: 60 });
    console.log(family, route, "reopened after", outage, "failure", { coldMilliseconds, offlineMilliseconds });
  } finally {
    server.kill();
    await browser?.close();
    if (unavailable) rmSync(dirname(unavailable), { recursive: true, force: true });
  }
}

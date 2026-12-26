/** 🛟 Checks that a visited editor can reopen an imported document with browser networking disabled. */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";

const [folder, route, out, online = "18", family = "chromium", port = "7325", outage = "network"] = process.argv.slice(2);
if (!folder || !out || !["map", "terrain"].includes(route) || !["network", "origin", "disconnect"].includes(outage)) {
  throw new Error("Usage: offline.mjs <assembled folder> <map|terrain> <output folder> [<seconds online>] [chromium|firefox|webkit] [<port>] [network|origin|disconnect]");
}
const here = dirname(fileURLToPath(import.meta.url));
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
mkdirSync(out, { recursive: true });
const firefoxHome = family === "firefox" && process.platform === "darwin"
  ? mkdtempSync(join(resolve(out), "firefox-state-")) : undefined;
const unavailable = outage !== "network" ? join(mkdtempSync(join(resolve(out), "origin-")), "unavailable") : undefined;
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", join(here, "serve.py"), folder, port, ...(unavailable ? [unavailable] : [])], { stdio: "ignore" });

let browser;
try {
  await wait(1000);
  browser = await launchBrowser(family, firefoxHome);
  const { context } = browser;
  const page = context.pages()[0] ?? await context.newPage();
  const failures = [];
  page.on("pageerror", ({ message }) => failures.push(message));
  page.on("requestfailed", (request) => failures.push(`${request.failure()?.errorText} ${request.url()}`));
  const ready = () => document.body.innerText.includes("semio · gis ·")
    && document.body.innerText.includes("Inspection")
    && !/editor stopped|Loading semio|can’t be reached/.test(document.body.innerText);
  await page.goto(`http://localhost:${port}/${route}/`);
  await page.waitForFunction(ready, undefined, { timeout: 45000 });
  await wait(Number(online) * 1000);
  await page.evaluate(readFileSync(join(here, "page", route === "map" ? "drop.js" : "asc.js"), "utf8"));
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 20000 });
  const onlineState = await page.evaluate(async () => {
    const requests = await (await caches.open("semio-gis-offline")).keys();
    return {
      cached: requests.length,
      engine: requests.some((request) => request.url.includes(".core.wasm.gz.bin")),
      gisManifest: requests.some((request) => decodeURIComponent(request.url).endsWith("/🌍️gis/🔣️.json")),
    };
  });
  console.log(family, route, "cached", JSON.stringify(onlineState));
  if (unavailable) writeFileSync(unavailable, outage);
  else await context.setOffline(true);
  await page.reload({ waitUntil: "domcontentloaded" });
  try {
    await page.waitForFunction(ready, undefined, { timeout: 45000 });
    await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 15000 });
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
  await page.screenshot({ path: join(out, `${family}-${route}.jpg`), quality: 60 });
  console.log(family, route, "reopened after", outage, "failure");
} finally {
  server.kill();
  await browser?.close();
  if (unavailable) rmSync(dirname(unavailable), { recursive: true, force: true });
}

import assert from "node:assert/strict";
import { webkit } from "playwright";
import { validateOfflineModuleV1 } from "./offline-module-oracle-dec30.mjs";

const origin = process.argv[2];
assert(origin);
const browser = await webkit.launch();
try {
  const context = await browser.newContext({ locale: "en" });
  const page = await context.newPage();
  page.on("pageerror", error => console.error("page error", error));
  page.on("requestfailed", request => console.error("request failed", request.url(), request.failure()?.errorText));
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.dataset.semioOffline === "ready" && navigator.serviceWorker.controller, undefined, { timeout: 90000 });
  const entry = await page.evaluate(async () => {
    const response = await fetch("semio-release.json");
    const release = await response.json();
    return release.files.find(file => file.path.includes("preview2-shim/clocks.js"));
  });
  assert(entry);
  const inspect = async () => page.evaluate(async ({ path, sha256 }) => {
    const url = new URL(path.split("/").map(encodeURIComponent).join("/"), location.href).href;
    const key = new URL("__semio/" + sha256, location.href);
    const store = await caches.open("semio-content-v2");
    async function responseFacts(response) {
      if (!response) return null;
      const bytes = await response.arrayBuffer();
      const digest = await crypto.subtle.digest("SHA-256", bytes);
      return { status: response.status, bytes: bytes.byteLength, sha256: [...new Uint8Array(digest)].map(byte => byte.toString(16).padStart(2, "0")).join(""), mime: response.headers.get("content-type"), url: response.url };
    }
    return {
      controlled: Boolean(navigator.serviceWorker.controller),
      cache: await responseFacts(await store.match(key)),
      fetch: await fetch(url).then(responseFacts, String),
      import: await import(url).then(() => true, String),
    };
  }, entry);
  await context.setOffline(true);
  const navigation = await page.reload({ waitUntil: "domcontentloaded" });
  assert.equal(navigation?.status(), 200, "Offline navigation must succeed");
  const result = await inspect();
  console.log(JSON.stringify({ entry, result }, null, 2));
  assert.equal(validateOfflineModuleV1(entry, result), true, "The controlled offline module must match the release and import successfully");
} finally {
  await browser.close();
}

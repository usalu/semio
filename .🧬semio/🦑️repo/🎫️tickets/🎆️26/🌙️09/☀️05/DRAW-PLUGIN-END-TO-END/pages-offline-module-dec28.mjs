import assert from "node:assert/strict";
import { webkit } from "playwright";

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
    const store = await caches.open("semio-content-v1");
    async function responseFacts(response) {
      if (!response) return null;
      return { bytes: (await response.arrayBuffer()).byteLength, mime: response.headers.get("content-type"), url: response.url };
    }
    return {
      controlled: Boolean(navigator.serviceWorker.controller),
      cache: await responseFacts(await store.match(key)),
      fetch: await fetch(url).then(responseFacts, String),
      import: await import(url).then(() => true, String),
    };
  }, entry);
  await context.setOffline(true);
  await page.reload({ waitUntil: "domcontentloaded" });
  console.log(JSON.stringify({ entry, result: await inspect() }, null, 2));
} finally {
  await browser.close();
}

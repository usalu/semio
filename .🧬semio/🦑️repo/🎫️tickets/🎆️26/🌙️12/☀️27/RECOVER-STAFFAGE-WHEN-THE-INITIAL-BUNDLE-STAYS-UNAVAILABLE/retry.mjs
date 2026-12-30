/** 🛟️ Exercises startup retry in real browsers with the production host transform. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { resolve } from "node:path";
import { chromium, webkit } from "playwright";
import { runnerImport } from "vite";

const config = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts");
const { module: { staffageReleaseHtml } } = await runnerImport(config, { configFile: false });
const html = staffageReleaseHtml(`<!doctype html>
<html><head><meta charset="UTF-8" /><title>Staffage</title>
<link rel="icon" href="./favicon.svg" />
<style>html:not([data-semio-styled]) body{visibility:hidden}</style>
<script type="module" src="/assets/entry.js"></script></head>
<body><div id="root">Loading</div></body></html>`);
const entry = `document.documentElement.dataset.semioStyled = "ready";
document.getElementById("root").innerHTML = "<main>Archive ready</main>";
window.dispatchEvent(new Event("staffage:archiveMounted"));`;
const recovery = "/__staffage_recovery-";
const address = "/models/people?theme=dark&language=de#/humans/walking-commuter";
const documents = [];
let missing = true;
const server = createServer((request, response) => {
  const { pathname, search } = new URL(request.url, "http://127.0.0.1");
  if (pathname === "/assets/entry.js") {
    response.writeHead(missing ? 404 : 200, { "Content-Type": "text/javascript", "Cache-Control": "no-store" }).end(missing ? "" : entry);
  } else if (pathname === "/manifest.webmanifest") {
    response.writeHead(200, { "Content-Type": "application/manifest+json" }).end('{"name":"Staffage"}');
  } else if (pathname === "/favicon.svg" || pathname === "/favicon.ico") {
    response.writeHead(404).end();
  } else {
    documents.push(pathname + search);
    response.writeHead(pathname.startsWith(recovery) ? 404 : 200, { "Content-Type": "text/html", "Cache-Control": "no-store" }).end(html);
  }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const origin = `http://127.0.0.1:${server.address().port}`;

async function scenario(browser, name, storageDenied) {
  documents.length = 0;
  missing = true;
  const locale = storageDenied ? "fr-FR" : "de-CH";
  const page = await browser.newPage({ locale, viewport: { width: 320, height: 760 } });
  page.setDefaultTimeout(7000);
  try {
    if (storageDenied) await page.addInitScript(() => { Storage.prototype.getItem = () => { throw new Error("storage denied"); }; });
    await page.goto(origin + address, { waitUntil: "commit" });
    const retry = page.getByRole("button", { name: storageDenied ? "Try again" : "Erneut versuchen", exact: true });
    await retry.waitFor();
    assert.equal(documents.length, storageDenied ? 1 : 2, JSON.stringify(documents));
    assert.equal(new URL(page.url()).pathname.startsWith(recovery), !storageDenied);
    const pageState = await page.locator("main").evaluate((root) => ({
      languages: [...root.querySelectorAll("section")].map((section) => section.lang),
      scrollWidth: document.documentElement.scrollWidth,
      focused: document.activeElement?.textContent,
    }));
    assert.deepEqual(pageState.languages, storageDenied ? ["en", "de"] : ["de"]);
    assert.equal(pageState.focused, await retry.textContent());
    assert(pageState.scrollWidth <= 320);
    missing = false;
    await page.keyboard.press("Enter");
    await page.getByRole("main").getByText("Archive ready").waitFor();
    assert.equal(page.url(), origin + address);
    assert.equal(documents.length, storageDenied ? 2 : 3, JSON.stringify(documents));
    if (!storageDenied) assert.notEqual(documents[1], documents[2]);
    console.log(JSON.stringify({ engine: name, storageDenied, navigations: documents.length, locale, addressRestored: true }));
  } finally {
    await page.close();
  }
}

try {
  for (const [name, engine, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await engine.launch({ headless: true, ...options });
    try {
      await scenario(browser, name, false);
      await scenario(browser, name, true);
    } finally {
      await browser.close();
    }
  }
} finally {
  server.close();
}

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { createServer } from "node:http";
import { mkdtemp, readFile } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import axe from "axe-core";
import { chromium, firefox, webkit } from "playwright";
import { cleanFirefoxHome } from "./clean-firefox-home.ts";

const [input, siteId, fixturePath, browserName = "chromium", ...options] = process.argv.slice(2);
assert(input && siteId && fixturePath && options.every(option => option === "--offline") && options.length <= 1);
const offline = options.includes("--offline");
const browsers = { chromium, firefox, webkit };
assert(Object.hasOwn(browsers, browserName), browserName);
const root = resolve(input);
const { guide } = await Bun.file(resolve(fixturePath)).json();
const manifest = await Bun.file(join(root, "semio-site.json")).json();
assert.equal(manifest.site, siteId);
const inventory = new Map<string, Uint8Array>();
for (const row of manifest.files.filter(row => row.path.startsWith("try/") || row.path === "service-worker-register.js" || row.path === "service-worker.js")) {
  const bytes = await readFile(join(root, row.path));
  assert.equal(bytes.length, row.bytes, row.path);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), row.sha256, row.path);
  inventory.set(row.path, bytes);
}
const types = { ".html":"text/html", ".js":"text/javascript", ".json":"application/json", ".css":"text/css", ".wasm":"application/wasm" };
const available = new Set<string>(manifest.files.map(row => row.path));
let reachable = true;
const server = createServer((request, response) => {
  if (!reachable) return void response.writeHead(503).end();
  const url = new URL(request.url!, "http://localhost");
  const path = decodeURIComponent(url.pathname.slice(1));
  const key = path.endsWith("/") ? path + "index.html" : path;
  const bytes = inventory.get(key);
  if (!available.has(key)) return void response.writeHead(404).end();
  response.writeHead(200, { "Content-Type": types[extname(key)] ?? "application/octet-stream", ...(bytes ? { "Content-Length": bytes.length } : {}) });
  if (bytes) response.end(bytes);
  else {
    const stream = createReadStream(join(root, key));
    stream.on("error", () => response.destroy());
    stream.pipe(response);
  }
});
await new Promise<void>((ready, reject) => {
  server.once("error", reject);
  server.listen(0, "127.0.0.1", ready);
});
let firefoxHome: string | undefined;
try {
  const endpoint = server.address();
  assert(endpoint && typeof endpoint !== "string");
  const origin = "http://127.0.0.1:" + endpoint.port;
  if (browserName === "firefox" && process.platform === "darwin") firefoxHome = await mkdtemp(join(import.meta.dirname, "🗑️generated", "firefox-home-"));
  const browser = await browsers[browserName].launch({ headless:true, ...(firefoxHome ? { env:{...process.env,CFFIXED_USER_HOME:firefoxHome} } : {}) });
  try {
    const page = await browser.newPage({ locale:"en-US", viewport:{ width:390, height:800 }, serviceWorkers:offline ? "allow" : "block" });
    const former = JSON.stringify({ schema:"jack.playground.draft/1", query:"RETURN 9", parameters:"{" });
    await page.addInitScript(draft => {
      if (!localStorage.getItem("jack.try.draft")) localStorage.setItem("jack.try.draft", draft);
    }, former);
    if (offline) {
      await page.goto(origin + "/try/");
      await page.waitForFunction(() => document.querySelector<HTMLButtonElement>("#run")?.disabled === false);
      console.log("Waiting for service worker control.");
      await page.waitForFunction(() => !!navigator.serviceWorker.controller);
      const entries = [...inventory.keys()].filter(name => name !== "service-worker.js");
      console.log("Waiting for the preview cache.");
      await page.waitForFunction(async names => (await Promise.all(names.map(name => caches.match("/" + name)))).every(Boolean), entries, {timeout:60_000}).catch(async error => {
        const missing = await page.evaluate(async names => (await Promise.all(names.map(async name => await caches.match("/" + name) ? null : name))).filter(Boolean), entries);
        throw new Error("Missing preview cache entries: " + missing.join(", "), {cause:error});
      });
      reachable = false;
      await page.context().setOffline(true);
    }
    for (const [locale, title] of [["en","Query syntax"],["de","Abfragesyntax"]]) {
      await page.goto(origin + "/try/reference.html");
      await page.locator("#language").selectOption(locale);
      await page.getByRole("heading", { name:title, exact:true }).waitFor();
      assert.equal(await page.locator("html").getAttribute("lang"), locale);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, locale);
      for (const row of guide) {
        const heading = page.getByRole("heading", { name:row[locale], exact:true });
        assert.equal(await page.locator("#guide article").filter({has:heading}).locator("code").first().textContent(), row.query);
      }
      if (browserName === "chromium") {
        await page.evaluate(axe.source);
        const violations = await page.evaluate(async () => (await (window as any).axe.run(document)).violations.map(row => row.id));
        assert.deepEqual(violations, [], locale);
      }
    }
    const example = guide.find(row => row.parameters);
    const exampleLink = page.locator("#guide article").filter({has:page.getByRole("heading", {name:example.de,exact:true})}).getByRole("link");
    await exampleLink.focus();
    await page.keyboard.press("Enter");
    await page.waitForURL(url => url.searchParams.get("example") === example.id);
    const run = page.locator("#run");
    await page.waitForFunction(() => document.querySelector<HTMLButtonElement>("#run")?.disabled === false);
    assert.equal(await page.locator("#query").inputValue(), example.query);
    assert.deepEqual(JSON.parse(await page.locator("#query-parameters").inputValue()), example.parameters);
    assert.equal(await page.locator("#parameter-options").getAttribute("open"), "");
    assert.equal(await page.locator("#results tbody tr").count(), 0);
    await run.click();
    await page.locator("#results tbody td").getByText(String(example.rows[0][0]), {exact:true}).waitFor();
    assert.equal(await page.locator("#results tbody tr").count(), 1);
    await page.locator("#return-to-draft").click();
    assert.equal(await page.locator("#query").inputValue(), "RETURN 9");
    assert.equal(await page.locator("#query-parameters").inputValue(), "{");
    assert.equal(await page.evaluate(() => localStorage.getItem("jack.try.draft")), former);
    console.log("Verified " + browserName + (offline ? " offline" : "") + " guide, keyboard navigation, Wasm parameter execution and draft restoration on " + siteId + ".");
  } finally { await browser.close(); }
} finally {
  server.closeAllConnections();
  await new Promise<void>(ready => server.close(() => ready()));
  if (firefoxHome) await cleanFirefoxHome(firefoxHome);
}

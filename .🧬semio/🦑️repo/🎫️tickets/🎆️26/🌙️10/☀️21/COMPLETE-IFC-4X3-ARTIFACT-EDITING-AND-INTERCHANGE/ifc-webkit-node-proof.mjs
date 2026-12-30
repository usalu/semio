import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { webkit } from "playwright";

const directory = resolve(process.argv[2]);
const expected = process.argv[3];
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");
const files = new Map([
  ["/", ["index.html", "text/html"]], ["/loader.js", ["loader.js", "text/javascript"]],
  ["/app.js", ["app.js", "text/javascript"]], ["/edition-worker.js", ["edition-worker.js", "text/javascript"]],
  ["/wall.ifc", ["wall.ifc", "application/x-ifc"]],
]);
const authenticated = new Map();
if (expected) {
  const manifest = await readFile(join(directory, ".ifc-poc.json"));
  assert.equal(sha256(manifest), expected);
  for (const { path, sha256: pin, bytes } of JSON.parse(manifest).files) {
    const data = await readFile(join(directory, path));
    assert.equal(data.length, bytes, path);
    assert.equal(sha256(data), pin, path);
    authenticated.set(path, data);
  }
  assert.equal(authenticated.size, 8);
}
const server = createServer(async (req, res) => {
  const match = files.get(new URL(req.url, "http://localhost").pathname);
  if (!match) { res.writeHead(404).end(); return; }
  try { res.writeHead(200, { "content-type": match[1] }).end(authenticated.get(match[0]) ?? await readFile(join(directory, match[0]))); }
  catch { res.destroy(); }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
let browser;
try {
  browser = await webkit.launch();
  const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 390, height: 844 } });
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.locator("#language").selectOption("en");
  await page.locator("#sample").click();
  await page.locator("#entity").selectOption("16");
  if (expected) {
    const identity = page.locator("#global-id-value");
    await identity.waitFor({ state: "visible" });
    assert.match(await identity.inputValue(), /^[0-3][0-9A-Za-z_$]{21}$/u);
    assert.equal(await identity.getAttribute("readonly") !== null, true);
    await page.evaluate(() => {
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async () => { throw new Error("denied"); } } });
    });
    await page.locator("#global-id-copy").click();
    await page.waitForFunction(() => {
      const field = document.querySelector("#global-id-value");
      return field instanceof HTMLInputElement && document.activeElement === field && field.selectionStart === 0 && field.selectionEnd === field.value.length;
    });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true);
  }
  await page.locator("#wireframe").click();
  assert.equal(await page.locator("#wireframe").getAttribute("aria-pressed"), "true");
  if (await page.locator("#focus-selection").count()) await page.locator("#focus-selection").click();
  await page.locator("#name").fill("WebKit native wall");
  await page.locator("#apply").click();
  const [exported] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
  assert.match(await readFile(await exported.path(), "utf8"), /WebKit native wall/);
  await page.locator("#draft-save").click();
  await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft saved");
  await page.reload();
  await page.locator("#language").selectOption("en");
  await page.locator("#draft-resume").click();
  await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft restored");
  assert.equal(await page.locator("#name").inputValue(), "WebKit native wall");
  console.log(JSON.stringify({ manifest: expected, engine: "webkit", version: browser.version(), inspectorFallback: Boolean(expected), nativeEdit: true, draftReplay: true }));
} finally {
  await browser?.close();
  await new Promise(resolve => server.close(resolve));
}

// Imports a renamed D83, exports D83 and creates the D84 bid in Chrome. Argument: folder built by build.mjs.
import { chromium } from "playwright";
import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { join } from "node:path";
const fixture = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/gaeb-legacy.json", import.meta.url), "utf8"));
const site = process.argv[2];
const types = { js: "text/javascript", html: "text/html", css: "text/css", json: "application/json", svg: "image/svg+xml", webmanifest: "application/manifest+json", wasm: "application/wasm" };
const server = createServer((req, res) => {
  const path = new URL(req.url, "http://x").pathname.replace(/^\/$/, "/index.html");
  try { const body = readFileSync(join(site, path)); res.writeHead(200, { "content-type": types[path.split(".").at(-1)] ?? "application/octet-stream" }); res.end(body); }
  catch { res.writeHead(404); res.end(); }
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const browser = await chromium.launch(process.env.BUNDLED ? {} : { channel: "chrome" });
try {
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("http://127.0.0.1:" + server.address().port + "/");
  await page.waitForSelector("#format");
  const bytes = Buffer.from(fixture.d83.join("\r\n") + "\r\n", "latin1");
  const ansi = fixture.d83.join("\r\n").replaceAll("³", "³");
  await page.locator('input[type=file]').first().setInputFiles({ name: "anfrage-umbenannt.txt", mimeType: "text/plain", buffer: Buffer.from(ansi + "\r\n", "latin1") });
  await page.locator('[data-action="accept"]').click({ timeout: 20000 });
  await page.waitForFunction(() => !document.querySelector("dialog[open]"));
  console.log("editor", await page.locator("#format").inputValue());
  await page.locator('[data-action="exports"], [data-action="export"]').first().click();
  await page.selectOption("#target", "d83");
  await page.waitForFunction(() => { const b = document.querySelector('dialog [data-action="download"]'); return b && !b.disabled; }, null, { timeout: 20000 });
  const [first] = await Promise.all([page.waitForEvent("download"), page.locator('dialog [data-action="download"]').click()]);
  console.log("export", first.suggestedFilename(), readFileSync(await first.path()).length);
  if (!(await page.locator("dialog[open] #target").count())) await page.locator('[data-action="exports"], [data-action="export"]').first().click();
  await page.locator('dialog [data-action="bid"]').evaluate((b) => { for (let e = b.parentElement; e; e = e.parentElement) if (e.tagName === "DETAILS") e.open = true; }); await page.locator('dialog [data-action="bid"]').click({ timeout: 5000 }).catch(async () => console.log(await page.locator('dialog').innerHTML().then((h) => h.slice(h.indexOf('data-action="bid"') - 900, h.indexOf('data-action="bid"') + 100))));
  console.log("bid format", await page.locator('[name="bidFormat"]').inputValue());
  await page.fill('[name="name"]', "Muster Bau"); await page.fill('[name="street"]', "Weg 1"); await page.fill('[name="postalCode"]', "12345"); await page.fill('[name="city"]', "Ort");
  const [bid] = await Promise.all([page.waitForEvent("download"), page.locator("dialog button[type=submit]").click()]);
  console.log("bid", bid.suggestedFilename(), readFileSync(await bid.path()).toString("latin1").split("\r\n")[0]);
  console.log("errors", errors);
} finally {
  await browser.close();
  server.close();
}

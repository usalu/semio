import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename, resolve } from "node:path";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const plugin = resolve("✏️s/🔌️plugins/📑️tender");
const { chromium } = createRequire(pathToFileURL(resolve(plugin, "package.json")))("playwright");
const sitePath = resolve(process.argv[2]);
const folder = process.argv[3];
assert.ok(["swiss-browser", "edited"].includes(folder));
const fixture = await readFile(resolve(plugin, "🧪️tests/sia-set-bid.json"), "utf8").then(JSON.parse);
const types = {
  css: "text/css", html: "text/html", js: "text/javascript", json: "application/json",
  svg: "image/svg+xml", txt: "text/plain", webmanifest: "application/manifest+json",
};
const host = createServer(async (req, res) => {
  try {
    const file = basename(new URL(req.url, "http://localhost").pathname) || "index.html";
    const type = types[file.split(".").pop()];
    if (!type) throw new Error("Unsupported static content");
    res.setHeader("Content-Type", type);
    res.end(await readFile(resolve(sitePath, file)));
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise((ok) => host.listen(0, "127.0.0.1", ok));
let browser;
try {
  browser = await chromium.launch({ channel: "chrome" });
  const context = await browser.newContext({ locale: "de-CH", viewport: { width: 390, height: 844 } });
  const page = await context.newPage();
  page.setDefaultTimeout(7500);
  await page.goto("http://127.0.0.1:" + host.address().port + "/");
  await page.waitForFunction(() => !!navigator.serviceWorker.controller);
  await context.setOffline(true);
  await page.reload();
  const action = (name) => page.locator('[data-action="' + name + '"]').first();
  const upload = async (name) => ({
    name, mimeType: "application/zip", buffer: await readFile(new URL("./🗑️generated/" + folder + "/" + name, import.meta.url)),
  });
  const invitation = await upload("invite.sia.zip");
  await page.locator("#file").setInputFiles(invitation);
  await page.locator("#retain").check();
  await action("separate").click();
  await page.locator("dialog").waitFor({ state: "hidden" });
  await action("tab-bids").click();
  const reply = await upload(folder === "edited" ? "submit.sia.zip" : "submit.bid.zip");
  await page.locator("#offers").setInputFiles(reply);
  const row = page.locator(".ranking tbody tr").filter({ hasText: reply.name });
  await row.waitFor();
  assert.match(await row.innerText(), /43[,.]40/);
  const [original] = await Promise.all([page.waitForEvent("download"), row.locator("[data-action^='bidfile-']").click()]);
  assert.deepEqual(await readFile(await original.path()), reply.buffer);
  await row.locator("[data-action^='choose-']").click();
  await page.locator("#bidchanges").waitFor();
  const dialog = page.locator("dialog");
  assert.ok(await dialog.evaluate((node) => node.scrollWidth <= node.clientWidth + 1));
  assert.match(await dialog.innerText(), /SIA-451-Angebot prüfen/);
  assert.match(await dialog.innerText(), /8\.1%, 2\.6%, 0%/);
  await action("accept").click();
  await dialog.waitFor({ state: "hidden" });
  await action("export").click();
  await page.locator("#target").selectOption("tendering");
  const [result] = await Promise.all([page.waitForEvent("download"), action("download").click()]);
  const imported = JSON.parse(await readFile(await result.path(), "utf8"));
  assert.deepEqual(imported, { ...fixture.base, items: fixture.base.items.map((row) => ({
    ...row, price: fixture.prices[row.id] ?? row.price,
  })) });
  console.log("Offline mobile comparison, original recovery and exact application passed for " + folder);
} finally {
  if (browser) await browser.close();
  host.close();
}

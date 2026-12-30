/** 🔁️ Adds questions, reloads and reports how the stored form opens again: `repo tools exec bun -- reload-probe.ts <origin> [questions] [kinds,…]`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const suite = createRequire(join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts"));
const { chromium } = suite("@playwright/test") as typeof import("@playwright/test");
const [origin, count = "2", list = "text"] = process.argv.slice(2), kinds = list.split(",");
if (!origin) throw Error("usage: reload-probe.ts <origin> [questions]");
const browser = await chromium.launch(), context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const page = await context.newPage(), started = Date.now();
const log = (text: string) => console.log(`${((Date.now() - started) / 1000).toFixed(2)}s ${text}`);
page.on("console", message => log(`console.${message.type()} ${message.text().slice(0, 600)}`));
page.on("pageerror", error => log(`pageerror ${error.stack?.slice(0, 900)}`));
page.on("worker", worker => log(`worker ${worker.url().slice(-90)}`));
page.on("response", response => { if (response.status() >= 400) log(`${response.status()} ${response.url()}`); });
const stores = () => page.evaluate(async () => {
  const rows: string[] = [];
  for (const { name, version } of await indexedDB.databases()) {
    const db = await new Promise<IDBDatabase>((done, fail) => { const request = indexedDB.open(name!, version); request.onsuccess = () => done(request.result); request.onerror = () => fail(request.error); });
    for (const store of db.objectStoreNames) {
      const keys = await new Promise<IDBValidKey[]>(done => { const request = db.transaction(store).objectStore(store).getAllKeys(); request.onsuccess = () => done(request.result); });
      rows.push(`${name}/${store}: ${keys.length} ${JSON.stringify(keys).slice(0, 400)}`);
    }
    db.close();
  }
  return rows;
});
const builder = page.locator('[data-surface-id]:visible').first(), stopped = page.getByText(/stopped loading|unusually long/u);
const opened = async (label: string) => {
  const from = Date.now();
  await page.locator('html[data-semio-os-ready], [data-shell-ready]').first().waitFor({ state: "attached", timeout: 60_000 }).catch(() => log("shell never ready"));
  log(`${label}: shell ready after ${Date.now() - from} ms`);
  const outcome = await Promise.race([
    page.getByRole("button", { name: "Add Step" }).first().waitFor({ timeout: 60_000 }).then(() => "opened", () => "timeout"),
    stopped.first().waitFor({ timeout: 60_000 }).then(() => "STOPPED", () => "timeout"),
  ]);
  log(`${label}: ${outcome} after ${Date.now() - from} ms`);
  return outcome;
};
await page.goto(origin, { waitUntil: "domcontentloaded" });
await opened("first visit");
for (let index = 0; index < Number(count); index++) {
  const from = Date.now(), before = await page.locator('[data-block-id]').count();
  if (index === 0) await page.locator("[data-step-id] [data-bl-focus]").first().click();
  await page.locator(`[data-block-kind="${kinds[index % kinds.length]}"]`).first().click();
  await page.waitForFunction(n => document.querySelectorAll('[data-block-id]').length > n, before, { timeout: 20_000 }).catch(() => log("no new question row"));
  log(`question ${index + 1} shown after ${Date.now() - from} ms`);
}
await page.waitForTimeout(3000);
for (const row of await stores()) log(row);
await page.reload({ waitUntil: "domcontentloaded" });
const outcome = await opened("reload");
await page.waitForTimeout(1500);
log(`rows after reload: ${await page.locator('[data-block-id]').count()}`);
await page.screenshot({ path: "/private/tmp/claude-501/s/037368078642/scratchpad/dbg/reload.png" });
await browser.close();
process.exitCode = outcome === "opened" ? 0 : 1;

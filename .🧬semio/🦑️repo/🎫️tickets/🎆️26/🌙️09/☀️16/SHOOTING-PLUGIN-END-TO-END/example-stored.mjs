/** 🧶️ Runs the returning-visit example switch on a bundle with logging spliced into the document-opening state and the document open path. Usage: bun example-trace.mjs <origin> */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin] = process.argv.slice(2);
const OUT = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/🗑️generated';
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } })).newPage();
page.on("console", message => { const text = message.text(); if (!text.startsWith("[TRACE]")) console.log(text.slice(0, 900)); });
await page.addInitScript(() => { Error.stackTraceLimit = 60; });
const dump = async label => {
  const rows = await page.evaluate(async () => {
    const out = [];
    for (const { name } of await indexedDB.databases()) {
      const db = await new Promise((ok, no) => { const open = indexedDB.open(name); open.onsuccess = () => ok(open.result); open.onerror = () => no(open.error); });
      for (const store of db.objectStoreNames) {
        const all = store => new Promise(ok => { const t = db.transaction(store).objectStore(store); const keys = t.getAllKeys(), values = t.getAll(); values.onsuccess = () => ok([keys.result, values.result]); });
        const [keys, values] = await all(store);
        keys.forEach((key, i) => { const v = values[i]; const bytes = v instanceof Uint8Array ? v : v instanceof ArrayBuffer ? new Uint8Array(v) : v?.bytes ?? v?.data ?? v?.archive; if (bytes && bytes.length > 0) out.push([name, store, String(key), Array.from(bytes)]); });
      }
      db.close();
    }
    return out;
  });
  for (const [db, store, key, bytes] of rows) console.log(label, db, store, key.slice(0, 80), bytes.length);
  await Bun.write(OUT + "/stored-" + label + ".json", JSON.stringify(rows));
};
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
await page.waitForTimeout(4000);
await dump("first");
await page.reload({ waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
await page.waitForTimeout(4000);
await dump("returning");
await page.getByRole("combobox", { name: "Example", exact: true }).click();
await page.getByRole("option").nth(1).click();
await page.waitForTimeout(6000);
await dump("switched");
await browser.close();

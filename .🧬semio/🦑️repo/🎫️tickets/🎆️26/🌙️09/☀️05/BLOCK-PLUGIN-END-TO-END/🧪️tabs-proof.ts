/** 🧪️ Two tabs on one document: the second shows it read-only within seconds, taking over swaps the roles both ways without losing an edit, closing the editor frees the other.
 * Run: `node 🧪️tabs-proof.ts <base URL> <screenshot folder> block2d|block3d|block5d` */
import { join } from "node:path";
import { chromium, type Page } from "playwright";

const [base, shots, route] = [process.argv[2]!, process.argv[3]!, process.argv[4]!];
const add = route === "block3d" ? /Add Vortex$/u : route === "block5d" ? /Add Grip$/u : /Add Handle$/u;
const browser = await chromium.launch({ channel: "chrome" });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const started = Date.now();
const log = (line: string) => console.log(`${((Date.now() - started) / 1000).toFixed(1).padStart(6)}s ${line}`);

const state = (page: Page) => page.evaluate(async () => {
  const header = document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") ?? "none";
  const said = document.querySelector("[data-semio-save-state]")?.textContent?.trim().slice(0, 90);
  const picture = document.querySelector('[data-surface-id$="-world"], [data-surface-id$="-board"]')?.getAttribute("data-instances-json")?.length;
  const cover = document.querySelector("[data-semio-document-switch], [data-semio-starting-cover], [data-editor-cover]")?.textContent?.trim().slice(0, 80) ?? "";
  const buttons = [...document.querySelectorAll("button")].map(button => button.textContent?.trim()).filter(text => /Edit here|Take over|Open as a copy/u.test(text ?? ""));
  const request = indexedDB.open("semio-local-documents");
  const db = await new Promise<IDBDatabase>(done => { request.onsuccess = () => done(request.result); });
  const heads = await new Promise<any[]>(done => { const all = db.transaction("heads").objectStore("heads").getAll(); all.onsuccess = () => done(all.result); });
  const rows = await new Promise<{ keys: any[]; values: any[] }>(done => { const again = indexedDB.open("semio-local-documents"); again.onsuccess = () => { const tx = again.result.transaction(["catalogue", "heads"]); const c = tx.objectStore("catalogue").getAll(), k = tx.objectStore("heads").getAllKeys(), v = tx.objectStore("heads").getAll(); tx.oncomplete = () => { again.result.close(); done({ keys: c.result.map((entry: any) => { const at = (k.result as any[]).findIndex(key => key[0] === entry.id); return `${entry.name || "''"}:${entry.id.slice(0, 4)}:r${v.result[at]?.revision}/${v.result[at]?.bytes}`; }), values: [] }); }; }; });
  db.close();
  return { header, picture, cover, buttons, heads: rows.keys.join(" ") };
});
const report = async (step: string, pages: Record<string, Page>) => {
  for (const [name, page] of Object.entries(pages)) {
    log(`${step} [${name}] ${JSON.stringify(await state(page))}`);
    await page.screenshot({ path: join(shots, `${route}-${step.replace(/[^a-z0-9]+/giu, "-")}-${name}.png`) });
  }
};
const open = async (name: string) => {
  const page = await context.newPage(), from = Date.now();
  page.on("console", message => { if (/\[os-shell\]|dropped action|refused/u.test(message.text())) log(`console [${name}] ${message.text().slice(0, 200)}`); });
  await page.goto(new URL(`${route}/`, base).href);
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 120_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 }).catch(() => log(`[${name}] cover still shown after 45 s`));
  log(`[${name}] ready after ${((Date.now() - from) / 1000).toFixed(1)} s`);
  await page.waitForTimeout(2500);
  return page;
};
const edit = async (page: Page) => {
  await page.bringToFront();
  await page.getByRole("menuitem", { name: "Actions", exact: true }).click({ timeout: 8000 });
  await page.getByRole("menuitem", { name: add }).first().click({ timeout: 8000 });
  await page.waitForTimeout(3000);
};
const attempt = async (name: string, work: () => Promise<unknown>) => { try { await work(); log(`${name}: done`); } catch (error) { log(`${name} FAILED: ${String((error as Error).message).split("\n")[0]}`); } };
const takeOver = async (page: Page) => { await page.bringToFront(); await page.getByRole("button", { name: /Edit here/u }).first().click({ timeout: 8000 }); await page.waitForTimeout(12_000); };

const first = await open("first");
await attempt("edit in first", () => edit(first));
const second = await open("second");
await report("both open", { first, second });
await attempt("edit in first while second is open", () => edit(first));
await report("after that edit", { first, second });
await attempt("take over in second", () => takeOver(second));
await report("second took over", { first, second });
await attempt("edit in second", () => edit(second));
await report("after edit in second", { first, second });
await attempt("take back in first", () => takeOver(first));
await report("first took back", { first, second });
await attempt("close first", () => first.close());
await second.waitForTimeout(8000);
await report("first closed", { second });
await attempt("edit in second after close", async () => { if (await second.getByRole("button", { name: /Edit here/u }).count()) await takeOver(second); await edit(second); });
await report("second alone", { second });
await browser.close();

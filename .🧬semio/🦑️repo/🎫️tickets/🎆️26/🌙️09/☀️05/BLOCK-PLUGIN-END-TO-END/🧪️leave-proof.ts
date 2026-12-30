/** 🧪️ With the store artificially blocked, closing, reloading and leaving ask in every header state other than saved, and only there.
 * `unconfirmed` drops the page's archive writes before they reach the store worker; `refused` makes the page's own store writes fail.
 * Run: `node 🧪️leave-proof.ts <base URL> block3d|block5d` */
import { chromium, type Page } from "playwright";

const [base, route] = [process.argv[2]!, process.argv[3]!];
const browser = await chromium.launch({ channel: "chrome" });

const open = async () => {
  const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
  await page.addInitScript(() => {
    const block = (window as any).__block = { archive: false, store: false };
    const Native = window.Worker;
    window.Worker = class extends Native {
      postMessage(message: any, ...rest: any[]) {
        const wire = message?.wire as Uint8Array | undefined, text = wire ? new TextDecoder().decode(wire.subarray(0, 400)) : "";
        if (block.archive && text.includes("localDocumentArchive") && !text.includes("Capture")) return console.log("[blocked] archive write");
        return (Native.prototype.postMessage as any).call(this, message, ...rest);
      }
    } as any;
    const put = IDBObjectStore.prototype.put;
    IDBObjectStore.prototype.put = function (this: IDBObjectStore, value: any, key?: IDBValidKey) {
      if (block.store && this.transaction.db.name === "semio-local-documents") throw new DOMException("blocked by the proof", "QuotaExceededError");
      return put.call(this, value, key);
    };
  });
  await page.goto(new URL(`${route}/`, base).href);
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 120_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 60_000 }).catch(() => {});
  await page.waitForTimeout(4000);
  return page;
};
const header = (page: Page) => page.evaluate(() => document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") ?? "none");
const edit = async (page: Page) => {
  await page.getByRole("menuitem", { name: "Actions", exact: true }).click();
  await page.getByRole("menuitem", { name: route === "block3d" ? /Add Vortex$/u : /Add Grip$/u }).first().click({ timeout: 8000 });
};
/** Tries to leave and stays: answers whether the browser asked. */
const asks = async (page: Page, how: "close" | "reload" | "leave") => {
  let asked = false;
  const answer = async (dialog: any) => { if (dialog.type() === "beforeunload") asked = true; await dialog.dismiss(); };
  page.on("dialog", answer);
  const before = await page.evaluate(() => ((window as any).__here ??= Math.random()));
  if (how === "close") void page.close({ runBeforeUnload: true });
  else void page.evaluate(kind => { if (kind === "reload") location.reload(); else location.href = "about:blank"; }, how).catch(() => {});
  await new Promise(resolve => setTimeout(resolve, 2500));
  page.off("dialog", answer);
  const stayed = !page.isClosed() && (await page.evaluate(() => (window as any).__here).catch(() => null)) === before;
  return { asked, stayed };
};
const check = async (page: Page, label: string) => {
  const state = await header(page);
  const results: string[] = [];
  for (const how of ["reload", "leave", "close"] as const) {
    const { asked, stayed } = await asks(page, how);
    results.push(`${how}:${asked ? "asks" : "NO QUESTION"}${asked && !stayed ? "(left)" : ""}`);
    if (!asked) break;
  }
  console.log(`${label}: header "${state}" ${results.join(" ")}`);
};

{ const page = await open(); await edit(page); await page.waitForTimeout(3000); await check(page, "control, edit stored"); if (!page.isClosed()) await page.context().close(); }
{
  const page = await open();
  await page.evaluate(() => { (window as any).__block.archive = true; });
  await edit(page); await page.waitForTimeout(1500); await check(page, "write not confirmed, first seconds");
  if (!page.isClosed()) { await page.waitForTimeout(8000); await check(page, "write not confirmed, after the patience"); await page.context().close(); }
}
{
  const page = await open();
  await page.evaluate(() => { (window as any).__block.store = true; (window as any).__block.archive = true; });
  await page.getByRole("combobox", { name: "Example" }).click();
  await page.getByRole("option", { name: "Nakagin Capsule", exact: true }).click();
  await page.waitForTimeout(8000);
  await edit(page).catch(() => console.log("  (no edit possible after the refused switch)"));
  await page.waitForTimeout(2000);
  await check(page, "store refuses, after a switch");
  if (!page.isClosed()) await page.context().close();
}
await browser.close();

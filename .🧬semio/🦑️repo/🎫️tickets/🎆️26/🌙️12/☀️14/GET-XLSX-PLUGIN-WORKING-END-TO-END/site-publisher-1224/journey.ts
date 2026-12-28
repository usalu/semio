/** 🧭️ The published site keeps work: open a workbook, edit, undo, Save File (checked by openpyxl), reload and find the last edit again, load the second time from cache, then start a new document and go back to the first one, both kept over a reload. `journey.ts <en|de> <server-log> <out> <receipt-sha256>` */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import type { Locator } from "playwright";
import { inBrowser, target } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";
import { verifyServedReceipt } from "../xlsx-release-receipt.ts";

const [locale, log, out, receipt] = process.argv.slice(2);
assert(locale === "en" || locale === "de", "choose the EN or DE browser journey");
assert(log && out && receipt, "provide the server log, output folder and candidate receipt SHA-256");
target.url = "http://127.0.0.1:6290/";
await verifyServedReceipt(target.url, receipt);
mkdirSync(out, { recursive: true });
const sent = (): number => readFileSync(log, "utf8").split("\n").reduce((sum, line) => sum + Number(line.split(" ")[1] ?? 0), 0);
const touch = Boolean(process.env.XLSX_TOUCH);
const activate = (element: Locator) => touch ? element.tap({ timeout: 30_000 }) : element.click({ timeout: 30_000 });
const step = (text: string) => console.log(`[${locale}] ${text} ${new Date().toTimeString().slice(0, 8)}`);

await inBrowser(async (j) => {
  if (touch) {
    assert(await j.page.evaluate(() => navigator.maxTouchPoints > 0 && screen.width <= 420), "the mobile browser must expose a narrow touch screen");
  }
  const start = sent();
  await j.open(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3]]) }]), "Site.xlsx", "Data", { A2: "apple" });
  const first = sent() - start;
  step(`opened; first visit downloaded ${first} bytes`);
  await j.type("Data", "A3", "pear");
  await j.type("Data", "B2", "5");
  await j.undo();
  await j.expectCells("Data", { A3: "pear", B2: "3" }, "undo takes back the last edit only");
  step("edited and undone");
  await j.save("Site-saved.xlsx", { sheetNames: ["Data"], cells: { "Data!A2": "apple", "Data!A3": "pear", "Data!B2": 3 } });
  step("saved; openpyxl agrees");
  await j.page.waitForTimeout(8_000);
  const before = sent(), faults = j.s.faults.length;
  await j.page.reload();
  const came = await j.grid("Data").waitFor({ timeout: 180_000 }).then(() => "by itself", () => "no");
  if (came === "no") {
    await j.shot("after-reload-without-grid");
    console.log("page after reload", JSON.stringify((await j.page.locator("body").innerText()).slice(0, 1500)));
    await activate(j.page.getByText("Site.xlsx", { exact: false }).first());
    await j.grid("Data").waitFor({ timeout: 180_000 });
  }
  await j.expectCells("Data", { A2: "apple", A3: "pear", B2: "3" }, "after the reload", 180_000);
  await j.shot("after-reload");
  const second = sent() - before;
  step(`workbook is back (${came === "no" ? "after choosing it" : came}); second visit downloaded ${second} bytes`);
  assert.ok(second < first / 10, `the second visit starts from cache: ${second} of ${first} bytes`);
  assert.deepEqual(j.s.faults.slice(faults), [], "no page fault after the reload");
  const band = (action: string) => j.page.locator(`[data-semio-browser-document-action="${action}"]`);
  const stored = () => j.page.locator('[data-semio-browser-documents="saved"]').waitFor({ timeout: 60_000 });
  const openOther = async (name?: string) => {
    await activate(band("list"));
    const dialog = j.page.locator("[data-semio-documents]");
    await dialog.waitFor();
    const other = dialog.locator('[data-document-open]:not([aria-current="true"])');
    await activate(name === undefined ? other : other.filter({ hasText: name }));
    await dialog.waitFor({ state: "hidden" });
  };
  await j.page.evaluate(() => void ((window as unknown as { stayed: boolean }).stayed = true));
  await activate(band("new"));
  const freshGrid = j.page.getByRole("grid", { name: /^(?!Data$).+/u }).first();
  await freshGrid.waitFor({ state: "visible", timeout: 60_000 });
  const fresh = await freshGrid.getAttribute("aria-label");
  assert(fresh && fresh !== "Data", "New opens a distinct workbook grid");
  await j.expectCells(fresh, { A1: "" }, "the new workbook starts blank");
  await j.type(fresh, "A1", "second");
  await j.expectCells(fresh, { A1: "second" }, "the new document takes typing");
  await stored();
  step("new document in the page, typed");
  await openOther("Site");
  await j.expectCells("Data", { A2: "apple", A3: "pear", B2: "3" }, "the first document opens from the list");
  assert.ok(await j.page.evaluate(() => (window as unknown as { stayed?: boolean }).stayed), "New and Open happened without a reload");
  await stored();
  await j.page.waitForTimeout(2_000);
  await j.page.reload();
  await j.expectCells("Data", { A2: "apple", A3: "pear", B2: "3" }, "the document in front comes back in front", 180_000);
  await openOther();
  await j.expectCells(fresh, { A1: "second" }, "the new document kept its edit");
  await j.shot("two-documents");
  step("both documents are right after the reload");
  assert.deepEqual(j.s.faults.slice(faults), [], "no page fault with two documents");
})(locale, "site", out).then(async () => {
  await verifyServedReceipt(target.url, receipt);
  step("PASSED");
}).catch(error => {
  step(`FAILED ${String(error).slice(0, 1500)}`);
  process.exitCode = 1;
});
process.exit(process.exitCode ?? 0);

/** 🧭️ The published site keeps work: open a workbook, edit, undo, Save File (checked by openpyxl), reload and find the last edit again, load the second time from cache, then start a new document and go back to the first one, both kept over a reload. `journey.ts <en|de> <server-log> <out>` */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import { inBrowser, target } from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-user-grid.ts";
import { rowCells, workbook } from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-user-workbook.ts";

const [locale, log, out] = process.argv.slice(2) as ["en" | "de", string, string];
mkdirSync(out, { recursive: true });
target.url = "http://127.0.0.1:6290/";
const sent = (): number => readFileSync(log, "utf8").split("\n").reduce((sum, line) => sum + Number(line.split(" ")[1] ?? 0), 0);
const step = (text: string) => console.log(`[${locale}] ${text} ${new Date().toTimeString().slice(0, 8)}`);

await inBrowser(async (j) => {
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
    await j.page.getByText("Site.xlsx", { exact: false }).first().click({ timeout: 30_000 });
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
  const openOther = async (which: string) => {
    await band("list").click();
    await j.page.locator(which).locator('[data-semio-browser-document-action="open"]').first().click();
    await band("list").click();
  };
  await j.page.evaluate(() => void ((window as unknown as { stayed: boolean }).stayed = true));
  await band("new").click();
  await j.grid("Data").waitFor({ state: "detached", timeout: 60_000 });
  const fresh = (await j.page.getByRole("grid").first().getAttribute("aria-label"))!;
  await j.type(fresh, "A1", "second");
  await j.expectCells(fresh, { A1: "second" }, "the new document takes typing");
  await stored();
  step("new document in the page, typed");
  await openOther('[data-semio-browser-document]:has-text("Site")');
  await j.expectCells("Data", { A2: "apple", A3: "pear", B2: "3" }, "the first document opens from the list");
  assert.ok(await j.page.evaluate(() => (window as unknown as { stayed?: boolean }).stayed), "New and Open happened without a reload");
  await stored();
  await j.page.waitForTimeout(2_000);
  await j.page.reload();
  await j.expectCells("Data", { A2: "apple", A3: "pear", B2: "3" }, "the document in front comes back in front", 180_000);
  await openOther('[data-semio-browser-document]:not([aria-current])');
  await j.expectCells(fresh, { A1: "second" }, "the new document kept its edit");
  await j.shot("two-documents");
  step("both documents are right after the reload");
  assert.deepEqual(j.s.faults.slice(faults), [], "no page fault with two documents");
})(locale, "site", out).then(() => step("PASSED"), (error) => { step(`FAILED ${String(error).slice(0, 1500)}`); process.exitCode = 1; });
process.exit(process.exitCode ?? 0);

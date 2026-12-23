/** 🔬️ The filter panel at Apply: whether it is still shown, which notices came first and which shell action did not confirm. Usage: `bun probe-filter.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

await inBrowser(async (j) => {
  const start = Date.now();
  j.page.on("console", (message) => { const text = message.text(); if ((/refus|fault|unconfirmed|confirm|stall/iu.test(text) || text.startsWith("[probe]")) && !text.includes("stallprobe]") && !text.includes("noteShellCommand")) console.log(`[probe] ${Date.now() - start} ${message.type()} ${text.slice(0, 500)}`); });
  await j.page.route((url) => /shell-actions\/🟦️\.ts$/u.test(decodeURIComponent(url.pathname)), async (route) => {
    const response = await route.fetch();
    const hook = "const requestedWindowId = inputActionWindowV1(";
    await route.fulfill({ response, body: (await response.text()).replace(hook, `console.log("[probe] action", requested.action, JSON.stringify(requested.args ?? null)?.slice(0, 250)); ${hook}`) });
  });
  await j.open(workbook([{ name: "Sales", cells: rowCells([["name", "amount"], ["a", 40], ["b", 30], ["c", 20], ["d", 10]]) }]), "Sales.xlsx", "Sales", { A2: "a" });
  const report = async (label: string) => console.log(`[probe] ${Date.now() - start} ${label}: panel values=${await j.page.locator('[data-ui-node-key^="xlsx-data-value-"]').count()} apply=${await j.node("xlsx-data-apply").isVisible().catch(() => false)} notices=${JSON.stringify((await j.s.notices()).slice(-3))}`);
  await j.select("Sales", "A1");
  await j.press("filter");
  await j.page.waitForTimeout(5_000);
  await report("after the filter shortcut");
  await j.cell("Sales", "A1").locator("[data-table-filter]").click({ timeout: 30_000 });
  await j.page.waitForTimeout(5_000);
  await report("after opening the column's filter");
  await j.page.locator('[data-ui-node-key^="xlsx-data-value-"]').filter({ hasText: "c" }).first().click({ timeout: 30_000 });
  await j.page.waitForTimeout(3_000);
  await report("after unchecking a value");
  await j.node("xlsx-data-apply").click();
  await j.page.waitForTimeout(8_000);
  await report("after apply");
  await j.shot("after-apply");
  console.log("[probe] filter rows", await j.page.locator("[data-table-row-index]").evaluateAll((rows) => rows.slice(0, 6).map((row) => row.getAttribute("data-table-row-index")).join(",")));
  console.log("[probe] row 4 visible", await j.cell("Sales", "A4").isVisible());
})("en", "probe-filter", join(import.meta.dir, "../🗑️generated/pane/probe-filter"));

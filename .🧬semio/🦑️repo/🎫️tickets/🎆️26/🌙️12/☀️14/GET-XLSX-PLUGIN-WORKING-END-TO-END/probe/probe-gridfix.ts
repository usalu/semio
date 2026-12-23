/** 🔬️ The grid fix at 1440 px: a typed value committed by Tab (and whether it survives saving, a reload and undo), Alt+ArrowDown on a header cell of a
 * filtered range (the column's filter panel, Escape) and on another cell (the focus stays in the grid). Usage: `bun probe-gridfix.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

await inBrowser(async (j) => {
  await j.page.setViewportSize({ width: 1440, height: 900 });
  await j.open(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3], ["pear", 5]]) }]), "Fix.xlsx", "Data", { A1: "name" });
  const focus = () => j.page.evaluate(() => {
    const held = document.activeElement;
    return `${held?.tagName} cell=${held?.closest('[role="gridcell"]')?.getAttribute("aria-colindex") ?? "-"}/${held?.closest('[role="row"]')?.getAttribute("aria-rowindex") ?? "-"} grid=${Boolean(held?.closest('[role="grid"]'))} ${held?.getAttribute("aria-label") ?? held?.id ?? ""}`;
  });
  const read = (reference: string) => j.cell("Data", reference).evaluate((element) => element.querySelector("input")?.value ?? element.textContent ?? "");
  const step = async (name: string, run: () => Promise<string>) => {
    try {
      console.log(`[probe] ${name}: ${await run()}`);
    } catch (error) {
      console.log(`[probe] ${name}: FAILED ${String(error).slice(0, 200)}`);
    }
    await j.shot(name.replaceAll(" ", "-"));
  };
  await step("type and Tab", async () => {
    await j.select("Data", "B2");
    await j.editor("Data", "B2");
    await j.page.keyboard.type("4711");
    await j.page.keyboard.press("Tab");
    await j.page.waitForTimeout(3_000);
    return `B2 reads ${await read("B2")}; selection ${await j.selection("Data")}; focus ${await focus()}`;
  });
  await step("saved then reload", async () => {
    await j.page.waitForTimeout(3_000);
    await j.page.reload();
    await j.grid("Data").waitFor({ timeout: 20_000 });
    return `B2 reads ${await read("B2")} after the reload`;
  });
  if (!(await j.grid("Data").isVisible())) {
    console.log("[probe] the workbook is not restored by the reload: opening it again for the rest");
    await j.open(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3], ["pear", 5]]) }]), "Fix2.xlsx", "Data", { A1: "name" });
    await j.type("Data", "B2", "4711");
  }
  await step("undo", async () => {
    await j.page.keyboard.press("ControlOrMeta+z");
    await j.page.waitForTimeout(3_000);
    return `B2 reads ${await read("B2")}`;
  });
  await step("Alt+Down on the header", async () => {
    await j.select("Data", "A1");
    await j.page.keyboard.press("ControlOrMeta+Shift+l");
    await j.page.waitForTimeout(3_000);
    await j.cell("Data", "A1").click();
    await j.page.waitForTimeout(1_000);
    await j.page.keyboard.press("Alt+ArrowDown");
    await j.page.waitForTimeout(3_000);
    const open = await j.page.evaluate(() => [...document.querySelectorAll('[role="dialog"], [data-slot="popover-content"], [role="menu"]')].filter((element) => element.getBoundingClientRect().width > 0).map((element) => (element.textContent ?? "").slice(0, 80)));
    const apply = await j.page.getByRole("button", { name: /^Apply$/u }).count();
    const held = await focus();
    await j.page.keyboard.press("Escape");
    await j.page.waitForTimeout(2_000);
    return `panels ${JSON.stringify(open)}; Apply buttons ${apply}; focus while open ${held}; after Escape selection ${await j.selection("Data")}, Apply buttons ${await j.page.getByRole("button", { name: /^Apply$/u }).count()}, focus ${await focus()}`;
  });
  await step("Alt+Down elsewhere", async () => {
    await j.select("Data", "B3");
    const before = await focus();
    await j.page.keyboard.press("Alt+ArrowDown");
    await j.page.waitForTimeout(2_000);
    return `focus ${before} -> ${await focus()}; selection ${await j.selection("Data")}`;
  });
})("en", "gridfix", join(import.meta.dir, "../🗑️generated/pane/gridfix")).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));

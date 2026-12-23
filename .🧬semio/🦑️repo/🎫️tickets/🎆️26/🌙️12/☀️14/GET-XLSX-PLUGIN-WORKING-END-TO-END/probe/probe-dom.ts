/** 🔬️ The element chain of the worksheet tab and of a format button on a touch screen: slots, sizes, overflow and whether the coarse-pointer rules apply. */
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

await inBrowser(async (j) => {
  await j.s.boot();
  await j.s.openViaPicker(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3]]) }]), "Dom.xlsx", 1, editorId);
  await j.page.waitForTimeout(4_000);
  await j.page.locator('[id^="mode-dock-tab-"][id$="framework.window.table"]').first().tap({ timeout: 15_000 }).catch(() => undefined);
  await j.page.waitForTimeout(2_000);
  await j.cell("Data", "A2").tap({ timeout: 20_000 }).catch(() => undefined);
  await j.page.waitForTimeout(3_000);
  console.log(`[probe] ${await j.page.evaluate(() => {
    const chain = (element: Element | null | undefined) => {
      const out: string[] = [];
      for (let at = element ?? null; at && out.length < 9; at = at.parentElement) {
        const style = getComputedStyle(at);
        const box = at.getBoundingClientRect();
        out.push(`${at.tagName.toLowerCase()}[${at.getAttribute("data-slot") ?? ""}] ${Math.round(box.width)}x${Math.round(box.height)} min-h=${style.minHeight} ox=${style.overflowX} sw=${at.scrollWidth}/${at.clientWidth}`);
      }
      return out.join("\n    ");
    };
    const button = [...document.querySelectorAll("button")].find((element) => /Clear formats/u.test(element.getAttribute("aria-label") || element.textContent || ""));
    return `coarse ${matchMedia("(pointer: coarse)").matches}\n  tab: ${chain(document.querySelector('[id^="mode-dock-tab-"][id$="framework.window.table"]'))}\n  clear formats: ${chain(button)}`;
  })}`);
})("en", "dom", join(import.meta.dir, "../🗑️generated/pane/dom")).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));

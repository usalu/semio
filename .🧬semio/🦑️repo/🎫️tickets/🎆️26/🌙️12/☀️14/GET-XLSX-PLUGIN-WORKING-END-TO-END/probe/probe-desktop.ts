/** 🔬️ The desktop look of tabs, navbar and toolbar at 1440 and 1280 px, with the measured boxes of the toolbar buttons. Usage: `bun probe-desktop.ts before|after` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const stage = process.argv[2]!;
await inBrowser(async (j) => {
  await j.page.setViewportSize({ width: 1440, height: 900 });
  await j.open(workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3]]) }]), "Desk.xlsx", "Data", { A1: "name" });
  await j.cell("Data", "B2").click({ button: "right", timeout: 20_000 });
  await j.page.waitForTimeout(2_000);
  console.log(`[probe] ${stage} right click: menu items ${await j.page.getByRole("menuitem").count()}, menus ${await j.page.getByRole("menu").count()}`);
  await j.shot("context-menu");
  await j.page.keyboard.press("Escape");
  for (const width of [1440, 1280]) {
    await j.page.setViewportSize({ width, height: 900 });
    await j.page.waitForTimeout(2_000);
    await j.shot(`desktop-${width}`);
    console.log(`[probe] ${stage} ${width}: ${await j.page.evaluate(() => {
      const boxes = [...document.querySelectorAll("button")].filter((element) => element.getBoundingClientRect().width > 0).map((element) => element.getBoundingClientRect());
      const clipped = [...document.querySelectorAll("button")].filter((element) => element.getBoundingClientRect().width > 0 && element.scrollWidth > element.clientWidth + 1).length;
      return `buttons ${boxes.length}, heights ${[...new Set(boxes.map((box) => Math.round(box.height)))].sort((a, b) => a - b).join("/")}, clipped labels ${clipped}, outside ${boxes.filter((box) => box.right > innerWidth + 1).length}`;
    })}`);
  }
})("en", `desktop-${stage}`, join(import.meta.dir, `../🗑️generated/pane/desktop-${stage}`)).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));

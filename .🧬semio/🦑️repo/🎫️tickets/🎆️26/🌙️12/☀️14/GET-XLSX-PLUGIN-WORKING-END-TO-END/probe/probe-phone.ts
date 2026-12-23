/** 🔬️ How a person opens a file on a phone screen: what the start screen shows, and what the command entry offers. Usage: `XLSX_TOUCH=390 bun probe-phone.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";

const width = Number(process.env.XLSX_TOUCH);
await inBrowser(async (j) => {
  await j.s.boot();
  const describe = () => j.page.evaluate(() => {
    const visible = (element: Element) => element.getBoundingClientRect().width > 0 && getComputedStyle(element).visibility !== "hidden";
    const named = (selector: string) => [...document.querySelectorAll(selector)].filter(visible).map((element) => element.id || element.getAttribute("aria-label") || element.textContent?.trim().slice(0, 30));
    const command = document.getElementById("framework.category.command");
    return JSON.stringify({ command: command ? (visible(command) ? "visible" : "hidden") : "absent", categories: named('[id^="command.category."]'), open: named('[id$=".openArtifactFile"], [data-command-item-id$="openArtifactFile"]'), buttons: named("button").slice(0, 40) });
  });
  console.log(`[probe] ${width} start: ${await describe()}`);
  await j.shot("start");
  const items = () => j.page.evaluate(() => [...document.querySelectorAll('[role="menuitem"], [role="menuitemcheckbox"]')].filter((element) => element.getBoundingClientRect().width > 0).map((element) => element.textContent?.trim().slice(0, 40)));
  for (const top of ["File", "Actions"]) {
    await j.page.locator('[id="ui.menuBar.compact"]').first().tap({ timeout: 10_000 });
    await j.page.getByRole("menuitem", { name: new RegExp(top, "u") }).first().tap({ timeout: 10_000 }).catch((error) => console.log(`[probe] ${top}: ${String(error).slice(0, 150)}`));
    await j.page.waitForTimeout(1_500);
    console.log(`[probe] menu ${top}: ${JSON.stringify(await items())}`);
    await j.shot(`menu-${top}`);
    await j.page.keyboard.press("Escape");
    await j.page.keyboard.press("Escape");
    await j.page.waitForTimeout(800);
  }
})("en", `phone-${width}`, join(import.meta.dir, `../🗑️generated/pane/phone-${width}`)).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));

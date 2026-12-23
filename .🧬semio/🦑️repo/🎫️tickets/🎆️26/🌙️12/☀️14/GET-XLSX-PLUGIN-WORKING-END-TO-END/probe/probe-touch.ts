/** 🔬️ The editor on a narrow touch screen: overflow, targets under 44 px, controls outside the screen with no way to scroll to them, and the gestures (tap,
 * double tap, selection handles, swipe, long press), with screenshots. Usage: `XLSX_TOUCH=375 bun probe-touch.ts` (or 768). */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const width = Number(process.env.XLSX_TOUCH);
const out = join(import.meta.dir, `../🗑️generated/pane/touch-${width}`);
/** 🪵️ Puts log lines into the served copy of the grid for the time of the probe: what the context menu gate and the edit entry see. */
const grid = join(process.env.XLSX_PANE_SOURCES ?? join(process.env.HOME!, ".l/3f08/xlsx-run"), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid");
const hooks = [
  [join(grid, "🖱️menu/🟦️.tsx"), "if (event.defaultPrevented || !request", "console.log(`[probe] menu gate prevented=${event.defaultPrevented} request=${Boolean(request)} menu=${menuId} hit=${Boolean(hit)} controller=${controllerId}`);\n    "],
  [join(grid, "🖱️menu/🟦️.tsx"), "if (sequence !== latestRef.current || items.length === 0) return;", "console.log(`[probe] menu resolved items=${items.length} stale=${sequence !== latestRef.current}`);\n      "],
  [join(grid, "🖼️view/🟦️.tsx"), "reveal(selection.active);\n    const cell = cellElement(selection.active);\n    const field", "console.log(`[probe] editCell ${next} from ${mode} field=${Boolean(cellElement(selection.active)?.querySelector(\"input\"))}`);\n    "],
] as const;
const originals = new Map(hooks.map(([file]) => [file, readFileSync(file, "utf8")]));
for (const [file, anchor, line] of hooks) {
  const text = readFileSync(file, "utf8");
  if (text.includes(anchor)) writeFileSync(file, text.replace(anchor, `${line}${anchor}`));
  else console.log(`[probe] hook not placed: ${anchor.slice(0, 50)}`);
}
process.on("exit", () => originals.forEach((text, file) => writeFileSync(file, text)));

await inBrowser(async (j) => {
  j.page.on("console", (message) => { if (/^\[probe\] (menu|editCell|mode|cell)/u.test(message.text())) console.log(message.text().slice(0, 300)); });
  const session = await j.page.context().newCDPSession(j.page);
  const touch = async (type: "touchStart" | "touchMove" | "touchEnd", x?: number, y?: number) => session.send("Input.dispatchTouchEvent", { type, touchPoints: x === undefined ? [] : [{ x, y: y! }] });
  const centre = async (reference: string) => {
    const box = (await j.cell("Data", reference).boundingBox())!;
    return [box.x + box.width / 2, box.y + box.height / 2] as const;
  };
  const step = async (name: string, run: () => Promise<string>) => {
    try {
      console.log(`[probe] ${width} ${name}: ${await run()}`);
    } catch (error) {
      console.log(`[probe] ${width} ${name}: FAILED ${String(error).slice(0, 200)}`);
    }
    await j.shot(name);
  };
  const layout = async () =>
    j.page.evaluate(() => {
      const visible = (element: Element) => {
        const box = element.getBoundingClientRect();
        return box.width > 0 && box.height > 0 && getComputedStyle(element).visibility !== "hidden";
      };
      const scrollable = (element: Element) => {
        for (let parent = element.parentElement; parent; parent = parent.parentElement) {
          const style = getComputedStyle(parent);
          if (/(auto|scroll)/u.test(style.overflowX + style.overflowY) && (parent.scrollWidth > parent.clientWidth || parent.scrollHeight > parent.clientHeight)) return true;
        }
        return false;
      };
      const label = (element: Element) => (element.getAttribute("aria-label") || element.textContent?.trim() || element.getAttribute("title") || element.id || element.tagName).slice(0, 30);
      const controls = [...document.querySelectorAll('button, input, select, textarea, [role="button"], [role="tab"], [role="combobox"], [role="menuitem"]')].filter(visible);
      const small = controls.filter((element) => Math.min(element.getBoundingClientRect().width, element.getBoundingClientRect().height) < 44);
      const outside = controls.filter((element) => {
        const box = element.getBoundingClientRect();
        return (box.right > innerWidth + 1 || box.left < -1 || box.bottom > innerHeight + 1 || box.top < -1) && !scrollable(element);
      });
      return `page scrollWidth ${document.documentElement.scrollWidth}/${innerWidth}; controls ${controls.length}, under 44 px ${small.length} (${small.slice(0, 8).map((element) => `${label(element)} ${Math.round(element.getBoundingClientRect().width)}x${Math.round(element.getBoundingClientRect().height)}`).join("; ")}); outside with no scroller ${outside.length} (${outside.slice(0, 8).map(label).join("; ")})`;
    });
  await j.s.boot();
  await j.s.openViaPicker(workbook([{ name: "Data", cells: rowCells(Array.from({ length: 80 }, (_, row) => Array.from({ length: 12 }, (_, column) => row * 12 + column))) }]), "Touch.xlsx", 1, editorId);
  await j.page.waitForTimeout(3_000);
  await j.shot("after-open");
  console.log(`[probe] ${width} after open: grid visible ${await j.grid("Data").isVisible()}, notices ${JSON.stringify((await j.s.notices()).slice(-2))}`);
  const front = await j.grid("Data").isVisible();
  console.log(`[probe] ${width} grid in front without a tap: ${front}`);
  if (!front) await j.page.locator('[id^="mode-dock-tab-"][id$="framework.window.table"]').first().tap({ timeout: 15_000 });
  await j.grid("Data").waitFor({ timeout: 60_000 });
  await j.page.evaluate(() => {
    const seen: string[] = [];
    (window as unknown as { __events: string[] }).__events = seen;
    for (const type of ["pointerdown", "pointerup", "pointercancel", "touchstart", "touchend", "mousedown", "mouseup", "click", "dblclick", "contextmenu"])
      document.addEventListener(type, (event) => { const cell = (event.target as Element).closest?.('[role="gridcell"], [role="menu"]'); if (cell && seen.length < 60) setTimeout(() => seen.push(`${type}${event.defaultPrevented ? "(prevented)" : ""}${cell.getAttribute("role") === "menu" ? "@menu" : ""}`), 0); }, { capture: true });
  });
  const events = () => j.page.evaluate(() => (window as unknown as { __events: string[] }).__events.splice(0).join(" "));
  const targets = () => j.page.evaluate(() => [...document.querySelectorAll('button, [role="tab"], [id^="mode-dock-tab-"]')].filter((element) => element.getBoundingClientRect().width > 0)
    .filter((element) => /^(Close|Menu|Editor|Viewer|Worksheets?|Details|Source|Panel)\b/u.test((element.getAttribute("aria-label") || element.textContent || "").trim()))
    .map((element) => { const box = element.getBoundingClientRect(); return `${(element.getAttribute("aria-label") || element.textContent || "").trim().slice(0, 14)} ${Math.round(box.width)}x${Math.round(box.height)}`; }).join("; "));
  await j.page.evaluate(() => {
    new MutationObserver((records) => {
      for (const record of records) {
        if (record.type === "attributes") console.log(`[probe] mode ${(record.target as Element).getAttribute("data-cell-mode")} was ${record.oldValue}`);
        for (const [word, nodes] of [["added", record.addedNodes], ["removed", record.removedNodes]] as const)
          for (const node of nodes) if (node instanceof Element && (node.matches('[role="menu"]') || node.querySelector('[role="menu"]'))) console.log(`[probe] menu ${word} at ${Math.round(performance.now())}`);
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeOldValue: true, attributeFilter: ["data-cell-mode"] });
    for (const type of ["focusin", "focusout"]) document.addEventListener(type, (event) => { if ((event.target as Element).closest('[role="gridcell"]')) console.log(`[probe] cell ${type} ${(event.target as Element).tagName}`); }, { capture: true });
  });
  await step("layout after opening", layout);
  console.log(`[probe] ${width} shell targets: ${await targets()}`);
  await step("tap selects", async () => {
    await j.cell("Data", "B2").tap({ timeout: 20_000 });
    await j.page.waitForTimeout(1_500);
    return `selection reads ${await j.selection("Data")}`;
  });
  await step("double tap edits", async () => {
    const [x, y] = await centre("B2");
    for (let tap = 0; tap < 2; tap += 1) {
      await touch("touchStart", x, y);
      await touch("touchEnd");
      await j.page.waitForTimeout(90);
    }
    await j.page.waitForTimeout(2_000);
    console.log(`[probe] ${width} double tap events: ${await events()}`);
    return `focused ${await j.page.evaluate(() => `${document.activeElement?.tagName} mode=${document.activeElement?.closest('[role="gridcell"]')?.getAttribute("data-cell-mode")}`)}`;
  });
  await j.page.keyboard.press("Escape");
  await step("handle extends the selection", async () => {
    await j.cell("Data", "B2").tap();
    await j.page.waitForTimeout(1_500);
    const handles = j.owner("Data").locator("[data-table-selection-handle], [aria-label*='election']");
    const count = await handles.count();
    if (count === 0) return "no selection handle found";
    const box = (await handles.last().boundingBox())!;
    const [x, y] = await centre("C5");
    await touch("touchStart", box.x + box.width / 2, box.y + box.height / 2);
    for (let part = 1; part <= 6; part += 1) await touch("touchMove", box.x + ((x - box.x) * part) / 6, box.y + ((y - box.y) * part) / 6);
    await touch("touchEnd");
    await j.page.waitForTimeout(2_000);
    return `handle ${Math.round(box.width)}x${Math.round(box.height)} px; selection reads ${await j.selection("Data")}`;
  });
  await step("swipe scrolls without selecting", async () => {
    const before = await j.selection("Data");
    const top = () => j.scroller("Data").evaluate((element) => element.scrollTop);
    const from = await top();
    const [x, y] = await centre("B8");
    await touch("touchStart", x, y);
    for (let part = 1; part <= 8; part += 1) await touch("touchMove", x, y - 30 * part);
    await touch("touchEnd");
    await j.page.waitForTimeout(2_000);
    return `scrollTop ${from} -> ${await top()}; selection ${before} -> ${await j.selection("Data")}`;
  });
  await step("long press opens the menu", async () => {
    await j.scroller("Data").evaluate((element) => void (element.scrollTop = 0));
    await j.page.waitForTimeout(1_000);
    const [x, y] = await centre("B3");
    await events();
    await touch("touchStart", x, y);
    await j.page.waitForTimeout(900);
    await touch("touchEnd");
    await j.page.waitForTimeout(2_000);
    console.log(`[probe] ${width} long press events: ${await events()}`);
    return `menu items ${await j.page.getByRole("menuitem").count()}`;
  });
  await j.page.keyboard.press("Escape");
  await step("layout with a selection", layout);
  await step("toolbar swipes to its end", async () => {
    const button = j.page.getByRole("button", { name: /Clear formats/u }).first();
    if ((await button.count()) === 0) return "no Clear formats button";
    for (let swipe = 0; swipe < 8; swipe += 1) {
      const box = (await button.boundingBox())!;
      if (box.x >= 0 && box.x + box.width <= width) return `Clear formats on screen after ${swipe} swipes at ${Math.round(box.x)},${Math.round(box.y)} ${Math.round(box.width)}x${Math.round(box.height)}`;
      await touch("touchStart", width - 40, box.y + box.height / 2);
      for (let part = 1; part <= 8; part += 1) await touch("touchMove", width - 40 - 35 * part, box.y + box.height / 2);
      await touch("touchEnd");
      await j.page.waitForTimeout(700);
    }
    const box = (await button.boundingBox())!;
    return `still off screen at x=${Math.round(box.x)} of ${width}`;
  });
})("en", `touch-${width}`, out).catch((error) => console.log(`[probe] ${width} stopped: ${String(error).slice(0, 300)}`));

import { appendFileSync } from "node:fs";
/** ⚖️ The laws of the shell around the grid, checked in the real browser: one PASS or FAIL per fault of 23 December. Runs at 375 and 768 px (touch) and 1440 px (mouse) in English and German. */
const limited = async (j: any, name: string, seconds: number, run: () => Promise<string | void>) => { let timer: ReturnType<typeof setTimeout> | undefined; try { return await Promise.race([run(), new Promise<never>((_, refuse) => { timer = setTimeout(() => refuse(new Error(`took longer than ${seconds} s`)), seconds * 1000); })]); } finally { clearTimeout(timer); } };
export default async (j: any, { touch, centre, width, open }: any) => {
  const lines: string[] = [];
  const told = lines.push.bind(lines);
  lines.push = (line: string) => { appendFileSync(`/Users/ueli/.l/3f08/xlsx-work/shell/out/laws-progress.txt`, `${width} ${j.locale} ${line}\n`); return told(line); };
  const finger = width < 1000;
  const law = async (name: string, run: () => Promise<string | void>) => { if (await j.page.getByRole("menu").count()) { lines.push("  a menu was left open"); await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(300); } try { lines.push(`PASS ${name} ${(await limited(j, name, 150, run)) ?? ""}`); } catch (error) { lines.push(`FAIL ${name} ${String(error).slice(0, 300)}`); await j.shot(`FAIL-${name.replace(/\W+/gu, "-")}`); } };
  const must = (held: unknown, message: string) => { if (!held) throw new Error(message); };
  const wait = (ms: number) => j.page.waitForTimeout(ms);
  const tap = async (x: number, y: number) => { if (finger) { await touch("touchStart", x, y); await touch("touchEnd"); } else await j.page.mouse.click(x, y); };
  const top = () => j.scroller("Data").evaluate((e: Element) => { e.scrollTop = 0; e.scrollLeft = 0; });
  await law("the opened file is in front", async () => { const told = await open(); must(/grid visible true/u.test(told), told); });
  await law("every control of the grid is free and has its size", async () => {
    await j.s.clearNotices(); await wait(400); await tap(...(await centre("B2") as [number, number])); await wait(1000);
    const told = await j.page.evaluate((finger: boolean) => {
      const name = (e: Element) => (e.getAttribute("aria-label") || e.textContent || e.tagName).trim().slice(0, 24), bad: string[] = [];
      const visible = (e: Element) => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && getComputedStyle(e).visibility !== "hidden" && b.bottom > 0 && b.top < innerHeight && b.right > 0 && b.left < innerWidth; };
      const controls = [...document.querySelectorAll('[data-table-name-box], [data-table-formula-bar] input, [data-table-tools] > summary, [data-slot="window-pane-chrome-toggle"], [data-slot="window-engagement-quick-actions"] button, [data-slot="mode-dock-tab"] button, [data-slot="navbar"] button, [data-context-menu-trigger]')].filter(visible).filter((e) => !e.closest('[role="dialog"]'));
      for (const e of controls) {
        const b = e.getBoundingClientRect(), x = Math.min(innerWidth - 2, Math.max(1, b.x + b.width / 2)), on = document.elementFromPoint(x, b.y + b.height / 2);
        const row = e.closest('[data-slot="window-engagement-quick-actions"]')?.getBoundingClientRect();
        if (row && (x < row.left || x > row.right)) continue;
        if (!(e.contains(on) || on?.contains(e))) bad.push(`${name(e)} lies under ${on ? name(on) : "nothing"}`);
        if (finger && Math.min(b.width, b.height) < 43.5) bad.push(`${name(e)} ${Math.round(b.width)}x${Math.round(b.height)}`);
        if (e.scrollWidth > e.clientWidth + 2 && e.tagName === "BUTTON") bad.push(`${name(e)} is cut`);
      }
      for (const word of document.querySelectorAll('[data-icon-kind="text"]')) if (visible(word) && word.scrollWidth > word.clientWidth + 1) bad.push(`${word.textContent} is cut`);
      return { count: controls.length, bad };
    }, finger);
    must(told.bad.length === 0, told.bad.join("; ")); return `${told.count} controls`;
  });
  await law("the last format button can be reached and pressed", async () => {
    const last = j.page.locator('[data-slot="window-engagement-quick-actions"] button').last();
    for (let swipe = 0; swipe < 9; swipe += 1) {
      const box = (await last.boundingBox())!; if (box.x >= 0 && box.x + box.width <= width + 1) return `${swipe} swipes`;
      const row = (await j.page.locator('[data-slot="window-engagement-quick-actions"]').first().boundingBox())!, y = row.y + row.height / 2, from = Math.min(width, row.x + row.width) - 30;
      if (finger) { await touch("touchStart", from, y); for (let part = 1; part <= 8; part += 1) { await touch("touchMove", from - (row.width / 11) * part, y); await wait(16); } await touch("touchEnd"); } else { await j.page.mouse.move(from, y); await j.page.mouse.wheel(300, 0); }
      await wait(450);
    }
    must(false, "never comes on screen");
  });
  await law(finger ? "a double tap edits" : "a double click edits", async () => {
    await top(); await wait(400); await tap(...(await centre("A5") as [number, number])); await wait(900);
    const [x, y] = await centre("B2");
    if (finger) { await tap(x, y); await wait(90); await tap(x, y); } else await j.page.mouse.dblclick(x, y);
    await wait(1300);
    const mode = await j.page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.closest('[role="gridcell"]')?.getAttribute("data-cell-mode")}`);
    must(mode === "INPUT edit", mode); await j.page.keyboard.press("Escape"); await wait(400);
  });
  await law(finger ? "a long press opens the menu, which stays" : "a right click opens the menu", async () => {
    const [x, y] = await centre("B3");
    if (finger) { await touch("touchStart", x, y); await wait(800); await touch("touchEnd"); } else await j.page.mouse.click(x, y, { button: "right" });
    await wait(1200);
    const items = await j.page.locator('[role="menu"] [role^="menuitem"]').count(); must(items > 5, `${items} rows`);
    const raw = (await j.page.locator('[role="menu"] [role^="menuitem"]').allTextContents()).filter((text: string) => /mod\+|menu\.|shell-menu/u.test(text)); must(raw.length === 0, `raw text ${raw}`);
    const box = (await j.page.getByRole("menu").first().boundingBox())!; must(box.x >= -1 && box.x + box.width <= width + 1 && box.y >= -1, `menu at ${JSON.stringify(box)}`);
    await j.shot("menu"); await j.page.keyboard.press("Escape"); await wait(400);
    must((await j.page.locator('[role="menu"] [role^="menuitem"]').count()) === 0, "Escape leaves it open"); return `${items} rows`;
  });
  if (finger) await law("a handle pulls the selection over several cells", async () => {
    await top(); await wait(400); await tap(...(await centre("B2") as [number, number])); await wait(900);
    const handle = (await j.page.locator("[data-table-selection-handle]").last().boundingBox())!, goal = width < 600 ? "B6" : "C6", [a, b] = await centre(goal), [x, y] = [handle.x + handle.width / 2, handle.y + handle.height / 2];
    await touch("touchStart", x, y); for (let part = 1; part <= 8; part += 1) { await touch("touchMove", x + ((a - x) * part) / 8, y + ((b - y) * part) / 8); await wait(30); } await touch("touchEnd"); await wait(700);
    const told = await j.selection("Data"); must(told.startsWith(`B2:${goal}`), told); return told;
  });
  if (finger) await law("a swipe scrolls and selects nothing", async () => {
    const before = await j.selection("Data"), [x, y] = await centre("A8"), at = () => j.scroller("Data").evaluate((e: Element) => e.scrollTop), from = await at();
    await touch("touchStart", x, y); for (let part = 1; part <= 8; part += 1) { await touch("touchMove", x, y - 25 * part); await wait(16); } await touch("touchEnd"); await wait(900);
    must((await at()) > from + 50 && (await j.selection("Data")) === before, `${from} -> ${await at()}, ${before} -> ${await j.selection("Data")}`); await top();
  });
  await law("the page is not wider than the screen", async () => { const wide = await j.page.evaluate(() => document.documentElement.scrollWidth - innerWidth); must(wide <= 0, `${wide} px`); });
  await j.shot("end");
  return lines.join("\n");
};

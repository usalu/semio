/** 👆️ Tap, double tap and long press on a cell, with the whole event log. */
import { log } from "./log.ts";
export default async (j: any, { touch, centre }: any) => {
  const parts: string[] = [];
  const read = await log(j);
  const [x, y] = await centre("B2");
  const tap = async () => { await touch("touchStart", x, y); await touch("touchEnd"); };
  await tap(); await j.page.waitForTimeout(1200);
  parts.push(`== one tap\n${await read()}`);
  await tap(); await j.page.waitForTimeout(90); await tap(); await j.page.waitForTimeout(1500);
  parts.push(`== double tap: focused ${await j.page.evaluate(() => `${document.activeElement?.tagName} mode ${document.activeElement?.closest('[role="gridcell"]')?.getAttribute("data-cell-mode")}`)}\n${await read()}`);
  await j.shot("double-tap");
  await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(600); await read();
  const [a, b] = await centre("B3");
  await touch("touchStart", a, b); await j.page.waitForTimeout(900); await touch("touchEnd"); await j.page.waitForTimeout(1500);
  parts.push(`== long press: menus ${await j.page.getByRole("menu").count()} items ${await j.page.getByRole("menuitem").count()}\n${await read()}`);
  await j.shot("long-press");
  return parts.join("\n");
};

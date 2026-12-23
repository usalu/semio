/** ✋️ One long press on B3: who prevents the menu event, and what the gate of the grid sees. */
import { log } from "./log.ts";
export default async (j: any, { touch, centre }: any) => {
  const read = await log(j);
  await j.page.evaluate(() => {
    const w = window as any;
    if (w.__patched) return;
    w.__patched = true;
    const prevent = MouseEvent.prototype.preventDefault;
    MouseEvent.prototype.preventDefault = function () { if (this.type === "contextmenu") w.__put(`preventDefault contextmenu by ${new Error().stack?.split("\n").slice(2, 5).map((line) => line.trim().replace(/https?:\/\/[^/]+/u, "").slice(-110)).join(" < ")}`); return prevent.call(this); };
    for (const name of ["stopPropagation", "stopImmediatePropagation"] as const) { const old = MouseEvent.prototype[name]; MouseEvent.prototype[name] = function () { if (this.type === "contextmenu") w.__put(`${name} contextmenu`); return old.call(this); }; }
  });
  const [a, b] = await centre("B3");
  await touch("touchStart", a, b); await j.page.waitForTimeout(900); await touch("touchEnd"); await j.page.waitForTimeout(2500);
  return `menus ${await j.page.getByRole("menu").count()}\n${await read()}`;
};

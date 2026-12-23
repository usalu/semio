/** 🔘️ Drags the end handle of B2 to D6 with a log of the pointer events the handle gets and of its removal. */
export default async (j: any, { centre, touch, width }: any) => {
  await j.scroller("Data").evaluate((e: Element) => { e.scrollTop = 0; e.scrollLeft = 0; });
  await j.page.waitForTimeout(600);
  const [x, y] = await centre("B2");
  await touch("touchStart", x, y); await touch("touchEnd"); await j.page.waitForTimeout(1000);
  await j.page.evaluate(() => {
    const w = window as any; w.__h = [];
    if (w.__hOn) return; w.__hOn = true;
    const name = (t: any) => t.getAttribute?.("aria-label")?.slice(0, 30) ?? t.getAttribute?.("data-slot") ?? t.tagName;
    for (const type of ["pointerdown", "pointermove", "pointerup", "pointercancel", "gotpointercapture", "lostpointercapture"]) document.addEventListener(type, (e: any) => w.__h.push(`${type} ${name(e.target)} connected ${e.target.isConnected} ${Math.round(e.clientX)},${Math.round(e.clientY)}`), true);
  });
  const handle = (await j.page.locator("[data-table-selection-handle]").last().boundingBox())!;
  const [a, b] = await centre(width < 600 ? "C6" : "D6");
  const [hx, hy] = [handle.x + handle.width / 2, handle.y + handle.height / 2];
  await touch("touchStart", hx, hy);
  for (let part = 1; part <= 8; part += 1) { await touch("touchMove", hx + ((a - hx) * part) / 8, hy + ((b - hy) * part) / 8); await j.page.waitForTimeout(40); }
  await touch("touchEnd"); await j.page.waitForTimeout(800);
  return `selection ${await j.selection("Data")}\n${await j.page.evaluate(() => (window as any).__h.splice(0).join("\n"))}`;
};

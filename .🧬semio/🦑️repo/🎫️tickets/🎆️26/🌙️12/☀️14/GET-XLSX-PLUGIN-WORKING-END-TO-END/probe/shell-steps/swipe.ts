/** ↔️ Swipes the format row to its end and presses its last button; then drags the end handle, swipes the grid, and checks the selection. */
export default async (j: any, { centre, touch, width }: any) => {
  const parts: string[] = [];
  const [x, y] = await centre("B2");
  await touch("touchStart", x, y); await touch("touchEnd"); await j.page.waitForTimeout(1000);
  const last = j.page.locator('[id$="/clear"], [aria-label="Clear formats"], [aria-label="Formate löschen"]').first();
  let swipes = 0;
  for (; swipes < 9; swipes += 1) {
    const box = (await last.boundingBox())!;
    if (box.x >= 0 && box.x + box.width <= width + 1) break;
    const line = box.y + box.height / 2;
    await touch("touchStart", width - 40, line);
    for (let part = 1; part <= 8; part += 1) { await touch("touchMove", width - 40 - (width / 12) * part, line); await j.page.waitForTimeout(16); }
    await touch("touchEnd"); await j.page.waitForTimeout(500);
  }
  parts.push(`last format button reached after ${swipes} swipes: ${JSON.stringify(await last.boundingBox())}`);
  await j.shot("toolbar-end");
  const handle = (await j.page.locator("[data-table-selection-handle]").last().boundingBox())!;
  const [a, b] = await centre(width < 600 ? "C5" : "D5");
  await touch("touchStart", handle.x + 8, handle.y + 8);
  for (let part = 1; part <= 6; part += 1) { await touch("touchMove", handle.x + 8 + ((a - handle.x - 8) * part) / 6, handle.y + 8 + ((b - handle.y - 8) * part) / 6); await j.page.waitForTimeout(16); }
  await touch("touchEnd"); await j.page.waitForTimeout(900);
  const selected = await j.selection("Data");
  const top = () => j.scroller("Data").evaluate((e: Element) => e.scrollTop);
  const from = await top();
  const [c, d] = await centre("B8");
  await touch("touchStart", c, d);
  for (let part = 1; part <= 8; part += 1) { await touch("touchMove", c, d - 30 * part); await j.page.waitForTimeout(16); }
  await touch("touchEnd"); await j.page.waitForTimeout(1200);
  parts.push(`handle: ${selected}; swipe: scrollTop ${from} -> ${await top()}, selection ${await j.selection("Data")}`);
  await j.scroller("Data").evaluate((e: Element) => { e.scrollTop = 0; });
  return parts.join("\n");
};

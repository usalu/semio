/** 🎛️ Opens and closes Window Options, Actions and Utilities by touch or mouse and tells what each did. */
export default async (j: any, { touch, width }: any) => {
  const parts: string[] = [];
  const chips = () => j.page.locator('[data-slot="window"]').filter({ has: j.page.locator("[data-cell-grid]") }).locator('[data-slot="window-pane-chrome-toggle"]');
  for (let index = 0; index < await chips().count(); index += 1) {
    const chip = chips().nth(index);
    const name = (await chip.textContent())?.trim(), box = (await chip.boundingBox())!, before = await chip.getAttribute("aria-expanded");
    const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
    if (width < 1000) { await touch("touchStart", x, y); await touch("touchEnd"); } else await j.page.mouse.click(x, y);
    await j.page.waitForTimeout(900);
    parts.push(`${name}: expanded ${before} -> ${await chips().nth(index).getAttribute("aria-expanded")} disabled ${await chips().nth(index).isDisabled()}`);
    await j.shot(`pane-${index}`);
    if ((await chips().nth(index).getAttribute("aria-expanded")) === "true") { await chips().nth(index).click({ force: true }); await j.page.waitForTimeout(500); }
  }
  return parts.join("\n");
};

import { expect } from "@playwright/test";
import type { Locator } from "playwright";

export async function focusBoardOutlineOption(board: Locator, id: string): Promise<Locator> {
  const outline = board.locator("[data-canvas-outline]").getByRole("listbox");
  await outline.focus({ timeout: 120_000 });
  const options = outline.getByRole("option");
  const rows = () => options.evaluateAll(items => items.map(item => ({
    id: item.getAttribute("data-outline-target"),
    position: Number(item.getAttribute("aria-posinset")),
    total: Number(item.getAttribute("aria-setsize")),
  })));
  const firstPosition = async () => (await rows())[0]?.position ?? 0;
  let page = await rows();
  while (page[0] && page[0].position > 1) {
    const previous = page[0].position;
    await outline.press("PageUp");
    await expect.poll(firstPosition).toBeLessThan(previous);
    page = await rows();
  }
  let index = page.findIndex(row => row.id === id);
  while (index < 0 && page.at(-1) && page.at(-1)!.position < page.at(-1)!.total) {
    const previous = page[0]!.position;
    await outline.press("PageDown");
    await expect.poll(firstPosition).toBeGreaterThan(previous);
    page = await rows();
    index = page.findIndex(row => row.id === id);
  }
  if (index < 0) throw new Error("Missing Board outline target " + id);
  await outline.press("Home");
  for (let step = 0; step < index; step += 1) await outline.press("ArrowDown");
  await expect.poll(() => outline.evaluate(list => {
    const active = list.getAttribute("aria-activedescendant");
    return active ? list.ownerDocument.getElementById(active)?.getAttribute("data-outline-target") : null;
  })).toBe(id);
  return outline;
}

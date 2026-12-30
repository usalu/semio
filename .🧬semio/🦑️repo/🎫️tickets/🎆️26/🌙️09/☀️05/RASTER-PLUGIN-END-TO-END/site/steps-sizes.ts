/** 📏️ Which picture sizes arrive as a layer, each on a fresh layer stack. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void, state: () => Promise<string>) => {
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  const count = () => page.evaluate(`JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]').getAttribute("data-layers-json")).length`) as Promise<number>;
  for (const size of [256, 384, 512]) {
    const before = await count();
    await page.evaluate(`window.__h.importImage(${size}, ${size}, "image/png")`);
    await page.waitForTimeout(12000);
    say(size + "x" + size, "layers", before, "->", await count(), await state());
  }
};

/** ⚡️ Switch tool and press the paint key with no pause: the key must wait its turn and then paint. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void) => {
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  const editor = page.locator('[data-surface-id$=":raster-composite"]').getByRole("application").first();
  const painted = () => page.evaluate(`(async () => { window.__h.out.length = 0; const f = await window.__h.exportAs("PNG"); const i = await window.__h.pixels(f[1]); let n = 0; for (let s = 3; s < i.d.length; s += 4) if (i.d[s]) n++; return n; })()`);
  for (const key of ["Enter", "Space"]) {
    await editor.focus();
    await page.keyboard.press("e");
    await page.waitForTimeout(3000);
    const before = await painted();
    await editor.focus();
    for (let i = 0; i < 15; i++) await page.keyboard.press("ArrowRight");
    await page.keyboard.press("b");
    await page.keyboard.press(key);
    await page.waitForTimeout(8000);
    say(key, "painted pixels before", before, "after", await painted());
  }
};

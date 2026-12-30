import type { Page } from "playwright";

/** 📲 Verifies the selected example through the browser's visible shell controls. */
export async function assertPackedExampleV1(page: Page, expected: string, touch: boolean, timeout: number): Promise<void> {
  const picker = page.locator('[id="playground.navbar.fixture"]');
  const panel = page.locator('[id="ui.mobilePanel.toggle"]');
  let openedPanel = false;
  try {
    if (touch && !await picker.isVisible()) {
      await panel.waitFor({ state: "visible", timeout });
      if (await panel.getAttribute("aria-pressed") !== "true") {
        await panel.tap({ timeout });
        openedPanel = true;
      }
      const app = page.locator('button[data-tab-id="framework.mobile.app"]');
      await app.waitFor({ state: "visible", timeout });
      if (!await picker.isVisible()) await app.tap({ timeout });
    }
    await picker.waitFor({ state: "visible", timeout });
    await page.waitForFunction(label => document.getElementById("playground.navbar.fixture")?.textContent?.trim() === label, expected, { timeout });
  } catch (cause) {
    const actual = await page.evaluate(() => {
      const picker = document.getElementById("playground.navbar.fixture");
      const panel = document.getElementById("ui.mobilePanel.toggle");
      return {
        label: picker?.textContent?.trim() ?? null,
        accessibleName: picker?.getAttribute("aria-label") ?? null,
        panelOpen: panel?.getAttribute("aria-pressed") ?? null,
        panelTabs: Array.from(document.querySelectorAll("button[data-tab-id]"), element => element.getAttribute("data-tab-id")).slice(0, 20),
        viewport: innerWidth,
        locale: document.documentElement.lang,
      };
    }).catch(() => undefined);
    throw new Error("Example picker failed " + JSON.stringify({ expected, actual }), { cause });
  } finally {
    if (openedPanel && await panel.isVisible() && await panel.getAttribute("aria-pressed") === "true") await panel.tap({ timeout });
  }
}

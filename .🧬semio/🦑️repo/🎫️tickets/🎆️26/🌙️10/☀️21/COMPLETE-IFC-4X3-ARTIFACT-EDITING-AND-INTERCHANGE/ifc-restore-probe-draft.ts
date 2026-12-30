/** 📚️ Restores the latest saved revision through the candidate's active draft controls. */
import type { Page } from "playwright";

export async function restoreProbeDraft(page: Page): Promise<void> {
  await page.locator("#draft-resume").click();
  if (await page.locator("#draft-chooser").count()) {
    await page.locator("#draft-documents option").first().waitFor({ state: "attached" });
    await page.locator("#draft-documents").selectOption({ index: 0 });
    await page.locator("#draft-revisions option").first().waitFor({ state: "attached" });
    await page.locator("#draft-revisions").selectOption({ index: 0 });
    await page.locator("#draft-open").click();
    const confirmation = page.locator("#draft-replace-accept");
    if (await confirmation.isVisible()) await confirmation.click();
  }
  await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent?.startsWith("Local draft restored"));
}

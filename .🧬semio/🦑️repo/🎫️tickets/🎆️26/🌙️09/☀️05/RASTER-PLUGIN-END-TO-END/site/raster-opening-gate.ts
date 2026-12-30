import type { Page } from "playwright";

/** 🚪️ Waits for the visible document-opening cover to retire. */
export async function waitForDocumentOpening(page: Page, timeout: number): Promise<void> {
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout });
}

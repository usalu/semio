import { chromium } from "@playwright/test";
import { join } from "node:path";
import type { Page } from "playwright";
export const URL_ = process.env.SOURCING_URL ?? "http://127.0.0.1:6391/";
export const shots = join(import.meta.dir, "🗑️generated", "fixes");
export const faults: string[] = [];
export async function launch(opts: { locale: string; width: number; height: number; touch?: boolean }, browser: any) {
  const context = await browser.newContext({ locale: opts.locale, viewport: { width: opts.width, height: opts.height }, hasTouch: opts.touch, isMobile: opts.touch, acceptDownloads: true });
  const page = await context.newPage();
  const tag = `${opts.locale}`;
  page.on("pageerror", e => faults.push(`[${tag}] pageerror ${e.message.slice(0, 300)}`));
  page.on("console", m => { if (m.type() === "error") faults.push(`[${tag}] console ${m.text().slice(0, 300)}`); });
  return { context, page };
}
export async function boot(page: Page, timeout = 240_000) {
  await page.goto(URL_, { waitUntil: "commit", timeout: 60_000 });
  await page.locator("tbody tr[data-row-id]").first().waitFor({ state: "visible", timeout });
  await page.waitForTimeout(4000);
  await page.getByRole("button", { name: /^(Skip|Überspringen)/u }).first().click({ timeout: 2500 }).catch(() => undefined);
  await page.waitForTimeout(1500);
}
export const shot = (page: Page, name: string) => page.screenshot({ path: join(shots, name + ".png") });
export const ids = (page: Page, sel = "button, [role=tab], [role=treeitem], [role=menuitem]") => page.evaluate(s => [...document.querySelectorAll(s)].map(e => `${e.id}|${(e as HTMLElement).innerText?.replace(/\s+/g, " ").slice(0, 40)}|${e.getAttribute("aria-label") ?? ""}`).filter(x => x.length > 3), sel);
export { chromium };

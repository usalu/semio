import assert from "node:assert/strict";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browser = await chromium.launch({ channel: process.argv[3] });
const selectedLocale = process.env.SEMIO_PAGES_INSPECTION_LOCALE;
assert.ok(selectedLocale === undefined || ["en-US", "de-DE"].includes(selectedLocale));
const editors = ["block2d", "block3d", "block5d"];
try {
  for (const [locale, panel] of [["en-US", "Inspection"], ["de-DE", "Inspektion"]] as const) {
    if (selectedLocale !== undefined && locale !== selectedLocale) continue;
    for (const route of editors) {
      const context = await browser.newContext({ locale, viewport: { width: 1440, height: 900 } });
      try {
        const page = await context.newPage();
        const refusals: string[] = [];
        const warnings: string[] = [];
        page.on("pageerror", error => refusals.push(error.message));
        page.on("console", event => {
          const message = event.text();
          if (["error", "warning"].includes(event.type()) && warnings.length < 20) warnings.push(message);
          if (message.includes("framework.panel.inspection") && message.includes("guest UI patch refused")) refusals.push(message);
        });
        try {
          assert.ok((await page.goto(new URL(`/${route}/`, origin).href))?.ok());
          await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
          await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
          const section = page.locator(`[data-tree-window-key="${route}-play-inspector.summary"]`);
          const button = page.getByRole("button", { name: panel, exact: true });
          if (!await section.isVisible()) await button.click({ timeout: 10_000 });
          const name = section.getByRole("textbox", { name: "Name", exact: true });
          await name.waitFor({ timeout: 15_000 });
          assert.ok(await name.isEditable());
          assert.ok((await name.inputValue()).trim().length > 0);
          if (route === "block3d" && locale === "en-US") {
            await section.getByRole("combobox", { name: "Representation", exact: true }).waitFor({ timeout: 10_000 });
          }
          assert.deepEqual(refusals, []);
          console.log(`${route} ${locale}: the real inspection controls have accessible names`);
        } catch (error) {
          const state = await page.locator("body").innerText({timeout: 2000}).catch(() => "");
          console.error(JSON.stringify({ route, locale, refusals, warnings, state: state.slice(0, 1200), controls: await page.getByRole("textbox").count() }));
          throw error;
        }
      } finally { await context.close(); }
    }
  }
} finally { await browser.close(); }

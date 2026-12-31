/** 👁️ Reveals one hidden occurrence while its temporary preview is absent. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { candidate, closeStaticSite, exactExport, inventory, openFixture, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import contract from "./IFC-SELECTED-HIDDEN-SIBLING-CASE.json";
import schema from "./IFC-SELECTED-HIDDEN-SIBLING-CASE.schema.json";

test("Show selection restores a temporarily absent hidden body while its sibling stays hidden", async () => {
  expect(new Ajv({ strict: true }).validate(schema, contract)).toBe(true);
  if (process.env.IFC_POC_TEST_MANIFEST) expect((await inventory()).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    for (const row of contract.cases) {
      const language = row.language as "en" | "de";
      const page = await browser.newPage({ acceptDownloads: true });
      page.setDefaultTimeout(30000);
      const original = await openFixture(page, origin, row.fixture, language);
      page.setDefaultTimeout(15000);
      const status = '#selected-preview + [role="status"]';
      const load = async () => {
        await page.locator("#selected-preview:enabled").click();
        await page.waitForFunction(({ selector, value }) => document.querySelector(selector)?.textContent === value,
          { selector: status, value: language === "en" ? "Body loaded." : "Körper geladen." });
      };
      const hide = async () => {
        await page.locator("#hide-selection:enabled").click();
        await page.locator('#hide-selection[aria-pressed="true"]:enabled').waitFor();
      };
      await selectProduct(page, row.sibling);
      await hide();
      await selectProduct(page, row.product);
      await load();
      await hide();
      await selectProduct(page, row.next);
      await load();
      await selectProduct(page, row.sibling);
      await page.locator('#hide-selection[aria-pressed="true"]:enabled').click();
      await page.locator('#hide-selection[aria-pressed="false"]:enabled').waitFor();
      await selectProduct(page, row.product);
      expect(await page.locator("#selected-preview").isDisabled()).toBe(true);
      await selectProduct(page, row.sibling);
      await hide();
      await selectProduct(page, row.product);
      expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
      expect(await page.locator("#selected-preview").isDisabled()).toBe(true);
      const show = page.locator("#hide-selection");
      expect(await show.textContent()).toBe(language === "en" ? "Show selection" : "Auswahl einblenden");
      expect(await show.isEnabled()).toBe(true);
      const keyboard = process.env.IFC_SHOW_BODY_KEYBOARD_FOCUS === "1";
      if (keyboard) {
        await show.focus();
        await page.keyboard.press("Enter");
      } else {
        await show.click();
      }
      await page.locator("#selected-preview:enabled").waitFor();
      if (keyboard) {
        await page.waitForFunction(() => document.activeElement?.id === "selected-preview", null, { timeout: 3500 });
        expect(await page.evaluate(() => document.activeElement?.id)).toBe("selected-preview");
      }
      expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
      expect(await show.getAttribute("aria-pressed")).toBe("false");
      await load();
      expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
      await selectProduct(page, row.sibling);
      expect(await page.locator("#hide-selection").getAttribute("aria-pressed")).toBe("true");
      expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
      expect(await page.locator("#show-hidden").isVisible()).toBe(true);
      expect(await exactExport(page)).toEqual(original);
      await page.close();
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

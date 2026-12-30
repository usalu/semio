/** 🧭️ Navigate both ways between the official IFC4.3 slab and its retained native openings. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import plan from "./ifc-slab-opening-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const source = await readFile(plan.fixture);

for (const language of ["en", "de"] as const) {
  test("slab opening navigation retains source in " + language, async () => {
    const { server, origin } = await serveStaticSite(candidate);
    const browser = await chromium.launch();
    try {
      const page = await browser.newPage({ acceptDownloads: true });
      page.setDefaultTimeout(5000);
      await page.goto(origin);
      await page.locator("#language").selectOption(language);
      const file = page.locator("#file");
      await file.waitFor({ state: "visible" });
      await file.setInputFiles({ name: "slab-openings.ifc", mimeType: "application/x-ifc", buffer: source });
      const search = page.locator("#entity-search"), entity = page.locator("#entity");
      const query = "#" + plan.host;
      await entity.selectOption(plan.host);
      await search.fill(query);
      await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
      const nav = page.locator("#slab-opening-navigation");
      await nav.waitFor({ state: "visible" });
      expect(await nav.locator("[data-slab-opening-select]").count()).toBe(2);
      expect(await nav.locator("#slab-opening-navigation-page").textContent()).toBe("1–2 / 2");
      const title = language === "en" ? "Inspect slab opening" : "Deckenöffnung prüfen";
      const host = (language === "en" ? "Select slab" : "Decke auswählen") + " #" + plan.host;
      for (const id of [plan.cases[0]!.opening, plan.cases[1]!.opening, plan.cases[0]!.opening]) {
        const button = nav.locator('[data-slab-opening-select="' + id + '"]');
        await button.focus();
        await button.press("Enter");
        expect(await entity.inputValue()).toBe(id);
        expect(await search.inputValue()).toBe(query);
        expect(await entity.evaluate(node => document.activeElement === node)).toBe(true);
        const summary = page.getByText(title, { exact: true });
        await summary.focus();
        await summary.press("Enter");
        const hostButton = page.getByRole("button", { name: host, exact: true });
        await hostButton.waitFor({ state: "visible" });
        await hostButton.focus();
        await hostButton.press("Enter");
        expect(await entity.inputValue()).toBe(plan.host);
        expect(await entity.evaluate(node => document.activeElement === node)).toBe(true);
        await nav.waitFor({ state: "visible" });
      }
      expect(await page.locator("#undo").isEnabled()).toBe(false);
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      expect(await readFile((await download.path())!)).toEqual(source);
    } finally {
      await browser.close();
      await closeStaticSite(server);
    }
  }, 30_000);
}

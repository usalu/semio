/** 🔎 Finds rendered siblings in bounded earlier-edition previews. */
import { chromium } from "playwright";
import { candidate, closeStaticSite, inventory, openFixture, rows, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";

const { server, origin } = await serveStaticSite(candidate);
const browser = await chromium.launch();
try {
  for (const row of rows) {
    const page = await browser.newPage();
    page.setDefaultTimeout(10000);
    await openFixture(page, origin, row.file);
    const siblings = [];
    for (const id of [row.prior, row.next, row.id]) {
      await selectProduct(page, id);
      siblings.push({ id, hide: await page.locator("#hide-selection").isEnabled(), load: await page.locator("#selected-preview").isVisible() });
    }
    await page.locator("#entity-search").fill("");
    const list = await page.locator("#entity option").evaluateAll(options => options.filter(o => !o.disabled).slice(0, 7).map(o => [+o.value, o.textContent]));
    for (const [id,label] of list) {
      if (!id) continue;
      await selectProduct(page, id);
      siblings.push({ id,label,hide:await page.locator("#hide-selection").isEnabled() });
    }
    console.log(JSON.stringify({ pin: (await inventory()).sha256, edition: row.edition, siblings }));
    await page.close();
  }
} finally {
  await browser.close();
  await closeStaticSite(server);
}

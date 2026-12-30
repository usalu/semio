/** 🏢 Reads native slab opening dimensions and relationships without editing the exchange file. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import plan from "./ifc-slab-opening-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("inspects both slab voids in the official IFC4.3 fixture without changing source bytes", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const source = await readFile(plan.fixture);
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "slab-openings.ifc", mimeType: "application/x-ifc", buffer: source });
    const details = page.locator("#opening-authoring"), shown = details.locator("#slab-opening-preview");
    const display = (name: string) => shown.locator("[data-slab-opening='" + name + "']");
    for (const opening of plan.cases) {
      await page.locator("#entity").selectOption(opening.opening);
      const summary = page.getByText("Inspect slab opening", { exact: true });
      await summary.focus();
      await summary.press("Enter");
      await shown.waitFor({ state: "visible" });
      const host = display("host");
      const hostLink = host.getByRole("button", { name: "Select slab #" + plan.host, exact: true });
      const hostLinkCount = await hostLink.count();
      expect(await host.textContent()).toBe((hostLinkCount ? "Select slab " : "") + "#" + plan.host);
      expect(await display("relation").textContent()).toBe("#" + opening.relation);
      expect(await display("shape").textContent()).toBe(opening.shape);
      expect(await display("type").textContent()).toBe(opening.type);
      expect(await display("placement").textContent()).toBe("Independently placed");
      for (const [dimension, value] of Object.entries(opening.dimensions)) {
        expect(await display(dimension).isVisible()).toBe(true);
        expect(Number(await display(dimension).textContent())).toBe(value);
      }
      expect(await details.getByRole("button").count()).toBe(hostLinkCount);
      expect(await details.locator("form:visible").count()).toBe(0);
      expect(await page.locator("#undo").isEnabled()).toBe(false);
    }
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);

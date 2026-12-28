import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the official grid placement is rendered and its column can be highlighted", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"));
    const viewport = page.locator("#view"), selector = page.locator("#entity"), status = page.locator("#status");
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Ready"));
    expect(await status.textContent()).toContain("1 diagnostics");
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    const baseline = await viewport.screenshot();
    await selector.selectOption("293");
    expect(await selector.locator("option:checked").textContent()).toContain("IFCCOLUMN");
    let highlighted = baseline;
    for (let frame = 0; frame < 20 && highlighted.equals(baseline); frame++) highlighted = await viewport.screenshot();
    expect(highlighted).not.toEqual(baseline);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

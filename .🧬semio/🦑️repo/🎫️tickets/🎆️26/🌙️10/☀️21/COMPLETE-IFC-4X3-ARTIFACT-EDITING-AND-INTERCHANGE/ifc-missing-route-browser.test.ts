import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-missing-route.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("an unknown deep link can return to the Pages editor without loading broken assets", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
    const assetRequests: string[] = [];
    page.on("request", request => { if (request.resourceType() === "script") assetRequests.push(request.url()); });
    const result = await page.goto(origin + vector.missing);
    expect(result?.status()).toBe(vector.status);
    expect(await page.getByRole("heading", { name: vector.heading.en }).isVisible()).toBe(true);
    expect(await page.getByRole("heading", { name: vector.heading.de }).isVisible()).toBe(true);
    expect(assetRequests).toEqual([]);
    await page.getByRole("link", { name: vector.home }).click();
    expect(page.url()).toBe(origin + "/");
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(vector.sample);
    expect(await page.locator("#name").inputValue()).toBe("Demo Wall");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

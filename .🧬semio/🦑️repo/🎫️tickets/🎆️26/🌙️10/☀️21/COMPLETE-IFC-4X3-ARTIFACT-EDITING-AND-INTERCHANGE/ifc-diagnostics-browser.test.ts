import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeIfcTexturePreviewFixture } from "./ifc-texture-preview-fixture.ts";
import vector from "./ifc-diagnostics-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the viewport explains a real unsupported texture with its IFC identities", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    const diagnostic = page.locator("#diagnostics");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    expect(await diagnostic.isVisible()).toBe(false);
    await page.locator("#file").setInputFiles({ name: "transformed-texture.ifc", mimeType: "application/x-ifc", buffer: await makeIfcTexturePreviewFixture({ preserveTransform: true }) });
    await page.locator("#entity").selectOption(vector.typeId);
    await page.locator("#type-preview").click();
    await diagnostic.locator("summary").click({ timeout: 5000 });
    const detail = diagnostic.locator("li").filter({ hasText: vector.code });
    const content = await detail.textContent();
    for (const reference of vector.references) expect(content).toContain(reference);
    await page.locator("#language").selectOption("de");
    expect(await diagnostic.locator("summary").textContent()).toContain(vector.germanLabel);
    expect(await detail.isVisible()).toBe(true);
    await page.locator("#type-preview").click();
    expect(await diagnostic.locator("li").filter({ hasText: vector.code }).count()).toBe(0);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

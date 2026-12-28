import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-blank-editions.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("a new blank document starts in the explicitly selected IFC edition", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    const edition = page.locator("#new-edition"), create = page.locator("#new-document");
    expect(await edition.inputValue({ timeout: 5000 })).toBe("");
    expect(await create.isDisabled()).toBe(true);
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#name").fill("Previous session");
    await page.locator("#apply").click();
    let replacesEditedSample = true;
    for (const { schema, title } of vector.editions) {
      await edition.selectOption(schema);
      await create.click();
      if (replacesEditedSample) {
        await page.locator("#replace-model").waitFor({ state: "visible" });
        await page.locator("#replace-model-confirm").click();
        replacesEditedSample = false;
      }
      await page.waitForFunction(expected => document.querySelector("h1")?.textContent === expected && document.querySelector("#status")?.textContent?.startsWith("No supported geometry"), title);
      expect(await page.locator("#entity option").count()).toBe(0);
      expect(await page.locator("#undo").isDisabled()).toBe(true);
      expect(await page.locator("#document-name").inputValue()).toBe(vector.name);
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      const bytes = await readFile((await saved.path())!);
      expect(bytes.toString()).toContain(`FILE_SCHEMA(('${schema}'));`);
      expect(bytes.toString()).not.toContain("Previous session");
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-blank-" + schema + ".ifc"), bytes);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

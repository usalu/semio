import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("editing IFC document and product names changes only the two source tokens", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    const sample = await readFile(join(directory, "wall.ifc"), "utf8");
    const source = "\uFEFF" + sample.replace("FILE_NAME(", "FILE_NAME(/* title */ ")
      .replace("DATA;", "DATA;\n/* Projekt 🧱 */").replaceAll("\n", "\r\n");
    const titled = source.replace("'wall.ifc'", "'Revised model title'");
    const renamed = titled.replace("'Demo Wall'", "'Renamed occurrence'");
    await page.locator("#file").setInputFiles({ name: "original.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source) });
    await page.locator("#entity").selectOption("16");
    await page.locator("#metadata summary").click();
    const save = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      expect(saved.suggestedFilename()).toBe("original.ifc");
      return readFile((await saved.path())!);
    };
    await page.locator("#document-name").fill("Revised model title");
    await page.locator("#document-apply").click();
    expect(await save()).toEqual(Buffer.from(titled));
    await page.locator("#name").fill("Renamed occurrence");
    await page.locator("#apply").click();
    expect(await save()).toEqual(Buffer.from(renamed));
    await page.locator("#undo").click();
    expect(await save()).toEqual(Buffer.from(titled));
    await page.locator("#undo").click();
    expect(await save()).toEqual(Buffer.from(source));
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

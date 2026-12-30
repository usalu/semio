import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { unzipSync, zipSync } from "fflate";
import vector from "./ifc-zip.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("opening IFCZIP edits its native STEP document and preserves it when another archive is refused", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const data = await readFile(join(directory, "wall.ifc"));
    const archive = (members: Record<string, Uint8Array>) => Buffer.from(zipSync(members));
    const input = page.locator("#file"), entity = page.locator("#entity"), name = page.locator("#name");
    await input.setInputFiles({ name: "transfer.ifczip", mimeType: "application/zip", buffer: archive({ [vector.name]: data }) });
    await entity.selectOption("16", { timeout: 5000 });
    expect(await name.inputValue()).toBe("Demo Wall");
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      expect(saved.suggestedFilename()).toBe(vector.name);
      return readFile((await saved.path())!);
    };
    expect(await download()).toEqual(data);
    await name.fill("Recovered archive wall");
    await page.locator("#apply").click();
    const edited = await download();
    expect(edited.toString()).toBe(data.toString().replace("'Demo Wall'", "'Recovered archive wall'"));
    await input.setInputFiles({ name: "two-models.ifczip", mimeType: "application/zip",
      buffer: archive({ [vector.name]: data, "another.ifc": data }) });
    await page.locator("#replace-model-confirm").click({timeout:5000});
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Could not open IFCZIP"));
    expect(await name.inputValue()).toBe("Recovered archive wall");
    expect(await download()).toEqual(edited);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

test("the browser packages the exact edited native IFC as a single deflated member", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    const source = await readFile(join(directory, "wall.ifc"));
    const input = page.locator("#file");
    await input.setInputFiles({ name: vector.name, mimeType: "application/x-ifc", buffer: source });
    await page.locator("#entity").selectOption("16");
    await page.locator("#name").fill("Compressed IFC wall");
    await page.locator("#apply").click();
    const compress = page.locator("#export-zip");
    await compress.waitFor({ timeout: 5000 });
    const saveArchive = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), compress.click()]);
      expect(saved.suggestedFilename()).toBe(vector.name.replace(/\.ifc$/i, ".ifczip"));
      return readFile((await saved.path())!);
    };
    const bytes = await saveArchive();
    expect(bytes.readUInt16LE(8)).toBe(8);
    const members = unzipSync(bytes);
    expect(Object.keys(members)).toEqual([vector.name]);
    expect(Buffer.from(members[vector.name]!).toString()).toBe(source.toString().replace("Demo Wall", "Compressed IFC wall"));
    expect(await saveArchive()).toEqual(bytes);
    await input.setInputFiles({ name: "return.ifczip", mimeType: "application/zip", buffer: bytes });
    await page.locator("#entity").selectOption("16");
    expect(await page.locator("#name").inputValue()).toBe("Compressed IFC wall");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

/** 🪵 Verifies reversible native replacement of an occurrence's direct material. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-material-reassign-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("replaces a direct bare IFC material with new and existing records without rerasterization", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const relation = (bytes: Buffer) => bytes.toString().match(new RegExp("#" + plan.association + "=IFCRELASSOCIATESMATERIAL[^;]*;", "u"))?.[0];
    const form = page.locator("#create-material-assignment"), view = page.locator("#view");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(String(plan.product));
    await page.locator("#inspect-materials").click();
    const beforePreview = await captureIfcViewport(view);
    await form.locator("summary").click();
    await page.locator("#material-create-name").fill(plan.originalName);
    await page.locator("#material-create-apply").click();
    const original = await save();
    const firstAssociation = relation(original)!;
    expect(firstAssociation.endsWith(",#" + plan.originalMaterial + ");")).toBe(true);
    await form.locator("summary").getByText("Replace material", { exact: true }).click({ timeout: 3000 });
    await page.locator("#material-create-name").fill(plan.nextName);
    await page.locator("#material-create-apply").click();
    const replaced = await save();
    expect(relation(replaced)).toBe(firstAssociation.replace(",#" + plan.originalMaterial + ");", ",#" + plan.nextMaterial + ");"));
    expect(replaced.toString()).toContain("#" + plan.originalMaterial + "=IFCMATERIAL('" + plan.originalName + "'");
    expect(replaced.toString()).toContain("#" + plan.nextMaterial + "=IFCMATERIAL('" + plan.nextName + "'");
    expect(await captureIfcViewport(view)).toEqual(beforePreview);
    await form.locator("summary").getByText("Replace material", { exact: true }).click();
    await page.locator("#material-source").selectOption("existing");
    expect(await page.locator("#material-create-existing option").allTextContents()).not.toContain(plan.nextName + " · #" + plan.nextMaterial);
    await page.locator("#material-create-existing").selectOption(String(plan.originalMaterial));
    await page.locator("#material-create-apply").click();
    const switchedBack = await save();
    expect(relation(switchedBack)).toBe(firstAssociation);
    expect(switchedBack.toString()).toContain("#" + plan.nextMaterial + "=IFCMATERIAL('" + plan.nextName + "'");
    expect(await captureIfcViewport(view)).toEqual(beforePreview);
    await page.locator("#undo").click();
    expect(await save()).toEqual(replaced);
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    await page.locator("#redo").click();
    expect(await save()).toEqual(replaced);
    if (process.env.IFC_CAPTURE_MATERIAL_REASSIGN === "1") {
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-material-reassign-browser.ifc"), replaced);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);

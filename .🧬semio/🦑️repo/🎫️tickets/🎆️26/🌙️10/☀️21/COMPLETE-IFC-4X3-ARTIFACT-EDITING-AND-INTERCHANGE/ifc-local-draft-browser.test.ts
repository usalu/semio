import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { restoreProbeDraft } from "./ifc-restore-probe-draft.ts";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-local-draft-browser.json";
import editions from "./ifc-edition-preview.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("an explicit local IFC draft restores model bytes and redo history after reload", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    const selectLanguage = () => page.locator("#language").selectOption("en");
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const saveDraft = async () => {
      await page.locator("#draft-save").click({ timeout: 5000 });
      await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft saved");
    };
    const resumeDraft = async () => {
      await page.evaluate(() => { (window as any).__draftReloadWitness = true; });
      const dialogs: string[] = [];
      const onDialog = async (dialog: import("playwright").Dialog) => { dialogs.push(dialog.type()); await dialog.accept(); };
      page.on("dialog", onDialog);
      try { await page.reload(); } finally { page.off("dialog", onDialog); }
      expect(dialogs).toEqual([]);
      expect(await page.evaluate(() => (window as any).__draftReloadWitness)).toBeUndefined();
      await selectLanguage();
      await restoreProbeDraft(page);
    };
    await selectLanguage();
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(vector.wallId);
    await page.locator("#metadata summary").click();
    await page.locator("#document-name").fill(vector.metadata);
    await page.locator("#document-apply").click();
    await page.locator("#name").fill(vector.wallName);
    await page.locator("#apply").click();
    const edited = await download();
    await page.locator("#undo").click();
    const pendingRedo = await download();
    expect(await page.locator("#name").inputValue()).toBe(vector.previousName);
    await saveDraft();
    await resumeDraft();
    expect(await download()).toEqual(pendingRedo);
    await page.locator("#entity").selectOption(vector.wallId);
    expect(await page.locator("#name").inputValue()).toBe(vector.previousName);
    expect(await page.locator("#document-name").inputValue()).toBe(vector.metadata);
    await page.locator("#redo").click();
    expect(await download()).toEqual(edited);

    const earlier = editions.find(edition => edition.schema === "IFC2X3")!;
    await page.locator("#file").setInputFiles(earlier.fixture);
    if (await page.locator("#replace-model").isVisible()) await page.locator("#replace-model-confirm").click();
    await page.waitForFunction(schema => document.querySelector("h1")?.textContent === schema && !(document.querySelector<HTMLSelectElement>("#entity")?.disabled), earlier.schema);
    await page.locator("#entity").selectOption(earlier.entityId);
    await page.locator("#name").fill(vector.earlierEdit);
    await page.locator("#apply").click();
    const olderEdit = await download();
    await saveDraft();
    await resumeDraft();
    expect(await page.locator("h1").textContent()).toBe(earlier.schema);
    expect(await download()).toEqual(olderEdit);
    await page.locator("#undo").click();
    expect(await download()).toEqual(await readFile(earlier.fixture));
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { restoreProbeDraft } from "./ifc-restore-probe-draft.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-original-export.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("unmodified IFC4.3 source bytes and the original filename survive undo and draft restore", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const activate = async () => {
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor({ state: "visible" });
    };
    await page.goto(origin);
    await activate();
    const source = await readFile(join(directory, "wall.ifc"), "utf8");
    const buffer = Buffer.from(source.replace("DATA;", "DATA;\n" + vector.comment).replace(/\r?\n/g, "\r\n"), "utf8");
    const file = page.locator("#file"), entity = page.locator("#entity"), name = page.locator("#name");
    await file.setInputFiles({ name: vector.filename, mimeType: "application/x-ifc", buffer });
    await entity.selectOption(vector.product);
    expect(await name.inputValue()).toBe(vector.before);
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      expect(saved.suggestedFilename()).toBe(vector.filename);
      return readFile((await saved.path())!);
    };
    expect(await download()).toEqual(buffer);
    await name.fill(vector.after);
    await page.locator("#apply").click();
    const edited = await download();
    const exact = buffer.toString("utf8").replace("'" + vector.before + "'", "'" + vector.after + "'");
    expect(edited).toEqual(Buffer.from(exact, "utf8"));
    const artifacts = process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated");
    await writeFile(join(artifacts, "prototype-preserved-original.ifc"), buffer);
    await writeFile(join(artifacts, "prototype-preserved-edited.ifc"), edited);
    await page.locator("#undo").click();
    expect(await download()).toEqual(buffer);
    await page.locator("#redo").click();
    expect(await download()).toEqual(edited);
    await page.locator("#draft-save").click();
    await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent?.includes("Local draft saved"));
    await page.reload();
    await activate();
    await restoreProbeDraft(page);
    await entity.selectOption(vector.product);
    expect(await name.inputValue()).toBe(vector.after);
    await page.locator("#undo").click();
    expect(await download()).toEqual(buffer);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

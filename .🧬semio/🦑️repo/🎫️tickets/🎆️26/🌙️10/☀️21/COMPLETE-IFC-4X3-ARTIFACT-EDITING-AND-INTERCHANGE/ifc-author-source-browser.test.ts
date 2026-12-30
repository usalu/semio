import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-author-source-browser.json";
import dimensions from "./ifc-multiple-wall-authoring.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("wall insertion and later edits preserve the retained IFC source and append only new native records", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const readDownload = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(dimensions.schema);
    await page.locator("#new-document").click();
    const author = page.locator("#wall-authoring");
    const add = async (value: typeof dimensions.first) => {
      if (!await author.evaluate((node: HTMLDetailsElement) => node.open)) await author.locator("summary").click();
      for (const [field, input] of Object.entries(value)) await page.locator("#wall-" + field).fill(String(input));
      await page.locator("#wall-create").click();
      return readDownload();
    };
    const generated = (await add(dimensions.first)).toString("utf8");
    const source = "\uFEFF" + generated.replace("#" + scenario.baseWall + "=", scenario.tag + "#" + scenario.baseWall + "=")
      .replace("FILE_SCHEMA(", "FILE_SCHEMA( /* Schema retained */ ").replace(/\r?\n/gu, "\r\n");
    await page.locator("#file").setInputFiles({ name: "authored-source.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source) });
    await awaitIfcBrowserOpen(page,"authored-source.ifc",true);
    await page.locator("#entity").selectOption(String(scenario.baseWall));
    expect(await readDownload()).toEqual(Buffer.from(source));
    const exported = await add(dimensions.second);
    const text = exported.toString("utf8");
    const rows = new RegExp("^#" + scenario.firstNew + "=[\\s\\S]*?(?=^ENDSEC;)", "mu");
    const inserted = text.match(rows)?.[0];
    expect(inserted?.trim().split(/\r?\n/u)).toHaveLength(scenario.lastNew - scenario.firstNew + 1);
    expect(inserted).toContain("#" + scenario.lastNew + "=IFCWALL");
    const expected = source.replace("(#" + scenario.baseWall + ")", "(#" + scenario.baseWall + ",#" + scenario.lastNew + ")")
      .replace("ENDSEC;\r\nEND-ISO", delimiter => inserted + delimiter);
    expect(exported).toEqual(Buffer.from(expected));
    await page.locator("#name").fill(scenario.revisedName);
    await page.locator("#apply").click();
    const edited = await readDownload();
    expect(edited).toEqual(Buffer.from(expected.replace("'" + dimensions.second.name + "'", "'" + scenario.revisedName + "'")));
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-authored-source-updated.ifc"), edited);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(exported);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(Buffer.from(source));
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(exported);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);

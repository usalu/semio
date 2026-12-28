import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-delete-source-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("deleting native IFC rows keeps the remaining source bytes verbatim", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = "\uFEFF" + (await readFile(join(directory, "wall.ifc"), "utf8"))
      .replace("ENDSEC;\nEND-ISO", scenario.append.join("\n") + "\nENDSEC;\nEND-ISO")
      .replace("#16=", "/* Unrelated wall note */ #16=")
      .replace("1.E-05", "1.000e-005").replaceAll("\n", "\r\n");
    const page = await browser.newPage({ acceptDownloads: true });
    const readDownload = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "retained-source.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source) });
    const deleteOne = async (id: number) => {
      await page.locator("#entity").selectOption(String(id));
      await page.locator("#delete-occurrence summary").click();
      await page.locator("#delete-occurrence-apply").click();
      return readDownload();
    };
    const afterFirst = await deleteOne(scenario.target);
    const first = source.replace(/#16=IFCWALL[^;]+;/u, "").replace("(#16,#19)", "(#19)");
    expect(afterFirst).toEqual(Buffer.from(first));
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-deletion-source-once.ifc"), afterFirst);
    const afterSecond = await deleteOne(scenario.other);
    const second = first.replace(/#17=IFCRELCONTAINEDINSPATIALSTRUCTURE[^;]+;/u, "").replace(/#19=IFCWALL[^;]+;/u, "");
    expect(afterSecond).toEqual(Buffer.from(second));
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-deletion-source-twice.ifc"), afterSecond);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(afterFirst);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(Buffer.from(source));
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(afterFirst);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);

import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-quantity-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("native IFC takeoff quantities retain units and formulas and edit only exclusive raw values", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = (await readFile(join(directory, "wall.ifc"), "utf8"))
      .replace("ENDSEC;\nEND-ISO", scenario.data.join("\n") + "\nENDSEC;\nEND-ISO")
      .replace("#7=IFCUNITASSIGNMENT((#6));", "#7=IFCUNITASSIGNMENT((#6,#98));")
      .replace("#90=", "/* A note before the takeoff record */ #90=").replaceAll("\n", "\r\n");
    const original = Buffer.from("\uFEFF" + source);
    const page = await browser.newPage({ acceptDownloads: true });
    const readDownload = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "takeoff.ifc", mimeType: "application/x-ifc", buffer: original });
    try {
      await page.locator("#entity").selectOption(String(scenario.occurrence), { timeout: 5000 });
    } catch (failure) {
      throw new Error(await page.locator("#status").textContent() ?? "", { cause: failure });
    }
    await page.locator("#inspect-properties").click();
    const rows = page.locator("#property-selector"), input = page.locator("#property-number"), submit = page.locator("#property-apply"), undo = page.locator("#undo");
    await rows.locator("option").first().waitFor({ state: "attached", timeout: 5000 });
    expect(await rows.locator("option").count()).toBe(3);
    await rows.selectOption(String(scenario.formulaId));
    expect(await input.getAttribute("readonly")).not.toBeNull();
    expect(await page.locator("#property-status").textContent()).toContain("Length * Thickness * Height");
    expect(await page.locator("#property-type").textContent()).toContain("IFCVOLUMEMEASURE · mm³");
    await rows.selectOption(String(scenario.sharedId));
    expect(await input.getAttribute("readonly")).not.toBeNull();
    await rows.selectOption(String(scenario.replacements.id));
    expect(await input.getAttribute("readonly")).toBeNull();
    expect(await page.locator("#property-type").textContent()).toContain("IFCLENGTHMEASURE · #6 · m");
    await input.fill("-1");
    await submit.click();
    expect(await readDownload()).toEqual(original);
    expect(await undo.isDisabled()).toBe(true);
    await page.locator("#language").selectOption("de");
    await input.fill(scenario.replacement.replace(".", ","));
    await submit.click();
    const edited = await readDownload();
    expect(edited).toEqual(Buffer.from(original.toString("utf8").replace(",#6," + scenario.existing + ",", ",#6," + scenario.replacement + ",")));
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-edited-takeoff.ifc"), edited);
    await undo.click();
    expect(await readDownload()).toEqual(original);
    expect(await input.inputValue()).toBe("4");
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(edited);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);

/** ♿️ Checks the initial locale selector and loaded proof with the independent axe audit. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const directory = resolve(process.argv[2]);
const fixture = resolve(directory, "wall.ifc");
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(directory);
let browser;
try {
  browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "de-CH", hasTouch: true });
  await page.goto(origin);
  await page.addScriptTag({ path: createRequire(import.meta.url).resolve("axe-core") });
  const language = page.locator("#language");
  const audit = () => page.evaluate(async () => (await axe.run()).violations.map(({ id, impact, nodes }) => ({ id, impact, targets: nodes.map(node => node.target) })));
  assert.equal(await language.inputValue(), "");
  assert.equal(await page.locator("#sample").isVisible(), false);
  assert.deepEqual(await audit(), []);
  await language.selectOption("de");
  await page.locator("#editor").waitFor({ state: "visible" });
  assert.equal(await page.locator("html").getAttribute("lang"), "de");
  await page.locator("#file").setInputFiles(fixture);
  await page.locator("#entity option[value='16']").waitFor({ state: "attached" });
  assert.equal(await page.locator("#view").isVisible(), true);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  assert.deepEqual(await audit(), []);
  if (await page.locator("#spatial-open").count()) {
    await page.getByRole("button", { name: "Modellhierarchie durchsuchen" }).click();
    await page.getByRole("navigation", { name: "Modellhierarchie" }).waitFor({ state: "visible" });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await page.getByRole("button", { name: "Modellhierarchie durchsuchen" }).click();
  }
  const opening = page.locator("#opening-authoring");
  if (await opening.count()) {
    await page.locator("#entity").selectOption("16");
    await opening.locator("summary").click();
    assert.equal(await page.getByLabel("Unterkante (m)", { exact: true }).inputValue(), "1");
    assert.equal(await page.getByRole("button", { name: "Öffnung erstellen", exact: true }).isEnabled(), true);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await opening.locator("summary").click();
  }
  const createProperty = page.locator("#create-property");
  if (await createProperty.count()) {
    await page.locator("#entity").selectOption("16");
    await createProperty.locator("summary").click();
    await page.getByLabel("Eigenschaftstyp").selectOption("IFCBOOLEAN");
    assert.equal(await createProperty.locator("#create-property-boolean").inputValue(), "T");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await createProperty.locator("summary").click();
  }
  if (await page.locator("#measure").count()) {
    await page.getByRole("button", { name: "Abstand messen" }).click();
    assert.equal(await page.getByRole("button", { name: "Ansichtsmitte verwenden" }).isEnabled(), true);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await page.getByRole("button", { name: "Abstand messen" }).click();
  }
  if (await page.locator("#inspect-materials").count()) {
    if (await page.locator("#create-material-assignment").count()) {
      await page.getByRole("button", { name: "Materialien prüfen" }).click();
      await page.locator("#create-material-assignment summary").click();
      assert.equal(await page.getByLabel("Materialname").isVisible(), true);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
      assert.deepEqual(await audit(), []);
    }
    const material = JSON.parse(await readFile(new URL("./ifc-material-inspector-browser.json", import.meta.url), "utf8"));
    await page.locator("#file").setInputFiles(resolve(material.path));
    await page.locator("#entity").selectOption(material.wall);
    await page.getByRole("button", { name: "Materialien prüfen" }).click();
    await page.getByRole("navigation", { name: "Materialzuordnungen" }).waitFor({ state: "visible" });
    await page.locator("#material-rows button").first().click();
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
  }
  await page.locator("#new-edition").selectOption("IFC4X3_ADD2");
  await page.locator("#new-document").click();
  await page.locator("#wall-authoring summary").click();
  assert.equal(await page.getByLabel("Geschoss-X (m)").inputValue(), "0");
  assert.equal(await page.getByLabel("Geschoss-Y (m)").inputValue(), "0");
  if (await page.locator("#prism-kind").count()) {
    await page.getByLabel("Elementtyp").selectOption("slab");
    assert.equal(Number(await page.getByLabel("Plattendicke (m)").inputValue()), 0.25);
  }
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  assert.deepEqual(await audit(), []);
  const source = await readFile(new URL("./ifc-prism-rotated-storey.ifc", import.meta.url), "utf8");
  const buffer = Buffer.from(source.replace("(#14));", "(#14,#30));")
    .replace("ENDSEC;\nEND-ISO", "#29=IFCLOCALPLACEMENT(#9,#2);\n#30=IFCBUILDINGSTOREY('0AAAAAAAAAAAAAAAAAAAAA',$,'Second',$,$,#29,$,$,.ELEMENT.,$);\nENDSEC;\nEND-ISO"));
  await page.locator("#file").setInputFiles({ name: "multi-storey.ifc", mimeType: "application/x-ifc", buffer });
  await page.locator("#entity option[value='30']").waitFor({ state: "attached" });
  await page.locator("#wall-authoring summary").click();
  const destination = page.getByRole("combobox", { name: "Zielgeschoss", exact: true });
  assert.equal(await destination.inputValue(), "");
  assert.equal(await page.getByRole("button", { name: "Wand erstellen", exact: true }).isEnabled(), false);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  assert.deepEqual(await audit(), []);
  console.log("The language selector, German IFC editor, model hierarchy, material inspection and destination storey selector passed axe at 390 px.");
} finally {
  await browser?.close();
  await closeStaticSite(server);
}

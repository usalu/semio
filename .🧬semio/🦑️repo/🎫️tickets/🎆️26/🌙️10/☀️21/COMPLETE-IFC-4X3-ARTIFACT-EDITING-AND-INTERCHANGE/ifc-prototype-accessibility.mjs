/** ♿️ Checks the initial locale selector and loaded proof with the independent axe audit. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { basename, resolve } from "node:path";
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
  const loadFixture = async source => {
    const name = typeof source === "string" ? basename(source) : source.name;
    await page.locator("#file").setInputFiles(source);
    const phase = await page.waitForFunction(filename => document.querySelector("#replace-model")?.open ? "confirm" : document.querySelector("#document-filename")?.textContent === filename ? "loaded" : false, name);
    if (await phase.jsonValue() === "confirm") await page.locator("#replace-model-confirm").click();
    await page.waitForFunction(filename => document.querySelector("#document-filename")?.textContent === filename, name);
  };
  const audit = () => page.evaluate(async () => (await axe.run()).violations.map(({ id, impact, nodes }) => ({ id, impact, targets: nodes.map(node => node.target) })));
  assert.equal(await language.inputValue(), "");
  assert.equal(await page.locator("#sample").isVisible(), false);
  assert.deepEqual(await audit(), []);
  await language.selectOption("de");
  await page.locator("#editor").waitFor({ state: "visible" });
  assert.equal(await page.locator("html").getAttribute("lang"), "de");
  await loadFixture(fixture);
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
    await opening.locator(":scope > summary").click();
    assert.equal(await page.getByLabel("Unterkante (m)", { exact: true }).inputValue(), "1");
    assert.equal(await page.getByRole("button", { name: "Öffnung erstellen", exact: true }).isEnabled(), true);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await opening.locator(":scope > summary").click();
  }
  const createProperty = page.locator("#create-property");
  if (await createProperty.count()) {
    await page.locator("#entity").selectOption("16");
    await createProperty.locator("summary").click();
    await createProperty.getByLabel("Eigenschaftstyp").selectOption("IFCBOOLEAN");
    assert.equal(await createProperty.locator("#create-property-boolean").inputValue(), "T");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await createProperty.locator("summary").click();
  }
  if (await page.locator("#measure").count()) {
    await page.getByRole("button", { name: "Abstand messen" }).click();
    assert.equal(await page.getByRole("button", { name: "Ansichtsmitte verwenden" }).isEnabled(), true);
    await page.getByRole("button", { name: "Abstand messen" }).click();
  }
  if (await page.locator("#inspect-materials").count()) {
    if (await page.locator("#create-material-assignment").count()) {
      await page.getByRole("button", { name: "Materialien prüfen" }).click();
      await page.locator("#create-material-assignment summary").click();
      assert.equal(await page.getByLabel("Materialname").isVisible(), true);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
      assert.deepEqual(await audit(), []);
      if (process.argv.includes("--material-reassign")) {
        await page.getByLabel("Materialname").fill("Beton");
        await page.getByRole("button", { name: "Zuordnung übernehmen" }).click();
        const replacement = page.locator("#material-create-title").getByText("Material ersetzen", { exact: true });
        await replacement.focus();
        await replacement.press("Enter");
        assert.equal(await page.getByLabel("Materialname").isVisible(), true);
        assert.equal(await page.getByRole("button", { name: "Ersetzung übernehmen" }).isEnabled(), true);
        if (process.argv.includes("--material-remove")) {
          const remove = page.getByRole("button", { name: "Materialzuordnung entfernen", exact: true });
          assert.equal(await remove.isEnabled(), true);
          await remove.focus();
        }
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
        assert.deepEqual(await audit(), []);
      }
    }
    const material = JSON.parse(await readFile(new URL("./ifc-material-inspector-browser.json", import.meta.url), "utf8"));
    await loadFixture(resolve(material.path));
    await page.locator("#entity").selectOption(material.wall);
    await page.getByRole("button", { name: "Materialien prüfen" }).click();
    await page.getByRole("navigation", { name: "Materialzuordnungen" }).waitFor({ state: "visible" });
    await page.locator("#material-rows button").first().click();
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
  }
  if (process.argv.includes("--opening-edit")) {
    await loadFixture({ name: "authored-opening.ifc", mimeType: "application/x-ifc", buffer: await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url)) });
    await page.locator("#entity").selectOption("33");
    const title = page.locator("#opening-title").getByText("Öffnung bearbeiten", { exact: true });
    await title.focus();
    await title.press("Enter");
    await page.locator("#opening-form").waitFor({ state: "visible" });
    assert.equal(await page.getByLabel("Unterkante (m)", { exact: true }).inputValue(), "1");
    assert.equal(await page.locator("#opening-note").textContent(), "Zugehörige Wand #21");
    assert.equal(await page.getByRole("button", { name: "Änderung der Öffnung übernehmen", exact: true }).isEnabled(), true);
    if (process.argv.includes("--door-fill")) {
      const withWindow = process.argv.includes("--opening-fillings");
      const titleId = withWindow ? "#opening-filling-title" : "#opening-door-title";
      const creationForm = page.locator(withWindow ? "#opening-filling-form" : "#opening-door-form");
      const door = page.locator(titleId).getByText("Tür in Öffnung einsetzen", { exact: true });
      await door.focus();
      await door.press("Enter");
      assert.equal(await page.getByLabel("Türname", { exact: true }).isVisible(), true);
      assert.equal(await creationForm.getByLabel("Türblattdicke (m)", { exact: true }).inputValue(), "0.05");
      assert.equal(await page.getByRole("button", { name: "Tür erstellen", exact: true }).isEnabled(), true);
      assert.deepEqual(await audit(), []);
      if (withWindow) {
        if (process.argv.includes("--radio-fillings")) {
          const radio = page.getByRole("radio", { name: "Fenster", exact: true });
          await radio.focus();
          await radio.press("Space");
          assert.equal(await radio.isChecked(), true);
        } else {
          await page.getByLabel("Einbauteil", { exact: true }).selectOption("window");
        }
        const windowName = page.getByLabel("Fenstername", { exact: true });
        const glass = creationForm.getByLabel("Glasdicke (m)", { exact: true });
        assert.equal(await windowName.isVisible(), true);
        assert.equal(await glass.inputValue(), "0.03");
        assert.equal(await page.getByRole("button", { name: "Fenster erstellen", exact: true }).isEnabled(), true);
        await windowName.fill("Musterfenster");
        await glass.fill("1");
        await glass.press("Enter");
        await page.locator("#status").getByText("Die Paneeldicke muss positiv sein", { exact: false }).waitFor();
        assert.deepEqual(await audit(), []);
        await language.selectOption("en");
        const localizedGlass = creationForm.getByLabel("Glazing thickness (m)", { exact: true });
        assert.equal(await localizedGlass.inputValue(), "1");
        assert.equal(await page.getByLabel("Window name", { exact: true }).inputValue(), "Musterfenster");
        await localizedGlass.press("Enter");
        await page.locator("#status").getByText("Use a positive panel thickness", { exact: false }).waitFor();
        assert.deepEqual(await audit(), []);
        await language.selectOption("de");
        if (process.argv.includes("--filled-opening-motion")) {
          const thickness = creationForm.getByLabel("Glasdicke (m)", { exact: true });
          await thickness.fill("0.03");
          const createWindow = page.getByRole("button", { name: "Fenster erstellen", exact: true });
          await createWindow.focus();
          await createWindow.press("Enter");
          await page.locator("#entity option[value='49']").waitFor({ state: "attached", timeout: 8000 }).catch(async error => {
            throw new Error(await page.locator("#status").textContent(), { cause: error });
          });
          await page.locator("#entity").selectOption("33");
          const filledOpening = page.locator("#opening-title");
          await filledOpening.focus();
          await filledOpening.press("Enter");
          await filledOpening.getByText("Gefüllte Öffnung verschieben", { exact: true }).waitFor({ timeout: 8000 });
          const move = page.getByRole("button", { name: "Öffnung und Einbauteil verschieben", exact: true });
          await move.waitFor();
          assert.equal(await move.isEnabled(), true);
          assert.equal(await page.getByLabel("Unterkante (m)", { exact: true }).isEnabled(), true);
          for (const field of ["length", "thickness", "height"]) assert.equal(await page.locator("#opening-" + field).isDisabled(), true);
          assert.equal(await page.locator("#opening-filling-title").isVisible(), false);
          assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
          assert.deepEqual(await audit(), []);
          if (process.argv.includes("--filling-depth")) {
            await page.locator("#entity").selectOption("49");
            const panel = page.locator("#filling-depth-edit");
            const panelTitle = panel.getByText("Paneeldicke bearbeiten", { exact: true });
            await panelTitle.focus();
            await panelTitle.press("Enter");
            const thickness = panel.getByLabel("Glasdicke (m)", { exact: true });
            await thickness.waitFor();
            assert.equal(await thickness.inputValue(), "0.03");
            await thickness.fill("0.08");
            await language.selectOption("en");
            assert.equal(await panel.getByLabel("Glazing thickness (m)", { exact: true }).inputValue(), "0.08");
            assert.equal(await panel.getByRole("button", { name: "Apply panel thickness", exact: true }).isEnabled(), true);
            assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
            assert.deepEqual(await audit(), []);
            await language.selectOption("de");
          }
        }
      }
    }
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
  }
  if (process.argv.includes("--slab-opening-details")) {
    const slab = JSON.parse(await readFile(new URL("./ifc-slab-opening-browser.json", import.meta.url), "utf8"));
    await loadFixture({ name: "slab-openings.ifc", mimeType: "application/x-ifc", buffer: await readFile(slab.fixture) });
    if (process.argv.includes("--slab-opening-navigation")) {
      await page.locator("#entity").selectOption("303");
      const jump = page.getByRole("button", { name: "Öffnung prüfen #336", exact: true });
      await jump.focus();
      await jump.press("Enter");
      assert.equal(await page.locator("#entity").inputValue(), "336");
    } else await page.locator("#entity").selectOption("336");
    const title = page.getByText("Deckenöffnung prüfen", { exact: true });
    await title.focus();
    await title.press("Enter");
    const facts = page.locator("#slab-opening-preview");
    await facts.waitFor();
    assert.equal(await facts.locator("[data-slab-opening=type]").textContent(), "Aussparung");
    assert.equal(await facts.locator("[data-slab-opening=placement]").textContent(), "Unabhängig platziert");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.deepEqual(await audit(), []);
    await language.selectOption("en");
    assert.equal(await facts.locator("[data-slab-opening=type]").textContent(), "Recess");
    assert.equal(await facts.locator("[data-slab-opening=depth]").textContent(), "0.05");
    assert.deepEqual(await audit(), []);
    if (process.argv.includes("--slab-opening-navigation")) {
      const back = facts.getByRole("button", { name: "Select slab #303", exact: true });
      await back.focus();
      await back.press("Enter");
      assert.equal(await page.locator("#entity").inputValue(), "303");
      assert.equal(await page.evaluate(() => document.activeElement?.id), "entity");
      assert.deepEqual(await audit(), []);
    }
    await language.selectOption("de");
  }
  await page.locator("#new-edition").selectOption("IFC4X3_ADD2");
  await page.locator("#new-document").click();
  await page.locator("#wall-authoring summary").click();
  assert.equal(await page.getByLabel("Geschoss-X (m)").inputValue(), "0");
  assert.equal(await page.getByLabel("Geschoss-Y (m)").inputValue(), "0");
  if (await page.locator("#prism-kind").count()) {
    await page.getByLabel("Elementtyp").selectOption("slab");
    assert.equal(Number(await page.getByLabel("Plattendicke (m)").inputValue()), 0.25);
    if (process.argv.includes("--slab-cut-authoring")) {
      await page.locator("#wall-create").click();
      await page.locator("#export:enabled").waitFor();
      const cut = page.locator("#slab-cut-authoring");
      const summary = cut.locator(":scope > summary");
      await summary.waitFor();
      assert.equal(await summary.textContent(), "Deckenöffnung ausschneiden");
      await summary.focus();
      await summary.press("Enter");
      const x = cut.getByLabel("Mitte X (m)", { exact: true });
      await x.waitFor();
      assert.equal(await x.inputValue(), "0");
      assert.equal(await cut.getByRole("button", { name: "Deckenöffnung erstellen", exact: true }).isEnabled(), true);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
      assert.deepEqual(await audit(), []);
      await x.fill("0.3");
      await language.selectOption("en");
      assert.equal(await cut.getByLabel("Centre X (m)", { exact: true }).inputValue(), "0.3");
      assert.deepEqual(await audit(), []);
      if (process.argv.includes("--slab-multicut")) {
        await cut.getByRole("button", { name: "Create slab opening", exact: true }).click();
        await page.locator("#slab-opening-navigation").waitFor();
        await language.selectOption("de");
        await page.locator("#export:enabled").waitFor();
        const reopened = cut.locator(":scope > summary");
        await reopened.focus();
        await reopened.press("Enter");
        const x = cut.getByLabel("Mitte X (m)", { exact: true });
        await x.fill("0.3");
        await cut.getByRole("button", { name: "Deckenöffnung erstellen", exact: true }).click();
        await page.locator("#status").getByText("Halten Sie Abstand", { exact: false }).waitFor();
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
        assert.deepEqual(await audit(), []);
      } else await language.selectOption("de");
    }
  }
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  assert.deepEqual(await audit(), []);
  const source = await readFile(new URL("./ifc-prism-rotated-storey.ifc", import.meta.url), "utf8");
  const buffer = Buffer.from(source.replace("(#14));", "(#14,#30));")
    .replace("ENDSEC;\nEND-ISO", "#29=IFCLOCALPLACEMENT(#9,#2);\n#30=IFCBUILDINGSTOREY('0AAAAAAAAAAAAAAAAAAAAA',$,'Second',$,$,#29,$,$,.ELEMENT.,$);\nENDSEC;\nEND-ISO"));
  await loadFixture({ name: "multi-storey.ifc", mimeType: "application/x-ifc", buffer });
  await page.locator("#entity option[value='30']").waitFor({ state: "attached" });
  await page.locator("#wall-authoring summary").click();
  const destination = page.getByRole("combobox", { name: "Zielgeschoss", exact: true });
  assert.equal(await destination.inputValue(), "");
  assert.equal(await page.getByRole("button", { name: "Wand erstellen", exact: true }).isEnabled(), false);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  assert.deepEqual(await audit(), []);
  if (process.argv.includes("--beam-authoring")) {
    await page.getByLabel("Elementtyp").press("t");
    assert.equal(await page.locator("#prism-kind").inputValue(), "beam");
    assert.ok(await page.getByLabel("Querschnittsbreite (m)").isVisible());
    assert.equal(await page.getByRole("button", { name: "Träger erstellen", exact: true }).isEnabled(), false);
    await destination.selectOption("14");
    assert.equal(await page.getByRole("button", { name: "Träger erstellen", exact: true }).isEnabled(), true);
    assert.deepEqual(await audit(), []);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
    await language.selectOption("en");
    assert.ok(await page.getByLabel("Section width (m)").isVisible());
    assert.equal(await page.getByRole("button", { name: "Create beam", exact: true }).isEnabled(), true);
    assert.deepEqual(await audit(), []);
  }
  console.log("The language selector, German IFC editor, model hierarchy, material inspection and destination storey selector passed axe at 390 px.");
} finally {
  await browser?.close();
  await closeStaticSite(server);
}

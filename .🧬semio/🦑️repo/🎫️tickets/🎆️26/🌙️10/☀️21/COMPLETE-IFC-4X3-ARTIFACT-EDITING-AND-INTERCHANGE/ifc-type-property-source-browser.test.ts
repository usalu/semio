/** 🏷️ Checks native property source navigation with draft protection. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc");

test("opening a property source preserves drafts, resolves the type and exports identical IFC",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(12000);
    await page.goto(origin);
    const language=page.locator("#language");
    await language.selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);
    await page.getByText("Infra-Landscaping.ifc",{exact:true}).waitFor();
    await page.locator("#entity-search").fill("#89");
    await page.locator("#entity").selectOption("89");
    await page.getByRole("button",{name:"Inspect properties"}).click();
    const properties=page.locator("#property-selector"),value=page.locator("#property-number");
    await properties.selectOption({label:"SizeSet · Height · Type #81"});
    expect(await value.inputValue()).toBe("167");
    await properties.selectOption({label:"SizeSet · Volume · Type #81"});
    expect(await value.inputValue()).toBe("0.004");
    expect(await page.locator("#property-apply").isDisabled()).toBe(true);
    await language.selectOption("de");
    expect(await properties.inputValue()).toBe("84");
    expect(await properties.locator("option:checked").textContent()).toBe("SizeSet · Volume · Typ #81");
    expect(await value.evaluate((input:HTMLInputElement)=>input.readOnly)).toBe(true);
    const type = page.getByRole("button", { name: "Typ öffnen #81", exact: true });
    const name = page.locator("#name"), selection = page.locator("#entity"), modal = page.locator("#diagnostic-navigation-confirm");
    await name.fill("Uncommitted occurrence name");
    await type.click();
    await modal.waitFor({ state: "visible" });
    await modal.getByRole("button", { name: "Weiter bearbeiten", exact: true }).click();
    expect(await selection.inputValue()).toBe("89");
    expect(await name.inputValue()).toBe("Uncommitted occurrence name");
    expect(await type.evaluate(button => button === document.activeElement)).toBe(true);
    await type.click();
    await modal.getByRole("button", { name: "Eingaben verwerfen", exact: true }).click();
    expect(await selection.inputValue()).toBe("81");
    expect(await selection.evaluate(control => control === document.activeElement)).toBe(true);
    await page.getByRole("button", { name: "Eigenschaften prüfen", exact: true }).click();
    await properties.selectOption({ label: "SizeSet · Volume · Typ #81" });
    expect(await value.inputValue()).toBe("0.004");
    expect(await type.isVisible()).toBe(false);
    expect(await page.locator("#property-apply").isDisabled()).toBe(true);
    const downloaded=page.waitForEvent("download");
    await page.locator("#export").click();
    expect((await readFile(await (await downloaded).path())).equals(await readFile(fixture))).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);

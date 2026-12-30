/** 🏢 Verifies accessible destination selection and native millimetre output. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import plan from "./ifc-multistorey-units-cases.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("explicitly chooses the destination storey and authors metres in a millimetre project", async () => {
  const source = await readFile(new URL("./ifc-multistorey-elevated.ifc", import.meta.url));
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const author = page.locator("#wall-authoring");
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption("IFC4X3_ADD2");
    await page.locator("#new-document").click();
    await page.locator("#file").setInputFiles({ name: "millimetre-storeys.ifc", mimeType: "application/x-ifc", buffer: source });
    await page.locator("#entity option[value='30']").waitFor({ state: "attached" });
    await author.locator("summary").waitFor({ state: "visible", timeout: 3000 });
    await author.locator("summary").click();
    const storey = page.getByLabel("Destination storey", { exact: true });
    const create = page.getByRole("button", { name: "Create column", exact: true });
    await page.locator("#prism-kind").selectOption("column");
    expect(await storey.inputValue()).toBe("");
    expect(await create.isDisabled()).toBe(true);
    expect(await save()).toEqual(source);
    await storey.selectOption(String(plan.destinationStorey));
    for (const [field, value] of Object.entries(plan.inputMetres)) await page.locator("#wall-" + field).fill(String(value));
    await create.click();
    await page.locator("#entity option[value='" + plan.browserAuthoredId + "']").waitFor({ state: "attached", timeout: 5000 }).catch(async cause => {
      throw new Error("Column did not appear: " + await page.locator("#status").textContent(), { cause });
    });
    expect(await page.locator("#entity").inputValue()).toBe(String(plan.browserAuthoredId));
    expect(await page.locator("#name").inputValue()).toBe(plan.inputMetres.name);
    const authored = await save();
    expect(authored.toString()).toContain("#" + plan.browserAuthoredId + "=IFCCOLUMN(");
    expect(authored.toString()).toContain("#" + plan.browserContainmentId + "=IFCRELCONTAINEDINSPATIALSTRUCTURE(");
    expect(authored.toString()).toContain("(#" + plan.browserAuthoredId + "),#" + plan.destinationStorey + ");");
    expect(authored.toString()).toContain("#25=IFCRELCONTAINEDINSPATIALSTRUCTURE('0tmrpGHgHBjwvw3FxzWh6n',$,$,$,(#21),#14);");
    await page.locator("#undo").click();
    await page.locator("#entity option[value='" + plan.browserAuthoredId + "']").waitFor({ state: "detached" });
    expect(await save()).toEqual(source);
    await page.locator("#redo").click();
    await page.locator("#entity option[value='" + plan.browserAuthoredId + "']").waitFor({ state: "attached" });
    expect(await save()).toEqual(authored);
    if (process.env.IFC_CAPTURE_MULTISTOREY === "1") await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-multistorey-authored.ifc"), authored);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);

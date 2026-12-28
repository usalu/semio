import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { restoreProbeDraft } from "./ifc-restore-probe-draft.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-local-placement.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the selected occurrence moves along the axes of its IFC parent placement", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    const sample = await readFile(join(directory, "wall.ifc"), "utf8");
    const source = sample.replace("#9=IFCLOCALPLACEMENT($,#4);", vector.replacement.join("\n"));
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const open = async (text: string) => {
      await page.locator("#file").setInputFiles({ name: "relative.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(text) });
      await page.waitForFunction(() => !(document.querySelector("#export") as HTMLButtonElement).disabled, null, { timeout: 5000 });
      await page.locator("#entity").selectOption(vector.product);
      await page.locator("#inspect-geometry").click();
    };
    await open(source);
    const fields = ["x", "y", "z"].map(axis => page.locator("#placement-" + axis));
    await fields[0]!.waitFor({ timeout: 5000 });
    expect(await Promise.all(fields.map(field => field.inputValue()))).toEqual(vector.original.map(String));
    const original = await download();
    expect(original).toEqual(Buffer.from(source));
    const view = page.locator("#view");
    const initialPixels = await view.screenshot();
    for (const [index, field] of fields.entries()) await field.fill(String(vector.changed[index]));
    await page.locator("#placement-apply").click();
    const edited = await download();
    expect(edited).toEqual(Buffer.from(source.replace("#17=IFCCARTESIANPOINT((0.,0.,0.));",
      "#17=IFCCARTESIANPOINT((2.5,-1.25,0.75));")));
    expect(await view.screenshot()).not.toEqual(initialPixels);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-placement-original.ifc"), original);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-placement-edited.ifc"), edited);
    await page.locator("#undo").click();
    expect(await download()).toEqual(original);
    expect(await Promise.all(fields.map(field => field.inputValue()))).toEqual(vector.original.map(String));
    await page.locator("#redo").click();
    expect(await download()).toEqual(edited);
    expect(await Promise.all(fields.map(field => field.inputValue()))).toEqual(vector.changed.map(String));
    await page.locator("#undo").click();
    await page.locator("#draft-save").click();
    await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft saved");
    await page.reload();
    await page.locator("#language").selectOption("en");
    await restoreProbeDraft(page);
    expect(await download()).toEqual(original);
    await page.locator("#entity").selectOption(vector.product);
    await page.locator("#redo").click();
    expect(await download()).toEqual(edited);
    await page.locator("#inspect-geometry").click();
    await fields[0]!.waitFor();
    expect(await Promise.all(fields.map(field => field.inputValue()))).toEqual(vector.changed.map(String));
    await open(source.replace(/ENDSEC;\nEND-ISO/u, vector.refusals[1]![1] + "\nENDSEC;\nEND-ISO"));
    await page.locator("#placement-result").waitFor();
    expect(await fields[0]!.isVisible()).toBe(false);
    expect(await page.locator("#placement-result").textContent()).toContain("No independently editable placement");
    await open(sample);
    await fields[0]!.waitFor({ timeout: 5000 });
    expect(await fields[0]!.inputValue()).toBe("0");
    await fields[0]!.fill("3.5");
    await page.locator("#placement-apply").click();
    const copied = await download();
    expect(copied.toString()).toContain("#9=IFCLOCALPLACEMENT($,#18);");
    expect(copied.toString()).toContain("#17=IFCCARTESIANPOINT((3.5,0.,0.));");
    expect(copied.toString()).toContain("#18=IFCAXIS2PLACEMENT3D(#17,#2,#3);");
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-placement-shared-source.ifc"), sample);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-placement-shared-copy.ifc"), copied);
    expect(await fields[0]!.inputValue()).toBe("3.5");
    await fields[1]!.fill("-2");
    await page.locator("#placement-apply").click();
    const repeated = await download();
    expect(repeated).toEqual(Buffer.from(copied.toString().replace("3.5,0.,0.", "3.5,-2.,0.")));
    await page.locator("#undo").click();
    expect(await download()).toEqual(copied);
    await page.locator("#undo").click();
    expect(await download()).toEqual(Buffer.from(sample));
    expect(await fields[0]!.inputValue()).toBe("0");
    await page.locator("#redo").click();
    expect(await download()).toEqual(copied);
    expect(await fields[0]!.inputValue()).toBe("3.5");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

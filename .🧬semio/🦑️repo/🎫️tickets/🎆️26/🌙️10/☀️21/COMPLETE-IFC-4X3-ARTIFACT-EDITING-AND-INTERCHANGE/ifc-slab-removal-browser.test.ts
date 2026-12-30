/** 🚪 Exercises explicit removal of an owned slab opening in the editor. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-slab-cut-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("removes a confirmed selected slab opening with independent undo and redo", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(7500);
    const save = async () => {
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await download.path())!);
    };
    const rows = (buffer: Buffer) => new Map([...buffer.toString().matchAll(/^#(\d+)=[^\n]+;$/gm)].map(([row, id]) => [id, row]));
    const capture = async () => {
      await page.locator("#frame-controls").waitFor({ state: "hidden" });
      return captureIfcViewport(page.locator("#view"));
    };

    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(plan.edition);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click();
    await page.locator("#prism-kind").selectOption("slab");
    for (const [field, value] of Object.entries(plan.slab)) await page.locator("#wall-" + field).fill(String(value));
    await page.locator("#wall-create").click();
    const original = await save();
    expect(await page.locator("#entity").inputValue()).toBe(plan.host);
    await page.locator("#view-direction").selectOption("top");
    const fullSlab = await capture();

    const authoring = page.locator("#slab-cut-authoring");
    await authoring.locator("summary").click();
    const create = authoring.getByRole("button", { name: "Create slab opening", exact: true });
    await create.waitFor();
    await authoring.locator("#slab-cut-x").fill(String(plan.outOfWallX));
    await create.click();
    await page.locator("#status").getByText("Place the opening inside the slab", { exact: false }).waitFor();
    expect(await save()).toEqual(original);

    for (const [field, value] of Object.entries(plan.opening)) await authoring.locator("#slab-cut-" + field).fill(String(value));
    await create.click();
    const edited = await save(), originalRows = rows(original), editedRows = rows(edited);
    for (const [id, row] of originalRows) expect(editedRows.get(id)).toBe(row);
    const openings = [...editedRows].filter(([, row]) => row.includes("=IFCOPENINGELEMENT("));
    expect(openings).toHaveLength(1);
    const [openingId] = openings[0]!;
    expect([...editedRows.values()].filter(row => row.includes("=IFCRELVOIDSELEMENT(") && row.endsWith(",#" + plan.host + ",#" + openingId + ");"))).toHaveLength(1);
    const cutSlab = await capture();
    expect(cutSlab).not.toBe(fullSlab);
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    expect(await capture()).toBe(fullSlab);
    await page.locator("#redo").click();
    expect(await save()).toEqual(edited);
    expect(await capture()).toBe(cutSlab);
    await page.locator("#file").setInputFiles({ name: "slab-cut.ifc", mimeType: "application/x-ifc", buffer: edited });
    await page.locator("#entity").selectOption(plan.host);
    await page.locator("#view-direction").selectOption("top");
    await page.getByRole("button", { name: "Inspect opening #" + openingId, exact: true }).click();
    await page.getByText("Inspect slab opening", { exact: true }).click();
    const facts = page.locator("#slab-opening-preview");
    await facts.waitFor();
    expect(await facts.locator('[data-slab-opening="host"]').textContent()).toBe("Select slab #" + plan.host);
    expect(await facts.locator('[data-slab-opening="type"]').textContent()).toBe("Opening");
    expect(await page.locator("#undo").isEnabled()).toBe(false);
    expect(await save()).toEqual(edited);
    const form = page.locator("#slab-remove-form");
    const apply = form.getByRole("button", {name:"Remove slab opening", exact:true});
    expect(await apply.isDisabled()).toBe(true);
    await form.getByRole("checkbox", {name:"I want to remove this slab opening."}).check();
    await apply.click();
    const removed = await save();
    expect(await page.locator("#entity").inputValue()).toBe(plan.host);
    expect(rows(removed)).toEqual(originalRows);
    expect(await capture()).toBe(fullSlab);
    await page.locator("#undo").click();
    expect(await save()).toEqual(edited);
    expect(await capture()).toBe(cutSlab);
    await page.locator("#redo").click();
    expect(await save()).toEqual(removed);
    expect(await capture()).toBe(fullSlab);
    if (process.env.IFC_CAPTURE_SLAB_REMOVAL === "1") {
      const captures = process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated");
      await writeFile(join(captures, "ifc-native-slab-before.ifc"), original);
      await writeFile(join(captures, "ifc-native-slab-after.ifc"), edited);
      await writeFile(join(captures, "ifc-native-slab-removed.ifc"), removed);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35_000);

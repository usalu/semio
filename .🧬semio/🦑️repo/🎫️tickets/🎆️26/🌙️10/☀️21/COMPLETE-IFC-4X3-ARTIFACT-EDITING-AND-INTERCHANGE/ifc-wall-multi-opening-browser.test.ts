/** 🪟 Verifies two disjoint native cuts, overlap refusal and independent browser history. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-wall-multi-opening-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("authors a floor door and a disjoint window in the same native wall", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const view = page.locator("#view"), host = page.locator("#entity"), author = page.locator("#opening-authoring");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await host.selectOption(plan.wall);
    await page.locator("#view-direction").selectOption("front");
    const create = async (input: Record<string, number>) => {
      for (const [field, value] of Object.entries(input)) await page.locator("#opening-" + field).fill(String(value));
      await author.getByRole("button", { name: "Create opening", exact: true }).click();
    };
    await author.locator(":scope > summary").click();
    const before = await save();
    const originalView = await captureIfcViewport(view);
    await create(plan.door);
    const one = await save();
    const doorView = await captureIfcViewport(view);
    expect(one.toString().match(/IFCRELVOIDSELEMENT\(/gu)?.length).toBe(1);
    expect(doorView).not.toEqual(originalView);
    await create(plan.window);
    const both = await save();
    expect(both.toString().match(/IFCRELVOIDSELEMENT\(/gu)?.length).toBe(2);
    const twoCuts = await captureIfcViewport(view);
    expect(twoCuts).not.toEqual(doorView);
    expect(await host.inputValue()).toBe(plan.wall);
    await create(plan.window);
    await page.locator("#status", { hasText: "Openings cannot overlap or share an edge." }).waitFor();
    expect(await save()).toEqual(both);
    await page.locator("#undo").click();

    expect(await save()).toEqual(one);
    await page.locator("#undo").click();

    expect(await save()).toEqual(before);
    await page.locator("#redo").click();

    await page.locator("#redo").click();

    expect(await save()).toEqual(both);
    expect(await captureIfcViewport(view)).toEqual(twoCuts);
    const firstOpening = one.toString().match(/#([1-9][0-9]*)=IFCOPENINGELEMENT[^;]+;/u)!;
    const firstRelation = one.toString().match(/#[1-9][0-9]*=IFCRELVOIDSELEMENT[^;]+;/u)!;
    await host.selectOption(firstOpening[1]!);
    await page.locator("#delete-occurrence summary").click();
    await page.locator("#delete-occurrence-apply").click();
    const remaining = await save();
    const expected = both.toString().replace(firstOpening[0] + "\n", "").replace(firstRelation[0] + "\n", "");
    expect(remaining).toEqual(Buffer.from(expected));
    expect(await host.inputValue()).toBe(plan.wall);
    expect(await captureIfcViewport(view)).not.toEqual(twoCuts);
    await page.locator("#undo").click();
    expect(await save()).toEqual(both);
    await page.locator("#redo").click();
    expect(await save()).toEqual(remaining);
    if (process.env.IFC_CAPTURE_OPENING_MULTI === "1") {
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-wall-multi-opening-browser.ifc"), both);
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-wall-multi-opening-remaining.ifc"), remaining);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);

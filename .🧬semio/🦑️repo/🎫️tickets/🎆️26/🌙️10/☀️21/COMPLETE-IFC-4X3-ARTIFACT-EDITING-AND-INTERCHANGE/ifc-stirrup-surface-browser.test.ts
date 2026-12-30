/** 🧷 Exercise original mapped stirrup surfaces and supplemental directrix without changing source. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const directory = resolve(process.env.IFC_POC_TEST_DIR!);
const fixtures = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official");
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(host).href);

test("official stirrup occurrence and mapped type paint sampled surfaces and retain original bytes", async () => {
  const { origin, server } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1100, height: 875 }, acceptDownloads: true });
    page.setDefaultTimeout(15000);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(String(error)));
    await page.addInitScript(() => {
      const p = CanvasRenderingContext2D.prototype, fill = p.fill, line = p.lineTo;
      p.fill = function (...args: any[]) { (window as any).__surfaceFills = ((window as any).__surfaceFills ?? 0) + 1; return fill.apply(this, args as any); };
      p.lineTo = function (...args: any[]) { if (this.strokeStyle === "#00d8e8") (window as any).__directrixSegments = ((window as any).__directrixSegments ?? 0) + 1; return line.apply(this, args as any); };
    });
    const fixture = resolve(fixtures, "reinforcing-stirrup.ifc"), source = await readFile(fixture);
    expect(createHash("sha256").update(source).digest("hex")).toBe("b8905c4bf6dcc18dbb8c0893c3f32327d2e8cff3059f1ee674264afa17267763");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").waitFor();
    await page.locator("#diagnostic-title").click();
    await page.getByText("The bent sweep is shown as a sampled surface.").waitFor({ state: "visible" });
    expect(await page.locator("#diagnostics").textContent()).toContain("The bent sweep is shown as a sampled surface.");
    await page.locator("#language").selectOption("de");
    expect(await page.locator("#diagnostics").textContent()).toContain("Die Vorschau zeigt die gekrümmte Sweep-Fläche als Näherung.");
    await page.locator("#language").selectOption("en");
    const choose = async (id: string) => { await page.locator("#entity-search").fill(id); await page.locator(`#entity option[value="${id}"]`).waitFor({ state: "attached" }); await page.locator("#entity").selectOption(id); };
    const painted = async () => { try { await page.waitForFunction(() => ((window as any).__surfaceFills ?? 0) > 10); } catch (error) { console.log(await page.evaluate(() => ({ fills: (window as any).__surfaceFills, status: document.querySelector("#status")?.textContent, diagnostic: document.querySelector("#diagnostics")?.textContent, mode: (document.querySelector("#render-mode") as HTMLInputElement)?.value }))); throw error; } return page.evaluate(() => (window as any).__surfaceFills); };
    await choose("221");
    await page.evaluate(() => { (window as any).__surfaceFills = 0; });
    await page.locator("#focus-selection:enabled").click();
    expect(await painted()).toBeGreaterThan(10);
    const toggle = page.locator("#swept-directrix");
    await toggle.waitFor({ state: "visible" });
    await page.waitForFunction(() => !(document.querySelector("#swept-directrix") as HTMLButtonElement).disabled);
    await toggle.click();
    await page.waitForFunction(() => document.querySelector("#swept-directrix")?.getAttribute("aria-pressed") === "true" && ((window as any).__directrixSegments ?? 0) > 13);
    expect(await painted()).toBeGreaterThan(10);
    await toggle.click();
    await page.waitForFunction(() => document.querySelector("#swept-directrix")?.getAttribute("aria-pressed") === "false");
    await choose("210");
    await page.evaluate(() => { (window as any).__surfaceFills = 0; });
    await page.locator("#type-preview:enabled").click();
    await page.waitForFunction(() => document.querySelector("#type-preview")?.textContent?.includes("Return to model"));
    expect(await painted()).toBeGreaterThan(10);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
    expect(errors).toEqual([]);
  } finally { await browser.close(); await closeStaticSite(server); }
}, 60000);

test("official reinforcing assembly isolates a mapped stirrup and exports unchanged", async () => {
  const { origin, server } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1100, height: 875 }, acceptDownloads: true });
    page.setDefaultTimeout(15000);
    await page.addInitScript(() => {
      const p = CanvasRenderingContext2D.prototype, fill = p.fill;
      p.fill = function (...args: any[]) { (window as any).__surfaceFills = ((window as any).__surfaceFills ?? 0) + 1; return fill.apply(this, args as any); };
    });
    const fixture = resolve(fixtures, "reinforcing-assembly.ifc"), source = await readFile(fixture);
    expect(createHash("sha256").update(source).digest("hex")).toBe("4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").fill("248");
    await page.locator('#entity option[value="248"]').waitFor({ state: "attached" });
    await page.locator("#entity").selectOption("248");
    await page.evaluate(() => { (window as any).__surfaceFills = 0; });
    await page.locator("#isolate:enabled").click();
    await page.waitForFunction(() => document.querySelector("#isolate")?.getAttribute("aria-pressed") === "true" && ((window as any).__surfaceFills ?? 0) > 10);
    expect(await page.evaluate(() => (window as any).__surfaceFills)).toBeGreaterThan(10);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
  } finally { await browser.close(); await closeStaticSite(server); }
}, 60000);

import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type Locator, type Page } from "playwright";
import { strict as assert } from "node:assert";
import { activeOptionLabel } from "./keyboard-select.ts";

const url = process.argv[2];
if (!url) throw new Error("Usage: keyboard-acceptance.ts <base-url>");
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" });
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));

async function tabTo(target: Locator, description: string): Promise<void> {
  await target.waitFor({ state: "visible", timeout: 30000 });
  for (let count = 0; count < 500; count++) {
    if (await target.evaluate(element => element === document.activeElement)) return;
    await page.keyboard.press("Tab");
  }
  throw new Error(`${description} was not reachable by Tab`);
}

async function choose(page: Page, target: Locator, label: string, value: string): Promise<void> {
  await tabTo(target, label);
  assert.equal(await target.getAttribute("role"), "combobox", `${label} must expose a combobox`);
  assert((await target.getAttribute("aria-label"))?.trim(), `${label} must have an accessible name`);
  await page.keyboard.press("Enter");
  await page.getByRole("option", { name: label, exact: true }).waitFor({ state: "visible" });
  await page.waitForFunction(() => !!document.activeElement?.getAttribute("aria-activedescendant"), undefined, { timeout: 30000 });
  for (let count = 0; count < 50; count++) {
    const active = await page.evaluate(activeOptionLabel);
    if (active === label) break;
    await page.keyboard.press("ArrowDown");
  }
  assert.equal(await page.evaluate(activeOptionLabel), label, `${label} option not reachable with ArrowDown`);
  await page.keyboard.press("Enter");
  const id = await target.getAttribute("id"); assert(id, `${label} selector must have an id`);
  await page.waitForFunction(({ id, value }) => document.getElementById(id)?.getAttribute("data-published-value") === value, { id, value }, { timeout: 30000 });
}

try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert(response?.ok(), `Page HTTP ${response?.status()}`);
  const world = page.locator("[data-world-geometry-revision][data-viewport-camera-json][tabindex='0']");
  await world.first().waitFor({ state: "visible", timeout: 120000 });
  await page.getByText("Default Base Icon", { exact: true }).waitFor({ timeout: 120000 });
  const preview = page.locator(".semio-icon-render-host img").first();
  await preview.waitFor({ state: "visible", timeout: 120000 });
  const before = await preview.evaluate(async element => { const image = element as HTMLImageElement; await image.decode(); return image.src; });
  const options = page.locator('[id$=".measures.unfold"]').last();
  await tabTo(options, "Icon Window Options");
  await page.keyboard.press("Enter");
  const shape = page.locator('[id="shooting.measure.shape"]');
  const format = page.locator('[id="shooting.measure.format"]');
  await shape.waitFor({ state: "visible", timeout: 30000 });
  await format.waitFor({ state: "visible", timeout: 30000 });
  assert.equal(await shape.count(), 1, "React icon window must declare one shape selector");
  assert.equal(await format.count(), 1, "React icon window must declare one format selector");
  await choose(page, shape, "Ellipse", "ellipse");
  await page.waitForFunction(({ before }) => { const image = document.querySelector<HTMLImageElement>(".semio-icon-render-host img"); return !!image && image.src !== before && image.complete && image.naturalWidth > 0; }, { before }, { timeout: 30000 });
  await choose(page, format, "PNG", "png");
  await page.waitForFunction(() => { const image = document.querySelector<HTMLImageElement>(".semio-icon-render-host img"); return !!image && image.src.startsWith("data:image/png") && image.complete && image.naturalWidth > 0; }, undefined, { timeout: 30000 });
  await tabTo(world.first(), "3D viewport");
  const settleView = async (direction: readonly number[]) => page.waitForFunction(({ direction }) => {
    const raw = document.querySelector("[data-world-geometry-revision][data-viewport-camera-json]")?.getAttribute("data-viewport-camera-json");
    if (!raw) return false;
    const camera = JSON.parse(raw) as { position: number[]; target: number[]; projection: string };
    if (!Array.isArray(camera.position) || !Array.isArray(camera.target) || camera.projection !== "orthographic") return false;
    const delta = camera.position.map((value, i) => value - camera.target[i]!);
    const length = Math.hypot(...delta);
    return length > 0 && direction.every((value, i) => Math.abs(delta[i]! / length - value) < 0.001);
  }, { direction }, { timeout: 30000 });
  await page.keyboard.press("1"); await settleView([0, 0, 1]);
  const top = await world.first().getAttribute("data-viewport-camera-json");
  await page.keyboard.press("3"); await settleView([0, -1, 0]);
  assert.notEqual(await world.first().getAttribute("data-viewport-camera-json"), top, "Front view must differ from top");
  const download = page.waitForEvent("download", { timeout: 30000 });
  await page.keyboard.press(process.platform === "darwin" ? "Meta+e" : "Control+e");
  assert((await download).suggestedFilename().toLowerCase().endsWith(".png"), "Keyboard export must use PNG");
  assert.equal(errors.length, 0, errors.join("\n"));
  await page.context().close();

  const german = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "de-CH" });
  german.on("pageerror", error => errors.push(error.message));
  const localized = await german.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert(localized?.ok(), `German page HTTP ${localized?.status()}`);
  await german.locator(".semio-icon-render-host img").first().waitFor({ state: "visible", timeout: 120000 });
  const file = german.getByRole("menuitem", { name: "Datei", exact: true });
  await file.waitFor({ timeout: 120000 });
  await file.click();
  await german.getByText("3D-Modell importieren …", { exact: true }).waitFor();
  const localizedDownload = german.waitForEvent("download", { timeout: 30000 });
  await german.getByText("Aktive Aufnahme exportieren", { exact: true }).click();
  assert((await localizedDownload).suggestedFilename().toLowerCase().endsWith(".svg"), "German export must use the active shot format");
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ result: "pass", shape: "ellipse", format: "png", keyboardCamera: "standard-view", keyboardExport: "png", germanExport: "svg" }));
} finally { await browser.close(); }

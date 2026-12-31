import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type Page } from "playwright";
import { strict as assert } from "node:assert";
import { basename, join } from "node:path";
import { mkdir, readFile, stat } from "node:fs/promises";

const [url, model] = process.argv.slice(2);
if (!url || !model) throw new Error("Usage: mobile-acceptance.ts <base-url> <forest.glb>");
assert.equal((await stat(model)).size, 86112, "Expected the asymmetric forest fixture");
const name = basename(model).replace(/\.glb$/i, "");
const out = join(import.meta.dir, "🗑️generated", "mobile-acceptance");
await mkdir(out, { recursive: true });
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, locale: "en-US", acceptDownloads: true });
const page = await context.newPage();
await page.addInitScript(() => { Object.assign(window, { showOpenFilePicker: undefined, showSaveFilePicker: undefined }); });
const worldSelector = "[data-world-geometry-revision][data-viewport-camera-json][data-instances-json]";
const previewSelector = ".semio-icon-render-host img";
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));

async function noHorizontalOverflow(page: Page): Promise<void> {
  const size = await page.evaluate(() => ({ inner: innerWidth, client: document.documentElement.clientWidth, document: document.documentElement.scrollWidth, body: document.body.scrollWidth }));
  assert.equal(size.inner, 390, "Expected the mobile CSS viewport");
  assert(size.document <= size.client + 1 && size.body <= size.client + 1, `Horizontal overflow: ${JSON.stringify(size)}`);
}

async function fileMenu(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Menu", exact: true }).tap();
  await page.getByRole("menuitem", { name: "File", exact: true }).tap();
}

async function openView(page: Page, windowId: "shooting-scene" | "shooting-icon"): Promise<void> {
  const tab = page.getByRole("tab").and(page.locator(`[id$="-${windowId}"]`));
  await tab.tap();
  await tab.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 30000 });
}

try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }); assert(response?.ok());
  await page.getByRole("button", { name: "Menu", exact: true }).waitFor({ state: "visible", timeout: 120000 });
  await noHorizontalOverflow(page);
  await openView(page, "shooting-icon");
  const preview = page.locator(previewSelector).first();
  await preview.waitFor({ state: "visible", timeout: 120000 });
  const initialPreview = await preview.evaluate(async element => { const image = element as HTMLImageElement; await image.decode(); if (!image.naturalWidth || !image.naturalHeight) throw new Error("Empty initial preview"); return image.src; });
  await openView(page, "shooting-scene");
  const world = page.locator(worldSelector).first(), canvas = world.locator("canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 120000 });
  const before = await world.getAttribute("data-viewport-camera-json"); assert(before);
  const box = await canvas.boundingBox(); assert(box && box.width > 40 && box.height > 40);
  const cdp = await context.newCDPSession(page);
  const x = box.x + box.width * 0.4, y = box.y + box.height * 0.45;
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y, id: 1 }] });
  try {
    for (let step = 1; step <= 8; step++) await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + step * 6, y: y + step * 2, id: 1 }] });
  } finally { await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] }); }
  await page.waitForFunction(({ selector, before }) => {
    const raw = document.querySelector(selector)?.getAttribute("data-viewport-camera-json");
    if (!raw) return false;
    const old = JSON.parse(before), current = JSON.parse(raw);
    return JSON.stringify(old.position) !== JSON.stringify(current.position) || JSON.stringify(old.target) !== JSON.stringify(current.target) || old.zoom !== current.zoom;
  }, { selector: worldSelector, before }, { timeout: 30000 });
  await fileMenu(page);
  const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
  await page.getByRole("menuitem", { name: "Import 3D model…", exact: true }).tap();
  await (await chooser).setFiles(model);
  await page.waitForFunction(({ selector, name }) => (JSON.parse(document.querySelector(selector)?.getAttribute("data-instances-json") ?? "[]") as { label?: string }[]).some(row => row.label === name), { selector: worldSelector, name }, { timeout: 30000 });
  await openView(page, "shooting-icon");
  await page.waitForFunction(({ selector, before }) => { const image = document.querySelector<HTMLImageElement>(selector); return !!image && image.src !== before && image.complete && image.naturalWidth > 0; }, { selector: previewSelector, before: initialPreview }, { timeout: 30000 });
  await noHorizontalOverflow(page);
  await fileMenu(page);
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByRole("menuitem", { name: "Export Active Shot", exact: true }).tap();
  const download = await pending; assert(download.suggestedFilename().toLowerCase().endsWith(".svg"));
  const path = join(out, "mobile-shot.svg"); await download.saveAs(path);
  const geometry = await page.evaluate(text => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    if (doc.documentElement.localName !== "svg" || doc.querySelector("parsererror")) throw new Error("Invalid SVG");
    return doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect").length;
  }, await readFile(path, "utf8"));
  assert(geometry > 0, "Exported SVG has no geometry");
  await noHorizontalOverflow(page);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ result: "pass", viewport: "390x844", touchOrbit: "pass", imported: name, svgGeometry: geometry }));
} finally { await context.close(); await browser.close(); }

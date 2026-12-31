import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { type Page } from "playwright";
import { strict as assert } from "node:assert";
import { basename, join } from "node:path";
import { mkdir, readFile, stat } from "node:fs/promises";

const [url, model] = process.argv.slice(2);
if (!url || !model) throw new Error("Usage: geometry-acceptance.ts <base-url> <forest.glb>");
assert.equal((await stat(model)).size, 86112, "Expected the asymmetric forest fixture");
const name = basename(model).replace(/\.glb$/i, "");
const out = join(import.meta.dir, "🗑️generated", "geometry-acceptance");
await mkdir(out, { recursive: true });
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const options = { viewport: { width: 1440, height: 900 }, acceptDownloads: true, locale: "en-US" };
const worldSelector = "[data-world-geometry-revision][data-instances-json][data-selection-json]";
type Instance = { id: string; label: string; position: number[]; rotation: number[]; scale: number[] };

async function shot(page: Page, filename: string): Promise<string> {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Active Shot", { exact: true }).click();
  const path = join(out, filename);
  await (await pending).saveAs(path);
  return page.evaluate(text => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    if (doc.documentElement.localName !== "svg" || doc.querySelector("parsererror")) throw new Error("Invalid SVG");
    const shapes = [...doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect")];
    if (!shapes.length) throw new Error("SVG has no geometry");
    return JSON.stringify(shapes.map(shape => [shape.localName, ...["d", "points", "x", "y", "x1", "y1", "x2", "y2", "cx", "cy", "r", "rx", "ry", "width", "height", "transform", "fill", "stroke", "style"].map(key => shape.getAttribute(key))]));
  }, await readFile(path, "utf8"));
}

const sectionCoordinates = [["Cut point X (m)", "-0.00029"], ["Removed direction Y", "0.0004"]] as const;

async function preciseSection(page: Page, edit: boolean) {
  for (const [label, expected] of sectionCoordinates) {
    const field = page.getByRole("spinbutton", { name: label, exact: true });
    if (edit) { await field.fill(expected); await field.press("Tab"); }
    await field.and(page.locator(`input:not(:focus)[aria-valuenow="${expected}"][value="${expected}"]`)).waitFor({ timeout: 30000 });
    await field.focus();
    await field.and(page.locator("input:focus")).waitFor({ timeout: 30000 });
    assert.equal(await field.inputValue(), expected, `Section coordinate ${label} lost precision`);
    await field.press("Tab");
  }
}

async function instance(page: Page, id: string): Promise<Instance> {
  const raw = await page.locator(worldSelector).first().getAttribute("data-instances-json");
  const found = (JSON.parse(raw ?? "[]") as Instance[]).find(item => item.id === id);
  assert(found, `Missing visible asset ${id}`);
  return found;
}

async function drag(page: Page, id: string, label: "Move" | "Rotate" | "Scale", field: "position" | "rotation" | "scale"): Promise<Instance> {
  const world = page.locator(worldSelector).first();
  const canvas = world.locator("canvas").first();
  const before = await instance(page, id);
  const tool = page.getByRole("button", { name: label, exact: true });
  if (!await tool.isVisible()) {
    const group = page.locator('[id^="ui.utilities."][id$=".group.group:transform"]').filter({ visible: true });
    await group.click();
  }
  await tool.click();
  await page.waitForFunction(({ selector, label }) => {
    const element = document.querySelector(selector);
    const selection = JSON.parse(element?.getAttribute("data-selection-json") ?? "{}");
    return selection.gumballActive && selection.transformMode === label.toLowerCase() && JSON.parse(element?.getAttribute("data-gumball-hits") ?? "[]").length > 0;
  }, { selector: worldSelector, label }, { timeout: 30000 });
  const box = await canvas.boundingBox(); assert(box);
  const hits = JSON.parse((await world.getAttribute("data-gumball-hits"))!) as { kind: string; sx: number; sy: number }[];
  const origin = hits.find(hit => hit.kind === "origin"); assert(origin);
  const radius = Math.max(50, ...hits.map(hit => Math.hypot(hit.sx - origin.sx, hit.sy - origin.sy))) + 35;
  let point: { x: number; y: number; handle: string } | undefined;
  for (let y = -radius; y <= radius && !point; y += 6) for (let x = -radius; x <= radius && !point; x += 6) {
    const px = origin.sx + x, py = origin.sy + y;
    if (px < 2 || py < 2 || px >= box.width - 2 || py >= box.height - 2) continue;
    await page.mouse.move(box.x + px, box.y + py);
    const handle = await world.getAttribute("data-gumball-handle-hit");
    if (handle?.startsWith(label.toLowerCase())) point = { x: px, y: py, handle };
  }
  assert(point, `No ${label} gumball handle was hit`);
  const dx = point.x - origin.sx, dy = point.y - origin.sy, length = Math.hypot(dx, dy) || 1;
  const direction = label === "Rotate" ? [-dy / length, dx / length] : [dx / length, dy / length];
  await page.mouse.down();
  await page.waitForFunction(({ selector, handle }) => document.querySelector(selector)?.getAttribute("data-gumball-drag-handle") === handle, { selector: worldSelector, handle: point.handle }, { timeout: 5000 });
  await page.mouse.move(box.x + point.x + direction[0]! * 70, box.y + point.y + direction[1]! * 70, { steps: 12 });
  await page.mouse.up();
  await page.waitForFunction(({ selector, id, field, previous }) => {
    const rows = JSON.parse(document.querySelector(selector)?.getAttribute("data-instances-json") ?? "[]") as Instance[];
    const value = rows.find(row => row.id === id)?.[field];
    return Array.isArray(value) && JSON.stringify(value) !== previous;
  }, { selector: worldSelector, id, field, previous: JSON.stringify(before[field]) }, { timeout: 30000 });
  return instance(page, id);
}

async function enableFileChooser(page: Page) {
  await page.addInitScript(() => { Object.assign(window, { showOpenFilePicker: undefined, showSaveFilePicker: undefined }); });
}

async function waitForDrawing(page: Page) {
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  const preview = page.locator(".semio-icon-render-host img").first();
  await preview.waitFor({ timeout: 120000 });
  await preview.evaluate(async (element: HTMLImageElement) => { await element.decode(); });
}

const page = await browser.newPage(options);
await enableFileChooser(page);
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));
try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }); assert(response?.ok());
  await waitForDrawing(page);
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
  await page.getByText("Import 3D model…", { exact: true }).click();
  await (await chooser).setFiles(model);
  await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await page.getByText(name, { exact: true }).waitFor({ timeout: 30000 });
  const world = page.locator(worldSelector).first();
  await page.waitForFunction(({ selector, name }) => (JSON.parse(document.querySelector(selector)?.getAttribute("data-instances-json") ?? "[]") as Instance[]).some(row => row.label === name), { selector: worldSelector, name }, { timeout: 30000 });
  const rows = JSON.parse((await world.getAttribute("data-instances-json"))!) as Instance[];
  const id = rows.find(row => row.label === name)?.id; assert(id);
  await page.getByText(name, { exact: true }).click();
  await page.waitForFunction(({ selector, id }) => JSON.parse(document.querySelector(selector)?.getAttribute("data-selection-json") ?? "{}").selectedIds?.includes(id), { selector: worldSelector, id }, { timeout: 30000 });
  let previous = await shot(page, "before.svg");
  for (const [label, field] of [["Move", "position"], ["Rotate", "rotation"], ["Scale", "scale"]] as const) {
    await drag(page, id, label, field);
    const current = await shot(page, `${label.toLowerCase()}.svg`);
    assert.notEqual(current, previous, `${label} changed the scene instance but not exported geometry`);
    previous = current;
  }
  const transformed = await instance(page, id);
  await page.getByRole("button", { name: "Inspection", exact: true }).click();
  const cameraUp = page.getByRole("spinbutton", { name: "Camera up X", exact: true });
  await cameraUp.waitFor({ timeout: 30000 });
  const originalUp = await cameraUp.getAttribute("aria-valuenow");
  assert(originalUp !== null);
  for (const value of ["0.12500000000001", "0.12500000000002", "0.000244140625", "0", ...(Number(originalUp) === 0 ? [] : [originalUp])]) {
    await cameraUp.fill(value);
    await cameraUp.press("Tab");
    await cameraUp.and(page.locator(`[aria-valuenow="${value}"]`)).waitFor({ timeout: 30000 });
  }
  const cut = page.getByRole("combobox", { name: "Cut plane", exact: true });
  await cut.and(page.locator('[data-published-value="none"]')).waitFor({ timeout: 30000 });
  await cut.click(); await page.getByRole("option", { name: "Vertical cut along X", exact: true }).click();
  await page.waitForFunction(() => document.querySelector('[aria-label="Cut plane"]')?.getAttribute("data-published-value") === "verticalX", undefined, { timeout: 30000 });
  await preciseSection(page, true);
  await cut.and(page.locator('[data-published-value="custom"]')).waitFor({ timeout: 30000 });
  const cutGeometry = await shot(page, "section.svg");
  assert.notEqual(cutGeometry, previous, "Section did not change exported geometry");
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const archivePending = page.waitForEvent("download", { timeout: 30000 });
  await page.getByText("Export Document", { exact: true }).click();
  const archive = await archivePending, archivePath = join(out, archive.suggestedFilename()); await archive.saveAs(archivePath);
  const context = await browser.newContext(options);
  try {
    const restored = await context.newPage();
    await enableFileChooser(restored);
    await restored.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
    await waitForDrawing(restored);
    await restored.getByRole("menuitem", { name: "File", exact: true }).click();
    const picker = restored.waitForEvent("filechooser", { timeout: 30000 });
    await restored.getByText("Import Document…", { exact: true }).click(); await (await picker).setFiles(archivePath);
    await restored.waitForFunction(({ selector, id, transformed }) => {
      const row = (JSON.parse(document.querySelector(selector)?.getAttribute("data-instances-json") ?? "[]") as Instance[]).find(item => item.id === id);
      return !!row && ["position", "rotation", "scale"].every(field => JSON.stringify(row[field as keyof Instance]) === JSON.stringify(transformed[field as keyof Instance]));
    }, { selector: worldSelector, id, transformed }, { timeout: 30000 });
    const cutPoint = restored.getByRole("spinbutton", { name: sectionCoordinates[0][0], exact: true });
    if (!await cutPoint.isVisible()) await restored.getByRole("button", { name: "Inspection", exact: true }).click();
    await preciseSection(restored, false);
    await restored.getByRole("combobox", { name: "Cut plane", exact: true })
      .and(restored.locator('[data-published-value="custom"]')).waitFor({ timeout: 30000 });
    assert.equal(await shot(restored, "reopened-section.svg"), cutGeometry, "Reopened archive changed sectioned SVG geometry");
  } finally { await context.close(); }
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ result: "pass", asset: name, id, transformed, section: "custom" }));
} finally { await browser.close(); }

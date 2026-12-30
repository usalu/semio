/** Verifies Buffer Selection and Undo through GeoJSON export. */
import { readFileSync } from "node:fs";
import { launchBrowser } from "./browser.mjs";
import { features, added } from "./buffer-artifact-observation.mjs";
const [origin] = process.argv.slice(2);
if (!origin) throw new Error("Origin is required");
const ring = (x, y, d) => [[x,y],[x+d,y],[x+d,y+d],[x,y+d],[x,y]];
const sample = { type: "FeatureCollection", features: [
  { type: "Feature", properties: { name: "Donut", kind: "park", size: 12 }, geometry: { type: "Polygon", coordinates: [ring(8,47,0.4),ring(8.1,47.1,0.15)] } },
  { type: "Feature", properties: { name: "Cutter", kind: "lake", size: 4 }, geometry: { type: "Polygon", coordinates: [ring(8.3,47.2,0.3)] } },
  { type: "Feature", properties: { name: "Way", kind: "road", size: 2 }, geometry: { type: "LineString", coordinates: [[8,46.9],[8.5,46.95],[9,46.9]] } },
  ...[1,2,3].map((i) => ({ type: "Feature", properties: { name: "P"+i, kind: "stop", size: i*7 }, geometry: { type: "Point", coordinates: [8.65+i*0.02,47.1+i*0.05] } }))
] };
const { context, close } = await launchBrowser();
const page = await context.newPage();
page.setDefaultTimeout(15000);
const canvas = page.locator("[data-surface-id=\"gis2d.play.composite\"] canvas[role=application]:visible");
const selectAll = async (expected) => {
  const deadline = Date.now() + 15000;
  let count;
  while ((count = await canvas.count()) !== 1 && Date.now() < deadline) await page.waitForTimeout(100);
  if (count !== 1) {
    const evidence = await page.evaluate(() => ({
      canvases: [...document.querySelectorAll("canvas")].map((node) => {
        const rect = node.getBoundingClientRect(), surface = node.closest("[data-surface-id]");
        return { role: node.getAttribute("role"), label: node.getAttribute("aria-label"), surface: surface?.getAttribute("data-surface-id"), rect: { x: rect.x, y: rect.y, width: rect.width, height: rect.height }, visibility: getComputedStyle(node).visibility, display: getComputedStyle(node).display };
      }),
      status: [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean),
    }));
    throw new Error(`Expected one visible Editor map canvas; found ${count}: ${JSON.stringify(evidence)}`);
  }
  await canvas.focus();
  if (!await canvas.evaluate((node) => document.activeElement === node)) throw new Error("Editor map did not receive focus");
  await page.keyboard.press("ControlOrMeta+a");
  if (expected !== undefined) await page.waitForFunction((count) => [...document.querySelectorAll("[role=status],[role=alert]")].some((node) => new RegExp("(?:^|\\D)" + count + " features selected(?:\\D|$)").test(node.textContent)), expected, { timeout: 10000 });
};
const toggle = async (open) => {
  const current = await page.getByRole("tab", { name: "Transfer" }).isVisible().catch(() => false);
  if (current !== open) await page.getByRole("button", { name: "Command" }).first().click();
  await page.waitForTimeout(500);
};
const command = async (tab, name) => {
  await toggle(true);
  const choice = page.getByRole("tab", { name: tab });
  if (await choice.getAttribute("aria-selected") !== "true") await choice.click();
  if (name) { await page.getByRole("button", { name }).first().click(); await page.waitForTimeout(700); }
};
const execute = () => page.getByRole("button", { name: "Execute" }).last().click();
const snapshot = async () => {
  await command("Transfer");
  const choice = page.locator("[id$=\"File.arg.format.input\"]").last();
  if (!(await choice.isVisible().catch(() => false))) { await page.getByRole("button", { name: /Export Map File/ }).first().click(); await page.waitForTimeout(700); }
  await choice.click();
  await page.getByRole("option", { name: "GeoJSON", exact: true }).click();
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: 20000 }), execute()]);
  await toggle(false);
  return features(JSON.parse(readFileSync(await file.path(), "utf8")));
};
try {
  await page.goto(origin + "/map/");
  await page.waitForFunction(() => document.querySelector("canvas") && !document.querySelector("[data-editor-cover]"), null, { timeout: 60000 });
  await page.waitForTimeout(3000);
  await selectAll();
  await page.keyboard.press("Delete");
  await page.waitForTimeout(1500);
  await page.evaluate((body) => {
    const data = new DataTransfer(), canvas = document.querySelector("[data-surface-id=\"gis2d.play.composite\"] canvas[role=application]");
    if (!canvas) throw new Error("Editor canvas missing");
    data.items.add(new File([body], "sample.geojson"));
    for (const type of ["dragenter","dragover","drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: 640, clientY: 400 }));
  }, JSON.stringify(sample));
  await page.waitForTimeout(3000);
  const before = await snapshot();
  if (before.length !== sample.features.length) throw new Error("Import feature count mismatch: " + before.length);
  await selectAll(before.length);
  await command("Document", /Buffer Selection/);
  const distance = page.locator("[id$=\"bufferSelection.arg.distance.input\"]");
  await distance.fill("750");
  await distance.press("Tab");
  await execute();
  await page.waitForTimeout(2500);
  await toggle(false);
  const buffered = await snapshot();
  const extra = added(before, buffered);
  if (!extra.length || !extra.every((item) => ["Polygon","MultiPolygon"].includes(JSON.parse(item).geometry.type))) throw new Error("Buffer did not add region features");
  await selectAll();
  await page.keyboard.press("ControlOrMeta+z");
  await page.waitForTimeout(2000);
  const undone = await snapshot();
  if (JSON.stringify(undone) !== JSON.stringify(before)) throw new Error("Undo did not restore original feature semantics");
  console.log(JSON.stringify({ before: before.length, buffered: buffered.length, addedRegions: extra.length, undone: undone.length }));
} finally { await close(); }

/** 🗺️ Verifies Buffer Selection, Undo and Redo through GeoJSON export. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { launchBrowser } from "./browser.mjs";
import { features, added, checkBufferGeometry } from "./buffer-artifact-observation.mjs";
const [origin] = process.argv.slice(2);
if (!origin) throw new Error("Origin is required");
const fixture = JSON.parse(readFileSync(new URL("./buffer-artifact-fixture.json", import.meta.url), "utf8"));
const sample = { type: "FeatureCollection", features: fixture.features.map(({ id, metadata, geometry }) =>
  ({ type: "Feature", id, properties: metadata, geometry }),
) };
const { context, close } = await launchBrowser();
const page = await context.newPage();
page.setDefaultTimeout(15000);
const canvas = page.locator("[data-surface-id=\"window:gis2d-main\"] canvas[role=application]:visible");
const focusMap = async () => {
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
};
const selectAll = async (expected) => {
  await focusMap();
  await page.keyboard.press("ControlOrMeta+a");
  if (expected !== undefined) await page.locator("[data-map-announcement]").filter({
    hasText: new RegExp(`^\\s*${expected} features selected[.]?\\s*$`),
  }).waitFor({ state: "attached" });
};
const toggle = async (open) => {
  const current = await page.getByRole("tab", { name: "Transfer" }).isVisible().catch(() => false);
  if (current !== open) await page.getByRole("button", { name: "Command" }).first().click();
  await page.getByRole("tab", { name: "Transfer" }).waitFor({ state: open ? "visible" : "hidden" });
};
const command = async (tab, name) => {
  await toggle(true);
  const choice = page.getByRole("tab", { name: tab });
  if (await choice.getAttribute("aria-selected") !== "true") await choice.click();
  if (name) await page.getByRole("button", { name }).first().click();
};
const execute = () => page.getByRole("button", { name: "Execute" }).last().click();
const snapshot = async () => {
  await command("Transfer");
  const choice = page.locator("[id$=\"File.arg.format.input\"]").last();
  if (!(await choice.isVisible().catch(() => false))) { await page.getByRole("button", { name: /Export Map File/ }).first().click(); }
  await choice.click();
  await page.getByRole("option", { name: "GeoJSON", exact: true }).click();
  const [file] = await Promise.all([page.waitForEvent("download", { timeout: 20000 }), execute()]);
  await toggle(false);
  return JSON.parse(readFileSync(await file.path(), "utf8"));
};
const untilExport = async (description, accept) => {
  const deadline = Date.now() + 45000;
  let latest;
  do {
    const exported = await snapshot();
    latest = features(exported);
    if (accept(latest, exported)) return latest;
    await page.waitForTimeout(250);
  } while (Date.now() < deadline);
  const notices = await page.locator("[role=status],[role=alert]").allTextContents();
  throw new Error(`${description} did not settle. Latest export has ${latest.length} features. Notices ${JSON.stringify(notices.filter(Boolean).slice(-8))}`);
};
const fixtureMetadata = (rows) => rows.map(({ id, properties, geometry }) =>
  [id, properties.name, properties.kind, properties.size, geometry.type]
).sort();
const same = (left, right) => left.length === right.length && left.every((feature, index) => feature === right[index]);
try {
  await page.goto(origin + "/map/");
  await page.waitForFunction(() => document.querySelector("canvas") && !document.querySelector("[data-editor-cover]"), null, { timeout: 60000 });
  await selectAll();
  await page.keyboard.press("Delete");
  await untilExport("Clear the demo", (rows) => rows.length === 0);
  await page.evaluate((body) => {
    const data = new DataTransfer(), canvas = document.querySelector("[data-surface-id=\"window:gis2d-main\"] canvas[role=application]");
    if (!canvas) throw new Error("Editor canvas missing");
    data.items.add(new File([body], "sample.geojson"));
    for (const type of ["dragenter","dragover","drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, composed: true, dataTransfer: data, clientX: 640, clientY: 400 }));
  }, JSON.stringify(sample));
  const expected = JSON.stringify(fixtureMetadata(sample.features));
  const before = await untilExport("Import the mixed fixture", (rows, exported) =>
    rows.length === sample.features.length && JSON.stringify(fixtureMetadata(exported.features)) === expected,
  );
  await selectAll(before.length);
  await command("Document", /Buffer Selection/);
  const distance = page.locator("[id$=\"bufferSelection.arg.distance.input\"]");
  await distance.fill(String(fixture.metres));
  await distance.press("Tab");
  await execute();
  await toggle(false);
  const buffered = await untilExport("Buffer Selection", (rows) => rows.length > before.length);
  const extra = added(before, buffered);
  const geometry = extra.map((item) => JSON.parse(item).geometry);
  assert.ok(geometry.every(({ type }) => ["Polygon", "MultiPolygon"].includes(type)), "Buffer added non-polygonal output");
  const measured = checkBufferGeometry(geometry, fixture);
  await focusMap();
  await page.keyboard.press("ControlOrMeta+z");
  const undone = await untilExport("Undo Buffer Selection", (rows) => same(rows, before));
  await focusMap();
  await page.keyboard.press("ControlOrMeta+Shift+z");
  const redone = await untilExport("Redo Buffer Selection", (rows) => same(rows, buffered));
  console.log(JSON.stringify({ before: before.length, buffered: buffered.length, addedRegions: extra.length, undone: undone.length, redone: redone.length, measured }));
} finally { await close(); }

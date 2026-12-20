import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright";
import { createCanvas, loadImage } from "@napi-rs/canvas";

const origin = process.env.SEMIO_PROBE_URL;
assert(origin, "SEMIO_PROBE_URL must name the already-running authenticated CAD playground");
const root = process.cwd();
const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
const face = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧪️tests/🧫️fixtures/🧬️mutations/🔷create-face/🔷️adds/📸️snapshot/⬅️before/🔣️.json"), "utf8"));
assert.equal(fixture.schema, "spatial.modelspace");
assert.equal(fixture.models[0].semioModel.elements[0].geometry.brepId, fixture.breps[0].childId);
assert.equal(face.faces.length, 1);
const points = face.vertices.map(({ point }) => point);
const area = Math.abs(points.reduce((sum, point, index) => {
  const next = points[(index + 1) % points.length];
  return sum + point.x * next.y - next.x * point.y;
}, 0)) / 2;
assert.equal(area, 1, "The independently checked test surface must have nonzero area");
fixture.breps[0].snapshot = face;
const output = join(import.meta.dirname, "🗑️generated", "cad-picker-smoke");
mkdirSync(output, { recursive: true });
const events = [];
const browser = await chromium.launch({ headless: true, args: process.platform === "darwin" ? ["--use-angle=metal"] : [] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
page.on("pageerror", error => events.push(`pageerror: ${error}`));
page.on("console", message => { if (message.type() === "error") events.push(`console: ${message.text()}`); });
const report = { url: new URL(origin).origin, fixtureArea: area, events };
const pixels = async buffer => {
  const image = await loadImage(buffer);
  const canvas = createCanvas(image.width, image.height);
  const context = canvas.getContext("2d");
  context.drawImage(image, 0, 0);
  return { width: image.width, height: image.height, data: context.getImageData(0, 0, image.width, image.height).data };
};
try {
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  const surface = page.locator('[data-surface-id="window:cad-play-shape"]');
  await surface.waitFor({ state: "visible", timeout: 120000 });
  await page.waitForFunction(() => {
    const el = document.querySelector('[data-surface-id="window:cad-play-shape"]');
    try { return JSON.parse(el?.getAttribute("data-meshes-json") ?? "[]").length > 0 && JSON.parse(el?.getAttribute("data-instances-json") ?? "[]").length > 0; } catch { return false; }
  }, undefined, { timeout: 120000 });
  const readSurface = () => surface.evaluate(el => ({ meshes: JSON.parse(el.getAttribute("data-meshes-json") ?? "[]"), instances: JSON.parse(el.getAttribute("data-instances-json") ?? "[]") }));
  const before = await readSurface();
  const beforePng = await surface.screenshot();
  writeFileSync(join(output, "before.png"), beforePng);
  const category = page.locator('[id="command.category.transfer"]').first();
  if (!(await category.isVisible().catch(() => false))) await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 });
  if (await category.getAttribute("aria-selected") !== "true") await category.click({ timeout: 15000 });
  const row = page.locator('[id^="command."][id$=".loadRawRequest"]').first();
  await row.waitFor({ state: "visible", timeout: 15000 });
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), row.click({ timeout: 15000 })]);
  await chooser.setFiles({ name: "visible-modelspace.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(fixture)) });
  const oldInstances = JSON.stringify(before.instances.map(instance => instance.id).sort());
  await page.waitForFunction(old => {
    const el = document.querySelector('[data-surface-id="window:cad-play-shape"]');
    if (!el) return false;
    try {
      const meshes = JSON.parse(el.getAttribute("data-meshes-json") ?? "[]");
      const instances = JSON.parse(el.getAttribute("data-instances-json") ?? "[]");
      return JSON.stringify(instances.map(instance => instance.id).sort()) !== old && instances.length > 0 && meshes.some(mesh => (mesh.data?.positions?.length ?? 0) >= 9);
    } catch { return false; }
  }, oldInstances, { timeout: 120000 });
  const after = await readSurface();
  const afterPng = await surface.screenshot();
  writeFileSync(join(output, "after.png"), afterPng);
  const a = await pixels(beforePng), b = await pixels(afterPng);
  assert.deepEqual([a.width, a.height], [b.width, b.height]);
  let changed = 0;
  for (let i = 0; i < a.data.length; i += 4) if (Math.abs(a.data[i] - b.data[i]) + Math.abs(a.data[i + 1] - b.data[i + 1]) + Math.abs(a.data[i + 2] - b.data[i + 2]) > 36) changed++;
  assert(changed > 100, `The visible CAD surface did not materially change (${changed} pixels)`);
  Object.assign(report, { ok: true, beforeInstances: before.instances.map(instance => instance.id), afterInstances: after.instances.map(instance => instance.id), meshCount: after.meshes.length, changedPixels: changed });
  console.log(`CAD picker smoke passed: ${changed} changed pixels`);
} catch (error) {
  report.error = String(error);
  await page.screenshot({ path: join(output, "failure.png") }).catch(() => {});
  throw error;
} finally {
  writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
  await browser.close();
}

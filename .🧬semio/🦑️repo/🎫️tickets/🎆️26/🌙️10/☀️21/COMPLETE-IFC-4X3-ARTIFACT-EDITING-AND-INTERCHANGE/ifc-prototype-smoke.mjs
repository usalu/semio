/** 🎭️ Exercises the lightweight IFC proof of concept against a static Pages directory. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";

const [directory, scenarioFile, exportPath] = process.argv.slice(2);
assert.ok(directory && scenarioFile && exportPath);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const scenario = JSON.parse(await readFile(scenarioFile, "utf8"));
const { server, origin } = await serveStaticSite(resolve(directory));
let browser;
try {
  browser = await chromium.launch();
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1280, height: 900 }, acceptDownloads: true });
  const page = await context.newPage();
  page.setDefaultTimeout(15000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
  page.on("response", response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
  const name = page.locator("#name");
  const original = await readFile(scenario.sample);
  const openOriginal = (filename) => page.locator("#file").setInputFiles({ name: filename, mimeType: "application/x-ifc", buffer: original });
  const selectWall = async (value) => {
    const id = String(scenario.wall.entityId);
    await page.locator(`#entity option[value="${id}"]`).waitFor({ state: "attached" });
    await page.locator("#entity").selectOption(id);
    await page.waitForFunction(expected => document.querySelector("#name")?.value === expected, value);
  };
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#sample").click();
  await page.locator("#entity option").first().waitFor({ state: "attached" });
  await openOriginal("original-wall.ifc");
  await selectWall(scenario.wall.originalName);
  const canvas = page.locator("#view");
  const preview = PNG.sync.read(await canvas.screenshot());
  const background = preview.data.readUInt32BE(4 * (2 * preview.width + 2));
  let painted = 0;
  for (let y = 2; y < preview.height - 2; y++) {
    for (let x = 2; x < preview.width - 2; x++) {
      if (preview.data.readUInt32BE(4 * (y * preview.width + x)) !== background) painted++;
    }
  }
  assert.ok(painted > 100 && painted < preview.width * preview.height / 2, "The preview did not paint the wall against its background");
  await page.locator("#entity").selectOption("8");
  const bounds = await canvas.boundingBox();
  assert.ok(bounds);
  await canvas.click({ position: { x: bounds.width / 2, y: bounds.height / 2 } });
  assert.equal(await page.locator("#entity").inputValue(), String(scenario.wall.entityId));
  assert.equal(await name.inputValue(), scenario.wall.originalName);
  await page.locator("#left").click();
  const orbited = PNG.sync.read(await canvas.screenshot());
  assert.ok(!orbited.data.equals(preview.data), "Orbit did not change the preview");
  await page.locator("#plus").click();
  const zoomed = PNG.sync.read(await canvas.screenshot());
  assert.ok(!zoomed.data.equals(orbited.data), "Zoom did not change the preview");
  await page.mouse.move(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
  await page.mouse.down();
  await page.mouse.move(bounds.x + bounds.width / 2 + 40, bounds.y + bounds.height / 2 - 20, { steps: 4 });
  await page.mouse.up();
  const dragged = PNG.sync.read(await canvas.screenshot());
  assert.ok(!dragged.data.equals(zoomed.data), "Pointer drag did not orbit the preview");
  assert.equal(await page.locator("#entity").inputValue(), String(scenario.wall.entityId));

  await name.fill(scenario.wall.editedName);
  await page.locator("#apply").click();
  const [exported] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
  assert.match(exported.suggestedFilename(), /\.ifc$/iu);
  await exported.saveAs(exportPath);
  const saved = await readFile(exportPath);
  assert.match(saved.toString("utf8"), /FILE_SCHEMA\s*\(\s*\(\s*'IFC4X3_ADD2'\s*\)\s*\)/u);
  await openOriginal("wall-before-reopen.ifc");
  await selectWall(scenario.wall.originalName);
  await page.locator("#file").setInputFiles(exportPath);
  await selectWall(scenario.wall.editedName);
  const [roundTrip] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
  const chunks = [];
  for await (const chunk of await roundTrip.createReadStream()) chunks.push(chunk);
  assert.deepEqual(Buffer.concat(chunks), saved);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ paintedPixels: painted, orbited: true, zoomed: true, exportBytes: saved.length }));
} finally {
  await browser?.close();
  await closeStaticSite(server);
}

/** 🎨️ Confirms that distinct authored IFC item colors reach actual preview pixels. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { PNG } from "pngjs";

const [directory, fixture, exportPath] = process.argv.slice(2);
assert.ok(directory && fixture && exportPath);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(resolve(directory));
let browser;
try {
  browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, acceptDownloads: true });
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#file").setInputFiles(fixture);
  await page.locator("#entity option[value='16']").waitFor({ state: "attached" });
  const image = PNG.sync.read(await page.locator("#view").screenshot());
  let warm = 0;
  let cool = 0;
  let opaqueWarm = 0;
  let opaqueCool = 0;
  for (let index = 0; index < image.data.length; index += 4) {
    const [red, green, blue] = image.data.subarray(index, index + 3);
    if (red > 90 && red > 1.5 * blue && red > 1.4 * green) warm++;
    if (blue > 110 && blue > 2 * red && blue > 1.4 * green) cool++;
    if (red === 191 && green === 64 && blue === 32) opaqueWarm++;
    if (red === 32 && green === 64 && blue === 191) opaqueCool++;
  }
  assert.ok(warm > 500, `Expected a visible warm region, got ${warm} pixels`);
  assert.ok(cool > 500, `Expected a visible cool region, got ${cool} pixels`);
  assert.equal(opaqueWarm, 0, "The transparent item must blend with the scene");
  assert.ok(opaqueCool > 500, "The opaque item must retain its authored color");
  await page.locator("#entity").selectOption("16");
  await page.locator("#name").fill("Renamed styled wall");
  await page.locator("#apply").click();
  const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
  await download.saveAs(exportPath);
  await page.locator("#file").setInputFiles(exportPath);
  await page.locator("#entity").selectOption("16");
  assert.equal(await page.locator("#name").inputValue(), "Renamed styled wall");
  console.log(JSON.stringify({ warm, cool, opaqueWarm, opaqueCool }));
} finally {
  await browser?.close();
  await closeStaticSite(server);
}

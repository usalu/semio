/** 📤 Verifies exported files against the imported fixtures in both shipped editors. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as wait } from "node:timers/promises";
import { launchBrowser } from "./tests/browser.mjs";

const [folder, out, port = "7336"] = process.argv.slice(2);
if (!folder || !out) throw new Error("Usage: export.mjs <site folder> <output folder> [<port>]");
mkdirSync(out, { recursive: true });
const here = dirname(fileURLToPath(import.meta.url));
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", join(here, "serve.py"), folder, port], { stdio: "ignore" });
const origin = `http://localhost:${port}`;
const cases = [
  { route: "map", fixture: "drop.js", action: /^Export Map File/, filename: /\.geojson$/i },
  { route: "terrain", fixture: "asc.js", action: /^Export Elevation Grid/, filename: /\.asc$/i },
];
let browser;
try {
  await wait(1000);
  browser = await launchBrowser();
  const page = await browser.context.newPage();
  for (const { route, fixture, action, filename } of cases) {
    await page.goto(`${origin}/${route}/`);
    await page.waitForFunction(() => Array.from(document.querySelectorAll("canvas")).some((canvas) => canvas.clientWidth > 200 && canvas.clientHeight > 200), undefined, { timeout: 50000 });
    await page.waitForFunction(() => document.body.innerText.includes("Inspection") && !document.body.innerText.includes("The editor stopped"), undefined, { timeout: 20000 });
    const previousCount = await page.evaluate(() => Number(document.body.innerText.match(/Saved documents [(]([0-9]+)[)]/)?.[1] ?? 0));
    await page.evaluate(readFileSync(join(here, "page", fixture), "utf8"));
    await page.getByText(`Saved documents (${previousCount + 1})`, { exact: true }).waitFor({ timeout: 20000 });
    let terrainBeforeReload;
    if (route === "terrain") {
      const saved = page.getByRole("status").filter({ hasText: /^Saved in this browser\.$/ });
      await saved.waitFor({ timeout: 60000 });
      await page.getByText("File", { exact: true }).first().click();
      const beforeDownload = page.waitForEvent("download", { timeout: 22000 });
      await page.getByText(action).first().click({ timeout: 5000 });
      const chunks = [];
      for await (const chunk of await (await beforeDownload).createReadStream()) chunks.push(chunk);
      terrainBeforeReload = Buffer.concat(chunks).toString("utf8");
      await page.reload({ waitUntil: "domcontentloaded" });
      await page.waitForFunction(() => document.body.innerText.includes("Inspection") && !/Rebuilding|Opening|Loading semio|Reading|Restoring|The editor stopped/.test(document.body.innerText) && [...document.querySelectorAll("canvas")].some((canvas) => canvas.clientWidth > 200 && canvas.clientHeight > 200), undefined, { timeout: 60000 });
      await page.getByText(`Saved documents (${previousCount + 1})`, { exact: true }).waitFor({ timeout: 60000 });
    }
    await page.getByText("File", { exact: true }).first().click();
    const menu = await page.locator("[role=menu]").first().innerText({ timeout: 10000 });
    console.log(route, "File menu", JSON.stringify(menu));
    const downloadPending = page.waitForEvent("download", { timeout: 22000 });
    const run = async () => {
      await page.getByText(action).first().click({ timeout: 5000 });
      const execute = page.getByRole("button", { name: /^Execute/ });
      if (route === "map") await execute.click({ timeout: 8000 });
    };
    const [download] = await Promise.all([downloadPending, run()]);
    assert.match(download.suggestedFilename(), filename);
    const artifact = join(out, download.suggestedFilename());
    await download.saveAs(artifact);
    const source = readFileSync(artifact, "utf8");
    if (route === "map") {
      const file = JSON.parse(source);
      assert.equal(file.type, "FeatureCollection");
      const expected = [[7.44, 46.95], [7.45, 46.947], [7.447, 46.953]].map((coordinates, index) => ({
        type: "Feature", id: `be${index}`, properties: { label: `Bern ${index}` }, geometry: { type: "Point", coordinates },
      }));
      for (const feature of expected) assert.deepEqual(file.features.find(({ id }) => id === feature.id), feature);
    } else {
      assert.equal(source, terrainBeforeReload, "terrain ASC changed after reload");
      const lines = source.trim().split(/\r?\n/);
      assert.match(lines[0], /^ncols\s+129$/i);
      assert.match(lines[1], /^nrows\s+129$/i);
      assert.match(lines[6], /^nodata_value\s+/i);
      const samples = lines.slice(7).map((line) => line.trim().split(/\s+/).map(Number));
      assert.equal(samples.length, 129);
      assert.ok(samples.every((row) => row.length === 129 && row.every(Number.isFinite)));
      assert.equal(samples[0][0], 1400);
      const center = [149, 150].flatMap((x) => [149, 150].map((y) => 1400 + 600 * Math.sin(x / 30) * Math.cos(y / 26)));
      assert.ok(Math.abs(samples[64][64] - center.reduce((sum, value) => sum + value, 0) / center.length) < 0.001);
    }
    console.log(route, "exported", download.suggestedFilename(), Buffer.byteLength(source), "bytes");
  }
} finally {
  server.kill();
  await browser?.close();
}

/** 🗺️ Imports the GIS world-coordinate DXF fixture and verifies GeoJSON after reopening. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";

const [target, option, requestedFormat] = process.argv.slice(2);
const externalOrigin = /^https?:\/\//.test(target || "");
const port = externalOrigin ? undefined : option || "7362";
const format = (externalOrigin ? option : requestedFormat) || "dxf";
if (!target || !["dxf", "gpx"].includes(format)) throw Error("Usage: dxf-map.mjs <assembled site> [port] [dxf|gpx] | <origin> [dxf|gpx]");
const serverPath = fileURLToPath(new URL("./serve.py", import.meta.url));
const server = externalOrigin ? undefined : spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", serverPath, target, port], { stdio: "ignore" });
const origin = externalOrigin ? target : `http://localhost:${port}`;
const dxf = "0\nSECTION\n2\nENTITIES\n0\nCIRCLE\n8\n0\n10\n-70.5\n20\n-33.5\n40\n0.001\n0\nLINE\n8\n0\n10\n-70.5\n20\n-33.5\n11\n-70.0\n21\n-33.25\n0\nENDSEC\n0\nEOF\n";

const gpx = `<?xml version="1.0"?><gpx version="1.1" creator="semio-test" xmlns="http://www.topografix.com/GPX/1/1"><wpt lat="-33.5" lon="-70.5"/><rte><rtept lat="-33.5" lon="-70.5"/><rtept lat="-33.25" lon="-70"/></rte></gpx>`;

let browser;
try {
  if (server) await wait(1000);
  browser = await launchBrowser();
  const page = await browser.context.newPage();
  const diagnostics = [];
  page.on("console", (message) => { if (["warning", "error"].includes(message.type())) diagnostics.push(`${message.type()}: ${message.text()}`); });
  page.on("pageerror", (error) => diagnostics.push(`pageerror: ${error.message}`));

  const ready = () => page.waitForFunction(
    () => document.body.innerText.includes("Inspection")
      && !/Rebuilding|Opening|Loading semio|Reading|Restoring|The editor stopped/.test(document.body.innerText)
      && [...document.querySelectorAll("canvas")].some((canvas) => canvas.clientWidth > 200 && canvas.clientHeight > 200),
    undefined, { timeout: 60000 },
  );
  const exportMap = async () => {
  await page.getByText("File", { exact: true }).first().click();
  const downloadPending = page.waitForEvent("download", { timeout: 90000 });
  const [download] = await Promise.all([downloadPending, (async () => {
    await page.getByText(/^Export Map File/).first().click();
    await page.getByRole("button", { name: /^Execute/ }).click();
  })()]);
  const chunks = [];
  for await (const chunk of await download.createReadStream()) chunks.push(chunk);
  return JSON.parse(Buffer.concat(chunks).toString("utf8"));
  };
  const beforeCold = performance.now();
  await page.goto(`${origin}/map/`);
  await ready();
  const coldMs = Math.round(performance.now() - beforeCold);
  const before = await exportMap();
  const beforeImport = performance.now();
  await page.evaluate(({ source, format }) => {
    const canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
    const transfer = new DataTransfer();
    transfer.items.add(new File([source], `world.${format}`, { type: format === "gpx" ? "application/gpx+xml" : "application/dxf" }));
    const bounds = canvas.getBoundingClientRect();
    const options = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
    for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, options));
  }, { source: format === "gpx" ? gpx : dxf, format });
  try {
    await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 30000 });
  } catch (error) {
    console.error("Import drop did not produce a saved document; inspect status to distinguish rejection from no action", JSON.stringify({ body: (await page.locator("body").innerText()).slice(0, 10000), diagnostics }));
    throw error;
  }

  await ready();
  await page.getByRole("status").filter({ hasText: /^Saved in this browser\.$/ }).waitFor({ timeout: 60000 });
  const importMs = Math.round(performance.now() - beforeImport);

  const beforeReload = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 60000 });
  const reopenReadyMs = Math.round(performance.now() - beforeReload);
  const exported = await exportMap();
  const beforeById = new Map(before.features.map((feature) => [feature.id, feature]));
  const afterById = new Map(exported.features.map((feature) => [feature.id, feature]));
  assert.equal(beforeById.size, before.features.length);
  assert.equal(afterById.size, exported.features.length);
  for (const [id, feature] of beforeById) assert.deepEqual(afterById.get(id), feature);
  const added = exported.features.filter((feature) => !beforeById.has(feature.id));
  const point = added.find((feature) => feature.geometry?.type === "Point");
  const line = added.find((feature) => feature.geometry?.type === "LineString");
  assert.deepEqual(point?.geometry.coordinates, [-70.5, -33.5]);
  assert.deepEqual(line?.geometry.coordinates, [[-70.5, -33.5], [-70, -33.25]]);
  assert.equal(added.length, 2);
  console.log(JSON.stringify({ coldMs, importMs, reopenReadyMs, features: exported.features.length }));
} finally {
  server?.kill();
  await browser?.close();
}

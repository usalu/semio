/** 🗺️ Verifies a large saved map after Chromium reopens it and records startup timings. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";

const [folder, port = "7359", rawCount = "900"] = process.argv.slice(2);
const count = Number(rawCount);
if (!folder || !Number.isInteger(count) || count < 1 || count > 1000) {
  throw Error("Usage: map-reopen.mjs <assembled site> [port] [points, 1–1000]");
}
const serverPath = fileURLToPath(new URL("./serve.py", import.meta.url));
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", serverPath, folder, port], { stdio: "ignore" });
const origin = `http://localhost:${port}`;
const features = Array.from({ length: count }, (_, index) => ({
  type: "Feature",
  id: `benchmark-${index}`,
  properties: { label: `Bern point ${index}` },
  geometry: { type: "Point", coordinates: [7.4 + (index % 30) / 1000, 46.92 + Math.floor(index / 30) / 1000] },
}));

let browser;
try {
  await wait(1000);
  browser = await launchBrowser();
  const page = await browser.context.newPage();
  const ready = () => page.waitForFunction(
    () => document.body.innerText.includes("Inspection")
      && !/Rebuilding|Opening|Loading semio|Reading|Restoring|The editor stopped/.test(document.body.innerText)
      && [...document.querySelectorAll("canvas")].some((canvas) => canvas.clientWidth > 200 && canvas.clientHeight > 200),
    undefined, { timeout: 60000 },
  );
  const beforeCold = performance.now();
  await page.goto(`${origin}/map/`);
  await ready();
  const coldMs = Math.round(performance.now() - beforeCold);
  const beforeImport = performance.now();
  await page.evaluate((points) => {
    const canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
    const transfer = new DataTransfer();
    transfer.items.add(new File([JSON.stringify({ type: "FeatureCollection", features: points })], "bern-benchmark.geojson"));
    const bounds = canvas.getBoundingClientRect();
    const options = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
    for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, options));
  }, features);
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 90000 });
  await ready();
  const importMs = Math.round(performance.now() - beforeImport);

  const beforeReload = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 60000 });
  const reopenReadyMs = Math.round(performance.now() - beforeReload);
  await page.getByText("File", { exact: true }).first().click();
  const downloadPending = page.waitForEvent("download", { timeout: 90000 });
  const [download] = await Promise.all([downloadPending, (async () => {
    await page.getByText(/^Export Map File/).first().click();
    await page.getByRole("button", { name: /^Execute/ }).click();
  })()]);
  const chunks = [];
  for await (const chunk of await download.createReadStream()) chunks.push(chunk);
  const exported = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  const byId = new Map(exported.features.map((feature) => [feature.id, feature]));
  for (const feature of features) assert.deepEqual(byId.get(feature.id), feature);
  console.log(JSON.stringify({ count, coldMs, importMs, reopenReadyMs, reopenAndExportMs: Math.round(performance.now() - beforeReload) }));
} finally {
  server.kill();
  await browser?.close();
}

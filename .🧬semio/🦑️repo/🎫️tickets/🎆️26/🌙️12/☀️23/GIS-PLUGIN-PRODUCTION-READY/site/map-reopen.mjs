/** 🗺️ Verifies a large saved map after Chromium reopens it and records startup timings. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";
import { points, reconcile } from "./tests/map-reopen-fixture.mjs";

const [folder, port = "7359", rawCount = "900", rawEdits = "1"] = process.argv.slice(2);
const count = Number(rawCount), edits = Number(rawEdits);
if (!folder || !Number.isInteger(count) || count < 1 || count > 1000 || !Number.isInteger(edits) || edits < 1 || edits > 10) {
  throw Error("Usage: map-reopen.mjs <assembled site> [port] [points per edit, 1–1000] [edits, 1–10]");
}
const serverPath = fileURLToPath(new URL("./serve.py", import.meta.url));
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", serverPath, folder, port], { stdio: "ignore" });
const origin = `http://localhost:${port}`;
const features = points(count, 0);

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
  const drop = (points) => page.evaluate((points) => {
    const canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
    const transfer = new DataTransfer();
    transfer.items.add(new File([JSON.stringify({ type: "FeatureCollection", features: points })], "bern-benchmark.geojson"));
    const bounds = canvas.getBoundingClientRect();
    const options = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
    for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, options));
  }, points);
  await drop(features);
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 90000 });
  await ready();
  const importMs = Math.round(performance.now() - beforeImport);

  const exportMap = async () => {
    await page.getByText("File", { exact: true }).first().click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90000 }), (async () => {
      await page.getByText(/^Export Map File/).first().click();
      await page.getByRole("button", { name: /^Execute/ }).click();
    })()]);
    const chunks = [];
    for await (const chunk of await download.createReadStream()) chunks.push(chunk);
    return JSON.parse(Buffer.concat(chunks).toString("utf8"));
  };
  let baseline, batches = [];
  if (edits > 1) {
    await page.getByRole("status").filter({ hasText: /^Saved in this browser\.$/ }).waitFor({ timeout: 90000 });
    baseline = await exportMap();
    assert.equal(baseline.type, "FeatureCollection");
    const byId = new Map(baseline.features.map((feature) => [feature.id, feature]));
    for (const feature of features) assert.deepEqual(byId.get(feature.id), feature);
    for (let batch = 1; batch < edits; batch++) {
      await page.evaluate(() => {
        const state = { saving: false, saved: false };
        window.__benchmarkSave = state;
        new MutationObserver((_changes, observer) => {
          const notices = [...document.querySelectorAll("[role=status]")].map((node) => node.textContent);
          if (notices.includes("Saving in this browser…")) state.saving = true;
          if (state.saving && notices.includes("Saved in this browser.")) { state.saved = true; observer.disconnect(); }
        }).observe(document.body, { subtree: true, childList: true, characterData: true });
      });
      const batchPoints = points(count, batch);
      await drop(batchPoints);
      await page.waitForFunction(() => window.__benchmarkSave?.saved === true, undefined, { timeout: 90000 });
      batches.push(batchPoints);
    }
  }

  const beforeReload = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 60000 });
  const reopenReadyMs = Math.round(performance.now() - beforeReload);
  const exported = await exportMap();
  if (baseline) reconcile(baseline.features, batches, exported);
  const byId = new Map(exported.features.map((feature) => [feature.id, feature]));
  for (const feature of features) assert.deepEqual(byId.get(feature.id), feature);
  console.log(JSON.stringify({ count, ...(edits > 1 ? { edits, expectedCount: baseline.features.length + count * (edits - 1) } : {}), coldMs, importMs, reopenReadyMs, reopenAndExportMs: Math.round(performance.now() - beforeReload) }));
} finally {
  server.kill();
  await browser?.close();
}

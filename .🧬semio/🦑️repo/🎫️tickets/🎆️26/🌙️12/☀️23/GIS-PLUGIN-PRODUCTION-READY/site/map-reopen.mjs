/** 🗺️ Verifies a large saved map after Chromium reopens it and records startup timings. */
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "./tests/browser.mjs";
import { serverReady } from "./tests/server-ready.mjs";
import { readActiveDocument, waitForSavedRevision } from "./tests/saved-document.mjs";
import { stopOwnedChild } from "./tests/firefox-cleanup.mjs";
import { points, reconcile } from "./tests/map-reopen-fixture.mjs";

const [folder, port = "7359", rawCount = "900", rawEdits = "1", chooseFile] = process.argv.slice(2);
const count = Number(rawCount), edits = Number(rawEdits);
if (!folder || !Number.isInteger(count) || count < 1 || count > 4000 || !Number.isInteger(edits) || edits < 1 || edits > 10 || (chooseFile && chooseFile !== "--choose-file")) {
  throw Error("Usage: map-reopen.mjs <assembled site> [port] [points per edit, 1–4000] [edits, 1–10] [--choose-file]");
}
const releaseStage = fileURLToPath(new URL("../🗑️generated/site/n5", import.meta.url));
const isReleaseGate = resolve(folder) === resolve(releaseStage) && count === 4000 && edits === 1 && chooseFile === "--choose-file";
const receiptScript = fileURLToPath(new URL("./large-map-receipt.py", import.meta.url));
const receipt = (operation, before, measurement) => {
  const result = spawnSync("repo", ["tools", "exec", "--light", "python", "--", "-I", receiptScript, operation, folder, ...(before ? [before] : []), ...(measurement ? [JSON.stringify(measurement)] : [])], { encoding: "utf8" });
  if (result.status !== 0) throw Error(`Large Map receipt ${operation} failed: ${result.stderr}`);
  const value = result.stdout.trim();
  if (operation === "start" && !/^[0-9a-f]{64}$/u.test(value)) throw Error("Invalid large Map stage identity");
  return value;
};
const before = isReleaseGate ? receipt("start") : null;
const serverPath = fileURLToPath(new URL("./serve.py", import.meta.url));
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", serverPath, folder, port, "", "--ready"], { stdio: ["ignore", "pipe", "pipe"] });
const origin = `http://localhost:${port}`;
const features = points(count, 0);

let browser, releaseResult;
try {
  await serverReady(server);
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
  const drop = (points) => page.evaluate((points) => {
    const canvas = [...document.querySelectorAll("canvas")].sort((a, b) => b.clientWidth - a.clientWidth)[0];
    const transfer = new DataTransfer();
    transfer.items.add(new File([JSON.stringify({ type: "FeatureCollection", features: points })], "bern-benchmark.geojson"));
    const bounds = canvas.getBoundingClientRect();
    const options = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
    for (const type of ["dragenter", "dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, options));
  }, points);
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
  const contains = (result, expected) => {
    const byId = new Map(result.features.map((feature) => [feature.id, feature]));
    return expected.every((feature) => {
      try { assert.deepEqual(byId.get(feature.id), feature); return true; } catch { return false; }
    });
  };
  const awaitContent = async (expected) => {
    const end = Date.now() + 90000;
    while (Date.now() < end) {
      const result = await exportMap();
      if (contains(result, expected)) return result;
      await wait(250);
    }
    throw Error("Imported map content did not reach the document");
  };
  const importPoints = async (rows) => {
    if (!chooseFile) return drop(rows);
    await page.getByText("File", { exact: true }).first().click();
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.getByRole("menuitem", { name: /^Import Map File/ }).click(),
    ]);
    await chooser.setFiles({
      name: "bern-benchmark.geojson",
      mimeType: "application/geo+json",
      buffer: Buffer.from(JSON.stringify({ type: "FeatureCollection", features: rows })),
    });
  };
  const initialDocument = await readActiveDocument(page);
  const initial = await exportMap();
  if (isReleaseGate) assert.equal(initial.features.length, 305, "Release Map baseline must contain 305 features");
  const beforeImport = performance.now();
  await importPoints(features);
  await awaitContent(features);
  await page.getByRole("status").filter({ hasText: /^Saved in this browser\.?$/ }).waitFor({ timeout: 90000 });
  await ready();
  const importAndValidateMs = Math.round(performance.now() - beforeImport);
  let saved = await waitForSavedRevision(page, initialDocument);
  const firstDurableRevisionMs = Math.round(performance.now() - beforeImport);

  const batches = [features];
  for (let batch = 1; batch < edits; batch++) {
    const batchPoints = points(count, batch);
    await importPoints(batchPoints);
    await awaitContent(batchPoints);
    await page.getByRole("status").filter({ hasText: /^Saved in this browser\.?$/ }).waitFor({ timeout: 90000 });
    saved = await waitForSavedRevision(page, saved);
    batches.push(batchPoints);
  }

  const beforeReload = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await page.getByRole("status").filter({ hasText: /^Saved in this browser\.?$/ }).waitFor({ timeout: 60000 });
  const reopenReadyMs = Math.round(performance.now() - beforeReload);
  const exported = await exportMap();
  reconcile(initial.features, batches, exported);
  if (isReleaseGate) assert.equal(exported.features.length, 4305, "Release Map must contain 4,305 features");
  const mapCanvas = page.locator('canvas[role="application"][aria-label="Map"]');
  const reopenAndExportMs = Math.round(performance.now() - beforeReload);
  assert.equal((await readActiveDocument(page)).id, initialDocument.id, "Reload did not reopen the same saved Map");
  const selectionStart = performance.now();
  await mapCanvas.press("ControlOrMeta+a");
  await page.waitForFunction((count) => {
    const message = document.querySelector("[data-map-announcement]")?.textContent ?? "";
    const selected = /^([\d,]+) features selected$/u.exec(message.trim());
    return selected !== null && Number(selected[1].replace(/,/gu, "")) === count;
  }, exported.features.length, { timeout: 60000 });
  await mapCanvas.waitFor({ timeout: 15000 });
  assert.equal(await page.getByText(/gis2d\.play\.composite: ui\.fixed-capacity/u).count(), 0, "Select All exhausted the map render payload");
  const selectAllMs = Math.round(performance.now() - selectionStart);
  const clearStart = performance.now();
  await mapCanvas.press("Escape");
  await page.locator("[data-map-announcement]").filter({ hasText: /^Selection cleared[.]?$/u }).waitFor({ timeout: 15000 });
  await mapCanvas.waitFor({ timeout: 15000 });
  const clearSelectionMs = Math.round(performance.now() - clearStart);

  releaseResult = { initialCount: initial.features.length, actualCount: exported.features.length, coldMs, importAndValidateMs, firstDurableRevisionMs, selectAllMs, clearSelectionMs, reopenReadyMs, reopenAndExportMs };
  console.log(JSON.stringify({ count, edits, documentId: saved.id, savedRevision: saved.changed, expectedCount: initial.features.length + count * edits, ...releaseResult }));
} finally {
  try { await browser?.close(); } finally { await stopOwnedChild(server); }
}
if (isReleaseGate) receipt("finish", before, releaseResult);

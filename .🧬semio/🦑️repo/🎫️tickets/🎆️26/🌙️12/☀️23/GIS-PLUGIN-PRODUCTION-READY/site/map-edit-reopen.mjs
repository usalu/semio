/** 🗺️ Verifies a map feature edit survives a Chromium reload and preserves its exported coordinates. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { launchBrowser } from "./tests/browser.mjs";

const [folder, port = "7360"] = process.argv.slice(2);
if (!folder) throw new Error("Usage: map-edit-reopen.mjs <assembled site> [port]");
const serverPath = fileURLToPath(new URL("./serve.py", import.meta.url));
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", serverPath, folder, port], { stdio: "ignore" });
const origin = `http://localhost:${port}`;
const feature = {
  type: "Feature",
  id: "berne-edited",
  properties: { label: "Bern point" },
  geometry: { type: "Point", coordinates: [7.4, 46.92] },
};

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
  const exportMap = async () => {
    await page.getByText("File", { exact: true }).first().click();
    const [download] = await Promise.all([
      page.waitForEvent("download", { timeout: 90000 }),
      (async () => {
        await page.getByText(/^Export Map File/).first().click();
        await page.getByRole("button", { name: /^Execute/ }).click();
      })(),
    ]);
    const chunks = [];
    for await (const chunk of await download.createReadStream()) chunks.push(chunk);
    return JSON.parse(Buffer.concat(chunks).toString("utf8"));
  };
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
  }, [feature]);
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 90000 });
  await ready();
  const importMs = Math.round(performance.now() - beforeImport);

  const saved = page.getByRole("status").filter({ hasText: /^Saved in this browser\.$/ });
  await saved.waitFor({ timeout: 90000 });
  const original = await exportMap();
  assert.equal(original.type, "FeatureCollection");
  assert.deepEqual(original.features.find(({ id }) => id === feature.id), feature);
  const map = page.getByRole("application", { name: "Map", exact: true }).and(page.locator("canvas"));
  await map.press("PageDown");
  const announcement = page.getByRole("status").and(page.locator("[data-map-announcement]"));
  try {
    await announcement.filter({ hasText: /selected/i }).waitFor({ state: "attached", timeout: 15000 });
  } catch (error) {
    const details = await page.locator("[data-map-announcement]").allTextContents();
    throw new Error(`The map did not announce a keyboard selection. Observed: ${JSON.stringify(details)}`, { cause: error });
  }
  const label = page.getByRole("textbox", { name: "Label", exact: true });
  await label.waitFor({ timeout: 15000 });
  const selectedLabel = await label.inputValue();
  const candidates = original.features.filter((item) => item.properties?.label === selectedLabel);
  assert.equal(candidates.length, 1, `Could not identify the keyboard selection by label: ${selectedLabel}`);
  await page.evaluate(() => {
    const state = { saving: false, saved: false };
    window.__mapEditSave = state;
    new MutationObserver(() => {
      const notices = [...document.querySelectorAll('[role="status"]')].map((node) => node.textContent);
      if (notices.includes("Saving in this browser…")) state.saving = true;
      if (state.saving && notices.includes("Saved in this browser.")) state.saved = true;
    }).observe(document.body, { subtree: true, childList: true, characterData: true });
  });
  const updatedLabel = "Edited map feature";
  await label.fill(updatedLabel);
  await label.press("Tab");
  await page.waitForFunction(() => window.__mapEditSave?.saved === true, undefined, { timeout: 90000 });
  const selected = candidates[0];
  selected.properties.label = updatedLabel;
  if (Object.hasOwn(selected.properties, "name")) selected.properties.name = updatedLabel;
  const beforeReload = performance.now();
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 60000 });
  const reopenReadyMs = Math.round(performance.now() - beforeReload);
  const exported = await exportMap();
  assert.equal(exported.type, original.type);
  assert.equal(exported.features.length, original.features.length);
  const changed = original.features.filter((item, index) => !isDeepStrictEqual(exported.features[index], item));
  assert.deepEqual(changed.map(({ id }) => id), [], "Unexpected GeoJSON feature changes after reload");
  console.log(JSON.stringify({ coldMs, importMs, reopenReadyMs, reopenAndExportMs: Math.round(performance.now() - beforeReload) }));
} finally {
  server.kill();
  await browser?.close();
}

/** 🧪️ Uses real quick exports and reads the downloaded files with independent decoders. */
const assert = require("node:assert/strict");
const { readFile, writeFile } = require("node:fs/promises");
const { join } = require("node:path");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18794";
const labels = {
  en: { quick: "Quick export formats", sheet: "Sheet" },
  de: { quick: "Formate für den Schnellexport", sheet: "Blatt" },
};

async function exportPanel(page) {
  const button = page.locator('button[aria-controls="asset-export"]');
  await button.waitFor();
  if (await button.getAttribute("aria-expanded") !== "true") await button.click();
  const panel = page.locator("#asset-export");
  await panel.getByRole("heading", { name: "Export", exact: true }).waitFor();
  return panel;
}

async function download(page, action) {
  const pending = page.waitForEvent("download", { timeout: 60000 });
  await action.click();
  const file = await pending;
  assert.equal(await file.failure(), null);
  return { name: file.suggestedFilename(), bytes: await readFile(await file.path()) };
}

async function check(browser, engine, touch, language) {
  const width = touch ? 320 : 1440;
  const page = await browser.newPage({ viewport: { width, height: 844 }, hasTouch: touch, locale: language === "en" ? "en-US" : "de-DE", acceptDownloads: true });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.setDefaultTimeout(25000);
  try {
    await page.goto(origin + "/#/humans/walking-commuter", { waitUntil: "commit" });
    const panel = await exportPanel(page);
    const { quick, sheet: sheetName } = labels[language];
    const trigger = panel.getByRole("button", { name: quick, exact: true });
    const sheet = panel.getByLabel(sheetName, { exact: true });
    await sheet.selectOption("all-views");
    if (touch) {
      const bounds = await trigger.boundingBox();
      assert(bounds && bounds.width >= 44 && bounds.height >= 44);
      await trigger.tap();
    } else {
      await trigger.focus();
      await page.keyboard.press("ArrowDown");
    }
    const menu = page.getByRole("menu", { name: quick, exact: true });
    await menu.waitFor();
    const box = await menu.boundingBox();
    assert(box && box.x >= 0 && box.x + box.width <= width + 1);
    await page.keyboard.press("Escape");
    assert(await trigger.evaluate((button) => button === document.activeElement));
    await trigger.click();
    const pdf = await download(page, menu.getByRole("menuitem", { name: "PDF", exact: true }));
    assert.match(pdf.name, /\.pdf$/u);
    const { getDocument } = await import("pdfjs-dist/legacy/build/pdf.mjs");
    const document = await getDocument({ data: Uint8Array.from(pdf.bytes) }).promise;
    assert.equal(document.numPages, 1);
    await document.destroy();
    assert.equal(await sheet.inputValue(), "all-views");
    if (engine === "chromium" && touch && process.env.STAFFAGE_QUICK_DWG) {
      await trigger.click();
      const dwg = await download(page, menu.getByRole("menuitem", { name: "DWG", exact: true }));
      assert.match(dwg.name, /\.dwg$/u);
      assert.equal(dwg.bytes.subarray(0, 6).toString(), "AC1024");
      await writeFile(join(process.env.STAFFAGE_PROBE_DOWNLOADS, "quick.dwg"), dwg.bytes);
    }
    await page.goto(origin + "/#/humans/walking-commuter?vp=model", { waitUntil: "commit" });
    const model = await exportPanel(page);
    await model.getByRole("button", { name: quick, exact: true }).click();
    const formats = page.getByRole("menu", { name: quick, exact: true });
    assert.equal(await formats.getByRole("menuitem", { name: "DXF", exact: true }).getAttribute("aria-disabled"), "true");
    const fbx = await download(page, formats.getByRole("menuitem", { name: /^FBX/u }));
    assert.match(fbx.name, /\.fbx$/u);
    const { FBXLoader } = await import("three/addons/loaders/FBXLoader.js");
    const buffer = fbx.bytes.buffer.slice(fbx.bytes.byteOffset, fbx.bytes.byteOffset + fbx.bytes.byteLength);
    const scene = new FBXLoader().parse(buffer, "");
    assert(scene.animations.some((clip) => clip.tracks.length > 0));
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, width, language, pdfPages: 1, detailedSheet: "all-views", animationClips: scene.animations.length }));
  } finally { await page.close(); }
}

(async () => {
  for (const [engine, api, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    if (process.env.STAFFAGE_QUICK_ENGINE && process.env.STAFFAGE_QUICK_ENGINE !== engine) continue;
    const browser = await api.launch({ headless: true, ...options, downloadsPath: process.env.STAFFAGE_PROBE_DOWNLOADS });
    try {
      await check(browser, engine, true, engine === "chromium" ? "en" : "de");
      if (!process.env.STAFFAGE_QUICK_TOUCH_ONLY) await check(browser, engine, false, engine === "chromium" ? "de" : "en");
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });

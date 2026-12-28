import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction, seatLocale } from "@semio-tech/framework-os-dev/testing/program-matrix";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { verifyRasterKeyboardSelection } from "./raster-keyboard-selection-gate.ts";
import fixture from "./raster-keyboard-selection.fixture.json" with { type: "json" };

const address = process.argv[2];
assert(address && !address.startsWith("--"), "Pass a running React Raster URL");
const browser = await chromium.launch({ headless: true, args: browserArgs });
try {
  const context = await browser.newContext({ locale: fixture.locale, viewport: { width: 1600, height: 1050 } });
  try {
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    assert((await page.goto(address, { waitUntil: "domcontentloaded", timeout: 180000 }))?.ok());
    await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout: 180000 });
    assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
    await dismissIntroduction(page);
    await seatLocale(page, "en");
    await verifyRasterKeyboardSelection(page);
    assert.deepEqual(errors, []);
    console.log("Passed keyboard layer deselection and empty-selection inspection with Control and Meta.");
  } finally { await context.close(); }
} finally { await browser.close(); }

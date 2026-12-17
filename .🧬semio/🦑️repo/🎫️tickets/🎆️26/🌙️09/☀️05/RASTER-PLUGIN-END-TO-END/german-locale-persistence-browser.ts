import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction, seatLocale } from "@semio-tech/framework-os-dev/testing/program-matrix";

const address = process.argv[2];
assert(address && !address.startsWith("--"), "Pass the normal React Raster URL");
const browser = await chromium.launch({ headless: false, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US" });
const page = await context.newPage();
const errors: string[] = [];
page.on("pageerror", error => errors.push(error.message));
async function ready() {
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 180000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "The shell must start successfully");
  await dismissIntroduction(page);
  await page.locator('[data-surface-id$=":raster-composite"] canvas').first().waitFor({ state: "visible", timeout: 180000 });
}
async function checkLocale(shell: string, tool: string) {
  const rail = page.getByRole("button", { name: shell, exact: true });
  await rail.waitFor({ state: "visible", timeout: 30000 });
  if (await rail.getAttribute("aria-pressed") !== "true") await rail.click();
  await page.getByRole("tab", { name: tool, exact: true }).waitFor({ state: "visible", timeout: 30000 });
}
try {
  const response = await page.goto(address, { waitUntil: "domcontentloaded" });
  assert(response?.ok(), "Raster preview must respond successfully");
  await ready();
  await seatLocale(page, "en");
  await checkLocale("Tool", "Bucket");
  await seatLocale(page, "de");
  await checkLocale("Werkzeug", "Farbeimer");
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await checkLocale("Werkzeug", "Farbeimer");
  await seatLocale(page, "en");
  await checkLocale("Tool", "Bucket");
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready();
  await checkLocale("Tool", "Bucket");
  assert.deepEqual(errors, []);
  console.log("[LOCALE] German and English selections survive reload in an isolated English browser context");
} finally {
  await context.close();
  await browser.close();
}

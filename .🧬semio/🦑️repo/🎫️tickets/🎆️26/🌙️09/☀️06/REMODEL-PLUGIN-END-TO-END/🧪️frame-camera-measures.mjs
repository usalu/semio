/** 📐️ Exercises a camera edit from Frames options against a packaged Remodel site. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, readdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [origin, destination] = process.argv.slice(2);
const out = resolve(destination);
await mkdir(out, { recursive: true });
const downloads = join(ticket, "🗑️generated/31-reconstructed-input/downloads");
const archive = join(downloads, (await readdir(downloads)).find(name => name.endsWith(".semio-archive")));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, expect } = createRequire(join(root, "package.json"))("@playwright/test");
const browser = await chromium.launch({ channel: "chromium", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
const report = { steps: [], errors: [] };
page.on("pageerror", error => report.errors.push(error.message));
page.on("console", event => { if (event.type() === "error") report.errors.push(event.text()); });
const frames = page.locator('[id="framework.window.remodelingFrames"]');
const options = page.getByRole("button", { name: /^Window Options Click/ });
const position = page.getByRole("spinbutton", { name: "X", exact: true });
const published = () => position.evaluate(node => {
  const value = node.closest("[data-published-value]")?.getAttribute("data-published-value");
  return value == null ? NaN : Number(value);
});

try {
  await page.goto(origin, { timeout: 120_000 });
  const sample = page.locator("[data-semio-sample-offer]").getByRole("button", { name: "Close", exact: true });
  await sample.click({ timeout: 60_000 });
  await page.locator('[id="ui.menuBar.file"]').first().click();
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    page.locator('[id$="#editor.importArtifactDocument"]').first().click(),
  ]);
  await chooser.setFiles(archive);
  const gallery = frames.getByRole("region", { name: "All photos" });
  const cards = gallery.getByRole("list").getByRole("button");
  await expect(cards).toHaveCount(24, { timeout: 180_000 });
  await expect(page.locator('[data-semio-browser-documents="saved"]')).toBeVisible({ timeout: 120_000 });
  await cards.nth(1).click();
  await expect(frames.getByRole("button", { name: "All photos", exact: true })).toBeVisible();
  await expect(options).toHaveCount(2);
  await options.nth(1).click();
  const field = position;
  await expect(field).toBeVisible();
  const original = await published();
  assert.ok(Number.isFinite(original));
  await field.fill(String(original + 0.2));
  await field.press("Escape");
  await expect.poll(async () => Number(await field.inputValue())).toBeCloseTo(original, 5);
  assert.equal(await published(), original);
  const edited = String(Number((original + 0.1).toFixed(6)));
  await field.fill(edited);
  await field.press("Enter");
  await expect.poll(published).toBe(Number(edited));
  report.steps.push("Updated the selected camera from the Frames window");
  await options.nth(1).click();
  await expect(position).toHaveCount(0);
  await options.first().click();
  await expect.poll(published).toBe(Number(edited));
  report.steps.push("Observed the same update in the Model window");
  await position.blur();
  await page.keyboard.press(process.platform === "darwin" ? "Meta+z" : "Control+z");
  await expect.poll(published).toBeCloseTo(original, 5);
  report.steps.push("Restored the original camera position with Undo");
  const increment = page.locator('[data-slot="window-measure-number"]:visible').filter({ has: position }).locator('[data-slot="stepper-plus"]');
  await increment.focus();
  await increment.press("Enter");
  await expect.poll(published).toBeCloseTo(original + 0.001, 5);
  report.steps.push("Committed an increment with the keyboard");
  await expect(page.locator('[data-semio-browser-documents="saved"]')).toBeVisible({ timeout: 120_000 });
  await page.reload({ timeout: 120_000 });
  const back = frames.getByRole("button", { name: "All photos", exact: true });
  await expect(cards.first().or(back)).toBeVisible({ timeout: 120_000 });
  if (await back.isVisible()) await back.click();
  await expect(cards).toHaveCount(24);
  await cards.nth(1).click();
  await expect(back).toBeVisible();
  if (!(await position.isVisible())) await options.nth(1).click();
  await expect.poll(published).toBeCloseTo(original + 0.001, 5);
  report.steps.push("Reloaded the document with the camera edit intact");
  assert.deepEqual(report.errors, []);
} catch (error) {
  report.failure = error.message;
  report.controls = await options.evaluateAll(nodes => nodes.map(node => node.parentElement.outerHTML.slice(0, 1000))).catch(() => []);
  await page.screenshot({ path: join(out, "failure.png") }).catch(() => {});
  throw error;
} finally {
  await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
}

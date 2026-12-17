/** ⌨️ Exercises Draw's Paste remapping through the ordinary Hotkeys controls and one authored document. */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { commandExecuteId, openCommandForm } from "./command-panel-28.mjs";

const [origin, output, locale] = process.argv.slice(2);
assert(origin && output && (locale === "en" || locale === "de"));
const root = process.cwd();
const ticket = resolve(import.meta.dir, "🗑️generated");
assert(resolve(output).startsWith(ticket + "/"));
await mkdir(output);
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { repoCacheDirectory } = require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(root, "tools", "ms-playwright");
const { chromium } = require("playwright");
const report = { outcome: "incomplete", errors: [], observations: {} };
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await browser.newPage({ locale, viewport: { width: 1600, height: 1000 } });
const target = new URL(origin);
target.searchParams.set("plugin", "draw");
target.searchParams.set("lang", locale);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const remapped = "Alt+Shift+P";
const guestSha = "b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a";
const receiptUrl = new URL("/" + ["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), origin);
const verifyGuest = async () => {
  const response = await fetch(receiptUrl);
  assert.equal(response.status, 200);
  const { wasmSha256 } = await response.json();
  assert.equal(wasmSha256, guestSha);
  return wasmSha256;
};

try {
  page.on("pageerror", error => report.errors.push(String(error)));
  report.observations.guestBefore = await verifyGuest();
  await page.goto(target.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw", undefined, { timeout: 90000 });
  const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
  const layers = async () => {
    if (!await status.isVisible()) await engagement.click({ timeout: 12000 });
    const text = await status.textContent({ timeout: 5000 });
    return Number(text?.match(/(\d+) (?:layers?|Ebenen?) ·/)?.[1] ?? -1);
  };
  const waitLayers = async expected => {
    const limit = Date.now() + 12000;
    let observed;
    while (Date.now() < limit) {
      observed = await layers();
      if (observed === expected) return observed;
      await page.waitForTimeout(150);
    }
    assert.equal(observed, expected);
  };
  await page.locator('[id="playground.navbar.fixture"]').click();
  await page.getByRole("option", { name: locale === "de" ? "Leere Zeichnung" : "Blank Drawing", exact: true }).click();
  await waitLayers(0);
  const add = await openCommandForm(page, "addLayer");
  await add.arg("kind").click();
  await page.getByRole("option", { name: locale === "de" ? "Rechteck" : "Rectangle", exact: true }).click();
  await add.execute.click();
  await waitLayers(1);
  const choose = page.locator('[id="action.selectAll"]').first();
  if (await choose.isVisible()) await choose.click();
  else {
    await canvas.focus();
    await page.keyboard.press(mod + "+a");
  }
  await canvas.focus();
  await page.keyboard.press(mod + "+c");
  const settings = page.locator('button[id="framework.settings"]').first();
  await settings.click({ timeout: 10000 });
  const keys = page.locator('[id="framework.settings.keybindings"]').first();
  await keys.click({ timeout: 10000 });
  const capture = page.locator('button[id="framework.settings.keybindings.capture.paste"]').first();
  await capture.click({ timeout: 10000 });
  report.observations.focus = await page.evaluate(() => document.activeElement?.outerHTML.slice(0, 1000));
  await page.keyboard.press(remapped);
  const controls = capture.locator("..").locator("..").locator("..");
  await page.waitForTimeout(500);
  report.observations.settings = await keys.evaluate(node => node.closest('[role=dialog]')?.innerText);
  report.observations.binding = await controls.innerText();
  assert.match(report.observations.binding, /(?:[⌥⇧]|Alt|Shift).*P/iu);
  await settings.click({ timeout: 10000 });
  await canvas.focus();
  await page.keyboard.press(mod + "+v");
  await page.waitForTimeout(900);
  const staleForm = await page.locator('[id="' + commandExecuteId("paste") + '"]').first().isVisible();
  const old = await layers();
  report.observations.oldChord = { layers: old, openedPaste: staleForm };
  await canvas.focus();
  await page.keyboard.press(remapped);
  await waitLayers(2);
  report.observations.newChord = { layers: await layers() };
  assert.deepEqual(report.observations.oldChord, { layers: 1, openedPaste: false });
  await settings.click({ timeout: 10000 });
  if (!await capture.isVisible()) await keys.click({ timeout: 10000 });
  const reset = page.locator('button[id="framework.settings.keybindings.reset.paste"]').first();
  await reset.click({ timeout: 10000 });
  report.observations.resetBinding = await controls.innerText();
  assert.match(report.observations.resetBinding, /(?:[⌘]|Ctrl|Control).*V/iu);
  await settings.click({ timeout: 10000 });
  await canvas.focus();
  await page.keyboard.press(remapped);
  await page.waitForTimeout(600);
  assert.equal(await layers(), 2);
  await canvas.focus();
  await page.keyboard.press(mod + "+v");
  await waitLayers(3);
  report.observations.reset = { layers: await layers() };
  report.observations.guestAfter = await verifyGuest();
  assert.equal(report.errors.length, 0);
  report.outcome = "passed";
} catch (error) {
  report.failure = String(error);
  report.outcome = "failed";
  await page.screenshot({ path: join(output, "state.png") }).catch(() => undefined);
  throw error;
} finally {
  await writeFile(join(output, "report.json"), JSON.stringify(report, null, 2));
  await browser.close();
}

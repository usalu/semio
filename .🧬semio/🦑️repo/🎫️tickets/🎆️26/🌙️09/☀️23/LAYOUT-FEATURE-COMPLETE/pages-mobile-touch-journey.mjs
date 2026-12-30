/** 📱️ Exercises Layout page navigation, composition and Preview using Chromium touch. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const fixture = JSON.parse(await readFile(new URL("./layout-touch-acceptance.json", import.meta.url), "utf8"));
const id = value => `[id=${JSON.stringify(value)}]`;
const tabId = value => `[data-tab-id=${JSON.stringify(value)}]:visible`;
const blueprint = { id: "layout-blueprint", segment: "layoutBlueprint" };
const preview = { id: "layout-preview", segment: "layoutPreview" };
const addFrame = "app.layout.s.layout.layout@1/*#editor.addFrame";

/** 🎨️ Counts newly visible rectangle fill pixels between two equally sized captures. */
export async function countNewRectanglePixels(before, after, frame = fixture.frame) {
  const { default: sharp } = await import("sharp");
  const decode = bytes => sharp(bytes).toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const [base, edited] = await Promise.all([decode(before), decode(after)]);
  assert.deepEqual([edited.info.width, edited.info.height], [base.info.width, base.info.height]);
  const color = [frame.red, frame.green, frame.blue];
  const matches = (bytes, i) => bytes[i + 3] === 255 && color.every((expected, channel) => Math.abs(bytes[i + channel] - expected) <= frame.tolerance);
  let count = 0;
  for (let i = 0; i < base.data.length; i += 4) {
    if (matches(edited.data, i) && !matches(base.data, i)) count++;
  }
  return count;
}

if (import.meta.main) {
  const address = process.argv[2] ?? process.env.SEMIO_PROBE_URL;
  assert.ok(address, "Pass the live standalone Layout origin or set SEMIO_PROBE_URL");
  const url = new URL(address);
  url.searchParams.set("plugin", "layout");
  url.searchParams.set("example", fixture.example);
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const out = await mkdtemp(join(generated, "touch-"));
  const report = { url: url.href, stage: "launch", errors: [] };
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  const browser = await chromium.launch({ channel: "chromium", headless: true });
  try {
    const context = await browser.newContext({ viewport: fixture.viewport, screen: fixture.viewport, locale: "en-US", isMobile: true, hasTouch: true });
    const page = await context.newPage();
    page.setDefaultTimeout(45_000);
    page.on("pageerror", error => report.errors.push(error.message));
    page.on("console", message => { if (message.type() === "error") report.errors.push(message.text()); });
    const mobilePanel = page.locator(id("ui.mobilePanel.toggle") + ":visible");
    const canvas = window => page.locator(`[data-surface-id=${JSON.stringify("window:" + window.id)}] canvas:not([aria-hidden="true"]):visible`);
    const touchWindow = async window => {
      const tab = page.locator(`[data-slot="mode-dock-tab"][data-window-id=${JSON.stringify(window.id)}]:visible`);
      await tab.waitFor();
      if (await tab.getAttribute("data-active") !== "true") await tab.getByRole("tab").tap();
      await tab.and(page.locator('[data-active="true"]')).waitFor();
      await canvas(window).waitFor();
    };
    const pageChoice = window => page.locator(`${id(window.id + "/page")}[role="combobox"]:visible`);
    const measures = window => page.locator(id(`framework.window.${window.segment}.measures.unfold`) + ":visible");
    const showPageChoice = async window => {
      const trigger = pageChoice(window);
      if (!await trigger.isVisible()) await measures(window).tap();
      await trigger.waitFor();
      return trigger;
    };
    const touchOption = async (trigger, value) => {
      await trigger.tap();
      const controls = await trigger.getAttribute("aria-controls");
      assert.ok(controls, "The touch control identifies its options");
      await page.locator(`${id(controls)} [role="option"][data-value=${JSON.stringify(value)}]:visible`).tap();
    };
    const selectPage = async (window, value) => {
      await touchWindow(window);
      const trigger = await showPageChoice(window);
      await touchOption(trigger, value);
      await expectPage(trigger, value);
    };
    const expectPage = (trigger, value) => trigger.and(page.locator(`[data-published-value=${JSON.stringify(value)}]`)).waitFor();
    const settlePreview = async () => {
      const deadline = Date.now() + 45_000;
      let prior;
      while (Date.now() < deadline) {
        const current = await canvas(preview).screenshot();
        if (prior?.equals(current)) return current;
        prior = current;
        await page.waitForTimeout(200);
      }
      throw new Error("Preview did not settle on the touch viewport");
    };
    try {
      report.stage = "boot touch viewport";
      await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
      await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "layout", null, { timeout: 180_000 });
      await mobilePanel.waitFor();
      assert.deepEqual(await page.evaluate(() => [document.documentElement.clientWidth, document.documentElement.scrollWidth, navigator.maxTouchPoints > 0]), [fixture.viewport.width, fixture.viewport.width, true]);

      report.stage = "touch page selection";
      await touchWindow(blueprint);
      await expectPage(await showPageChoice(blueprint), fixture.initialPage);
      await selectPage(blueprint, fixture.editPage);
      await touchWindow(preview);
      await expectPage(await showPageChoice(preview), fixture.initialPage);
      await selectPage(preview, fixture.editPage);
      const before = await settlePreview();
      await writeFile(join(out, "before.png"), before);

      report.stage = "touch Add Frame";
      await touchWindow(blueprint);
      await mobilePanel.tap();
      const category = page.locator(tabId("command.category.document"));
      if (!await category.isVisible()) await page.locator(tabId("framework.category.command")).tap();
      await category.tap();
      const row = `command.${addFrame}`;
      await page.locator(`[role="treeitem"]:is(${id(row)},[id$=${JSON.stringify("/" + row)}]):visible`).tap();
      await touchOption(page.locator(`${id(row + ".arg.kind")} [role="combobox"]:visible`), fixture.frame.kind);
      await page.locator(id(`command-${addFrame}-execute`) + ":visible").tap();
      const openPanel = mobilePanel.and(page.locator('[aria-pressed="true"]'));
      if (await openPanel.isVisible()) await openPanel.tap();
      await openPanel.waitFor({ state: "hidden" });

      report.stage = "Preview shows the new rectangle";
      await touchWindow(preview);
      const deadline = Date.now() + 45_000;
      while (Date.now() < deadline) {
        const after = await settlePreview();
        report.newPreviewPixels = await countNewRectanglePixels(before, after);
        if (report.newPreviewPixels >= fixture.minimumNewPreviewPixels) {
          await writeFile(join(out, "after.png"), after);
          break;
        }
        await page.waitForTimeout(200);
      }
      assert.ok(report.newPreviewPixels >= fixture.minimumNewPreviewPixels, "The edited page gained the rectangle's fill in Preview");
      assert.deepEqual(report.errors, []);
      report.stage = "complete";
      console.log(JSON.stringify(report));
    } catch (error) {
      report.failure = error.message;
      await page.screenshot({ path: join(out, "failure.png"), timeout: 5_000 }).catch(() => undefined);
      throw new Error(`Mobile touch journey failed at ${report.stage}`, { cause: error });
    }
  } finally {
    await browser.close();
    await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  }
}

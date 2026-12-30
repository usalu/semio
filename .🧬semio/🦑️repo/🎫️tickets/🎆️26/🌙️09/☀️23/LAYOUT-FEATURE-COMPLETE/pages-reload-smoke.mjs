/** 💾 Exercises a Layout edit through browser autosave and reload. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const require = createRequire(new URL("../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-react-journey.mjs", import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = require("playwright");
const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:54022/?plugin=layout&example=demo";
const marker = "Reload smoke " + Date.now();
const keepPreviewPage = process.env.SEMIO_LAYOUT_KEEP_PREVIEW_PAGE === "1";
const id = value => `[id=${JSON.stringify(value)}]`;
const storyContent = "layout-play-inspector.selected.story.story-1.content";
const storyText = `textarea[id*=${JSON.stringify(storyContent + ".span.0.")}]`;
const browser = await chromium.launch({ channel: "chromium", headless: true });
let stage = "launch";
const browserErrors = [];
try {
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
  const page = await context.newPage();
  page.setDefaultTimeout(45000);
  page.on("pageerror", error => browserErrors.push(error.message));
  page.on("console", message => { if (message.type() === "error") browserErrors.push(message.text()); });
  const previewPage = async () => {
    const trigger = page.locator(`${id("layout-preview/page")}[role="combobox"]:visible`);
    if (!await trigger.count()) await page.locator(`${id("framework.window.layoutPreview.measures.unfold")}:visible`).click();
    await trigger.waitFor();
    return trigger;
  };
  const artifact = () => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  const inspector = () => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.inspection"]:visible');
  const textInput = () => inspector().locator(`${storyText}:visible`);
  const panel = async (name, locate) => { if (!await locate().count()) await page.locator(`[data-tab-id=${JSON.stringify(name)}]:visible`).click(); await locate().waitFor(); };
  const openStory = async () => {
    if (keepPreviewPage) {
      const blueprint = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"]:visible');
      if (await blueprint.getAttribute("data-active") !== "true") await blueprint.getByRole("tab").click();
      await blueprint.and(page.locator('[data-active="true"]')).waitFor();
    }
    await panel("framework.panel.artifact", artifact);
    await artifact().locator(`${id("panel:framework.panel.artifact/layout-document.page.page-1")}:visible`).click();
    await artifact().locator(`${id("panel:framework.panel.artifact/frame-text-1")}:visible`).click();
    await panel("framework.panel.inspection", inspector);
    const disclosure = inspector().locator(`[id$=${JSON.stringify(storyContent)}]:visible`);
    await textInput().or(disclosure).first().waitFor();
    if (!await textInput().count()) await disclosure.click();
    await textInput().waitFor();
    assert.equal(await textInput().count(), 1);
  };
  const boot = async () => { await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout", null, { timeout: 180000 }); };
  stage = "boot";
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 90000 });
  await boot();
  if (keepPreviewPage) {
    stage = "change Preview page";
    const trigger = await previewPage();
    await trigger.click();
    const controls = await trigger.getAttribute("aria-controls");
    assert.ok(controls);
    await page.locator(`${id(controls)} [role="option"][data-value="page-2"]:visible`).click();
    await trigger.and(page.locator(`[data-published-value="page-2"]`)).waitFor();
  }
  stage = "open story";
  await openStory();
  const previous = await textInput().inputValue();
  assert.ok(previous && previous !== marker, "demo has original story text");
  const original = await textInput().elementHandle();
  assert.ok(original);
  stage = "commit edit";
  await textInput().fill(marker);
  await textInput().press("Tab");
  await page.waitForFunction(({ old, value, selector }) => !old.isConnected && [...document.querySelectorAll(selector)].some(e => e.value === value && e !== document.activeElement), { old: original, value: marker, selector: storyText }, { timeout: 90000 });
  await original.dispose();
  stage = "autosave";
  await page.locator('[data-semio-browser-documents="saved"]:visible').waitFor({ timeout: 120000 });
  if (keepPreviewPage) assert.equal(await (await previewPage()).getAttribute("data-published-value"), "page-2", "Preview is on Page 2 before reload");
  console.log("saved", JSON.stringify({ marker, previous }));
  stage = "reload";
  await page.reload({ waitUntil: "domcontentloaded", timeout: 90000 });
  await boot();
  if (keepPreviewPage) console.log("Preview after boot", await (await previewPage()).getAttribute("data-published-value"));
  stage = "verify restored story";
  await openStory();
  await page.waitForFunction(({ value, selector }) => [...document.querySelectorAll(selector)].some(e => e.value === value), { value: marker, selector: storyText }, { timeout: 120000 });
  assert.equal(await textInput().inputValue(), marker);
  if (keepPreviewPage) {
    stage = "verify restored Preview page";
    const trigger = await previewPage();
    try {
      await trigger.and(page.locator(`[data-published-value="page-2"]`)).waitFor({ timeout: 15000 });
    } catch (error) {
      throw new Error(`Preview restored ${await trigger.getAttribute("data-published-value")} instead of Page 2`, { cause: error });
    }
  }
  assert.deepEqual(browserErrors, []);
  console.log("PASS restored", JSON.stringify({ marker, previewPage: keepPreviewPage ? "page-2" : undefined }));
  await context.close();
} catch (error) {
  console.error("FAIL", stage, error.stack ?? error);
  for (const browserError of browserErrors) console.error("BROWSER", browserError);
  process.exitCode = 1;
} finally { await browser.close(); }

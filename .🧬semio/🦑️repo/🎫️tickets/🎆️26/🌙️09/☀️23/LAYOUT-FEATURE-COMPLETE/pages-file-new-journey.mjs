/** 🆕️ Verifies that standalone Layout creates a blank document and keeps the previous edit. */
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { awaitLayoutDownload } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/layout-download-wait.mjs";

const fixture = JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/new-document.json", import.meta.url), "utf8"));
const id = value => `[id=${JSON.stringify(value)}]`;
const fileMenu = id("ui.menuBar.file");
const compactMenu = id("ui.menuBar.compact");
const artifactTab = "framework.panel.artifact";
const inspectorTab = "framework.panel.inspection";
const story = "layout-play-inspector.selected.story.story-1.content";
const storySelector = `textarea[id*=${JSON.stringify(story + ".span.0.")}]`;
const commandKey = "app.layout.s.layout.layout@1/*#editor.exportSvg";
const recordSelector = value => `[data-document-open=${JSON.stringify(value)}]`;
const panelSelector = tab => `[data-slot="panel"][data-panel-visible="true"][data-active-tab-id=${JSON.stringify(tab)}]:visible`;

/** 📐️ Reads physical A4 geometry and verifies that the page paints only its paper. */
export async function inspectBlankLayoutSvg(bytes, expectedTitle) {
  const { JSDOM } = await import("jsdom");
  const { window } = new JSDOM(bytes.toString("utf8"), { contentType: "image/svg+xml" });
  try {
    const root = window.document.documentElement;
    assert.equal(root.localName, "svg");
    assert.equal(root.namespaceURI, "http://www.w3.org/2000/svg");
    if (expectedTitle !== undefined) {
      assert.equal(root.firstElementChild?.localName, "title");
      assert.equal(root.firstElementChild?.textContent, expectedTitle);
    }
    const dimensions = ["width", "height"].map((axis, index) => {
      const dimension = root.getAttribute(axis);
      assert.match(dimension ?? "", /^\d+(?:\.\d+)?pt$/u);
      const points = Number(dimension.slice(0, -2));
      assert.ok(Math.abs(points * 25.4 / 72 - fixture.new.sizeMm[index]) < 0.0001, `SVG ${axis} is ISO A4`);
      return points;
    });
    const viewBox = root.getAttribute("viewBox")?.trim().split(/\s+/u).map(Number);
    assert.deepEqual(viewBox, [0, 0, ...dimensions]);
    const paint = [...root.children].filter(element => !["title", "desc", "metadata", "defs"].includes(element.localName));
    assert.deepEqual(paint.map(element => [element.localName, element.getAttribute("width"), element.getAttribute("height"), element.getAttribute("fill")]), [["rect", "100%", "100%", "white"]]);
    return dimensions;
  } finally { window.close(); }
}

if (import.meta.main) {
  const address = process.argv[2] ?? process.env.SEMIO_PROBE_URL;
  assert.ok(address, "Pass the live standalone Layout origin or set SEMIO_PROBE_URL");
  const url = new URL(address);
  url.searchParams.set("plugin", "layout");
  url.searchParams.set("example", "demo");
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const out = await mkdtemp(join(generated, "file-new-"));
  const report = { url: url.href, stage: "launch", errors: [] };
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  const browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(out, "downloads") });
  try {
    const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, locale: "en-US", acceptDownloads: true });
    const page = await context.newPage();
    page.setDefaultTimeout(45_000);
    page.on("pageerror", error => report.errors.push(error.message));
    page.on("console", message => { if (message.type() === "error") report.errors.push(message.text()); });
    const boot = async () => {
      await page.waitForFunction(() => {
        const root = document.documentElement;
        return root.dataset.semioOsReady === "layout" || root.hasAttribute("data-semio-os-error");
      }, null, { timeout: 180_000 });
      assert.equal(await page.locator("html").getAttribute("data-semio-os-error-detail"), null);
      await page.locator('[data-surface-window-kind-id="layout-blueprint"] canvas:not([aria-hidden="true"]):visible').first().waitFor();
    };
    const openPanel = async tab => {
      const panel = page.locator(panelSelector(tab));
      if (!await panel.count()) await page.locator(`[data-tab-id=${JSON.stringify(tab)}]:visible`).click();
      await panel.waitFor();
      return panel;
    };
    const artRow = value => id(`panel:${artifactTab}/${value}`);
    const openStory = async () => {
      const artifact = await openPanel(artifactTab);
      await artifact.locator(artRow("layout-document.page.page-1")).click();
      await artifact.locator(artRow("frame-text-1")).click();
      const inspector = await openPanel(inspectorTab);
      const input = inspector.locator(`${storySelector}:visible`);
      const disclosure = inspector.locator(`[id$=${JSON.stringify(story)}]:visible`);
      await input.or(disclosure).first().waitFor();
      if (!await input.count()) await disclosure.click();
      await input.waitFor();
      assert.equal(await input.count(), 1);
      return input;
    };
    const readDocument = async (windowKind, expected, excluded) => {
      const handle = await page.waitForFunction(({ windowKind, expected, excluded }) => {
        const selector = `[data-surface-window-kind-id=${JSON.stringify(windowKind)}][data-surface-document-id]`;
        const ids = [...new Set([...document.querySelectorAll(selector)].filter(node => node.getClientRects().length > 0).map(node => node.dataset.surfaceDocumentId))];
        const value = ids.length === 1 ? ids[0] : undefined;
        return value && (expected === undefined || value === expected) && value !== excluded ? value : undefined;
      }, { windowKind, expected, excluded }, { timeout: 90_000 });
      try { return await handle.jsonValue(); }
      finally { await handle.dispose(); }
    };
    const chooseFile = async name => {
      if (await page.locator(fileMenu).isVisible()) await page.locator(fileMenu).click();
      else {
        await page.locator(compactMenu).click();
        await page.getByRole("menuitem", { name: "File", exact: true }).click();
      }
      await page.getByRole("menuitem", { name, exact: true }).click();
    };
    const openRecent = async (ids, current) => {
      await chooseFile("Recent Documents…");
      const recent = page.locator('[role="dialog"][data-semio-documents]:visible');
      await recent.locator(`${recordSelector(current)}[aria-current="true"]`).waitFor();
      for (const value of ids) await recent.locator(recordSelector(value)).waitFor();
      assert.deepEqual((await recent.locator("[data-document-open]").evaluateAll(rows => rows.map(row => row.dataset.documentOpen))).sort(), [...ids].sort());
      return recent;
    };
    const assertBlank = async () => {
      const artifact = await openPanel(artifactTab);
      await artifact.locator(artRow("layout-document.page." + fixture.new.pageId)).waitFor();
      const count = prefix => artifact.locator(`[role="treeitem"][id^=${JSON.stringify(`panel:${artifactTab}/${prefix}`)}]`).count();
      assert.equal(await count("layout-document.page."), fixture.new.pageCount);
      assert.equal(await count("frame-"), fixture.new.frameCount);
    };
    const assertStoryMarker = async marker => {
      const input = await openStory();
      await page.waitForFunction(({ marker, selector }) => [...document.querySelectorAll(selector)].some(node => node.getClientRects().length > 0 && node.value === marker), { marker, selector: storySelector });
      assert.equal(await input.inputValue(), marker);
    };
    try {
      report.stage = "edit Demo";
      await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
      await boot();
      const input = await openStory();
      assert.equal(await input.inputValue(), fixture.reference.firstStory);
      const marker = "Layout saved marker " + randomUUID();
      const originalInput = await input.elementHandle();
      try {
        await input.fill(marker);
        await input.press("Tab");
        await page.waitForFunction(({ originalInput, marker, selector }) => !originalInput.isConnected && [...document.querySelectorAll(selector)].some(node => node.value === marker && node !== document.activeElement), { originalInput, marker, selector: storySelector }, { timeout: 90_000 });
      } finally { await originalInput.dispose(); }
      report.marker = marker;

      report.stage = "save Demo";
      await chooseFile("Save");
      await page.locator('[data-semio-browser-documents="saved"]:visible').waitFor({ timeout: 120_000 });
      const original = await readDocument("layout-blueprint");
      report.original = original;
      const originalRecent = await openRecent([original], original);
      await page.keyboard.press("Escape");
      await originalRecent.waitFor({ state: "hidden" });

      report.stage = "File New";
      await chooseFile("New");
      const blank = await readDocument("layout-blueprint", undefined, original);
      report.blank = blank;
      await readDocument("layout-preview", blank);
      await assertBlank();

      report.stage = "export blank A4";
      await page.locator(`[data-tab-id=${JSON.stringify(artifactTab)}]:visible`).click();
      const svg = await awaitLayoutDownload(page, "exportSvg", async () => {
        await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
        await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill("Export Svg");
        await page.locator(`[role="dialog"] [data-command-item-id=${JSON.stringify("command." + commandKey)}]:visible`).click();
        await page.locator(`${id("command-" + commandKey + "-execute")}:visible`).click();
      });
      assert.equal(await svg.failure(), null);
      assert.match(svg.suggestedFilename(), /\.svg$/u);
      const svgFile = join(out, "blank.svg");
      await svg.saveAs(svgFile);
      report.blankSizePt = await inspectBlankLayoutSvg(await readFile(svgFile));

      report.stage = "reopen edited Demo";
      let recent = await openRecent([original, blank], blank);
      await recent.locator(recordSelector(original)).click();
      await readDocument("layout-blueprint", original);
      await assertStoryMarker(marker);

      report.stage = "reopen blank";
      recent = await openRecent([original, blank], original);
      await recent.locator(recordSelector(blank)).click();
      await readDocument("layout-blueprint", blank);
      await assertBlank();

      report.stage = "recall after reload";
      url.searchParams.delete("example");
      await page.evaluate(href => history.replaceState(history.state, "", href), url.href);
      await page.reload({ waitUntil: "domcontentloaded", timeout: 90_000 });
      await boot();
      await readDocument("layout-blueprint", blank);
      recent = await openRecent([original, blank], blank);
      await recent.locator(recordSelector(original)).click();
      await readDocument("layout-blueprint", original);
      await assertStoryMarker(marker);
      assert.deepEqual(report.errors, []);
      report.stage = "complete";
      console.log(JSON.stringify(report));
    } catch (error) {
      report.failure = error.message;
      await page.screenshot({ path: join(out, "failure.png"), timeout: 5_000 }).catch(() => undefined);
      throw new Error(`File New journey failed at ${report.stage}`, { cause: error });
    }
  } finally {
    await browser.close();
    await writeFile(join(out, "report.json"), JSON.stringify(report, null, 2) + "\n");
  }
}

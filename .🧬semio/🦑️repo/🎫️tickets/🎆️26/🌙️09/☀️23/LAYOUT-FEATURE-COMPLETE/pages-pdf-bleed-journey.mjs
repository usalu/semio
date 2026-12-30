/** 🖨️ Authors an overhanging rectangle and downloads bleed and trim PDFs through the standalone Pages palette. */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { planBrowserOutputPaths } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-output-paths.mjs";
import { awaitLayoutDownload } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/layout-download-wait.mjs";
import fixture from "./pages-pdf-bleed.json" with { type: "json" };

const ticket = dirname(fileURLToPath(import.meta.url));
const id = value => `[id=${JSON.stringify(value)}]`;
const commandKey = action => `app.layout.s.layout.layout@1/*#editor.${action}`;
const field = (page, action, name) => page.locator(`${id(`command.${commandKey(action)}.arg.${name}`)}:visible`);
const exportName = (locale, choice) => `${choice.id}-${locale.id}.pdf`;
const pressPalette = process.platform === "darwin" ? "Meta+p" : "Control+p";

async function openCommand(page, action, label) {
  const search = page.locator('[role="dialog"] [data-slot="command-input"]:visible');
  if (!await search.isVisible()) await page.keyboard.press(pressPalette);
  await search.fill(label);
  const item = page.locator(`[role="dialog"] [data-command-item-id=${JSON.stringify(`command.${commandKey(action)}`)}]:visible`);
  await item.click();
  const execute = page.locator(`${id(`command-${commandKey(action)}-execute`)}:visible`);
  await execute.waitFor();
  return execute;
}

async function setNumber(container, value) {
  const input = container.locator('input:not([type="hidden"]):visible');
  await input.fill(String(value));
  await input.press("Tab");
}

async function runLocale(browser, url, locale, outDir, report) {
  const context = await browser.newContext({ viewport: fixture.viewport, locale: locale.browser, acceptDownloads: true });
  const page = await context.newPage();
  page.setDefaultTimeout(30_000);
  const state = { locale: locale.id, stage: "boot", downloads: [], errors: [] };
  report.locales.push(state);
  page.on("pageerror", error => state.errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") state.errors.push(message.text()); });
  try {
    await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 90_000 });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "layout", null, { timeout: 180_000 });
    await page.locator('[data-surface-id="window:layout-blueprint"] canvas:not([aria-hidden="true"]):visible').waitFor();
    state.stage = "add an overhanging rectangle";
    const artifactTab = page.locator('[data-tab-id="framework.panel.artifact"]:visible');
    const artifact = page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
    const frames = artifact.locator('[role="treeitem"][id^="panel:framework.panel.artifact/frame-"]:visible');
    if (!await artifact.isVisible()) await artifactTab.click();
    await artifact.locator(id("panel:framework.panel.artifact/layout-document.page.page-1")).waitFor();
    assert.equal(await frames.count(), 0, "Blank starts without an authored frame");
    await artifactTab.click();
    await artifact.waitFor({ state: "hidden" });
    const add = await openCommand(page, "addFrame", locale.addFrame);
    const kind = field(page, "addFrame", "kind").getByRole("combobox");
    await kind.click();
    const controls = await kind.getAttribute("aria-controls");
    assert.ok(controls, "The frame-kind selector identifies its option list");
    await page.locator(`${id(controls)} [role="option"][data-value="rect"]:visible`).click();
    await setNumber(field(page, "addFrame", "x"), fixture.rectangle.position[0]);
    await setNumber(field(page, "addFrame", "y"), fixture.rectangle.position[1]);
    await add.click();
    if (!await artifact.isVisible()) await artifactTab.click();
    await frames.waitFor();
    assert.equal(await frames.count(), 1, "The artifact tree shows the authored rectangle");
    state.frame = await frames.getAttribute("id");
    await artifactTab.click();
    await artifact.waitFor({ state: "hidden" });

    for (const choice of fixture.choices) {
      state.stage = `download ${choice.id}`;
      const download = await awaitLayoutDownload(page, "exportPdf", async () => {
        const execute = await openCommand(page, "exportPdf", locale.exportPdf);
        const bleed = field(page, "exportPdf", "bleedPoints");
        await bleed.getByText(locale.bleedLabel, { exact: true }).waitFor();
        await setNumber(bleed, choice.points);
        await execute.click();
      });
      assert.equal(await download.failure(), null);
      assert.match(download.suggestedFilename(), /\.pdf$/iu);
      const filename = exportName(locale, choice);
      await download.saveAs(join(outDir, filename));
      state.downloads.push({ file: filename, points: choice.points, suggestedFilename: download.suggestedFilename() });
    }
    const faults = state.errors.filter(error => /(?:layout[.-]export[.-]|trapped|panicked|shell fault|unreachable)/iu.test(error));
    assert.deepEqual(faults, []);
    state.stage = "complete";
  } catch (error) {
    await page.screenshot({ path: join(outDir, `failure-${locale.id}.png`) }).catch(() => {});
    throw error;
  } finally {
    await context.close();
  }
}

if (import.meta.main) {
  const [mode, input, tag = "pdf-bleed"] = process.argv.slice(2);
  assert.ok(input && ["--candidate", "--url"].includes(mode), "Pass --candidate <Pages directory> or --url <standalone origin>");
  const children = ["report.json", "downloads", join("downloads", "a".repeat(36)),
    ...fixture.locales.flatMap(locale => [`failure-${locale.id}.png`, ...fixture.choices.map(choice => exportName(locale, choice))])];
  const { outDir } = planBrowserOutputPaths(ticket, tag, children);
  await mkdir(dirname(outDir), { recursive: true });
  await mkdir(outDir);
  const report = { complete: false, locales: [] };
  let host, browser;
  try {
    if (mode === "--candidate") host = await serveStaticSite(resolve(input));
    const url = new URL(host?.origin ?? input);
    url.searchParams.set("plugin", "layout");
    url.searchParams.set("example", fixture.example);
    report.url = url.href;
    process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
    const { chromium } = await import("playwright");
    browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
    for (const locale of fixture.locales) await runLocale(browser, url, locale, outDir, report);
    report.complete = true;
    console.log(`Saved the two localized bleed/trim pairs in ${outDir}`);
  } catch (error) {
    report.failure = error.message;
    throw error;
  } finally {
    await browser?.close();
    if (host) {
      host.server.closeAllConnections();
      await new Promise(finish => host.server.close(finish));
    }
    await writeFile(join(outDir, "report.json"), JSON.stringify(report, null, 2));
  }
}

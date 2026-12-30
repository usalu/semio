/** 📄️ Exercises identical page names and live status in both mounted Layout windows. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { planBrowserOutputPaths } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-output-paths.mjs";
import { awaitLayoutDownload } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/layout-download-wait.mjs";

const [candidate, language = "en", tag = "page-labels", ...extra] = process.argv.slice(2);
assert.ok(candidate && ["en", "de"].includes(language) && !extra.length,
  "Pass a fresh Layout Pages package, a locale (en or de), and optionally a proof tag, or --check");
const fixtureFile = "../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/page-picker-duplicate-labels.json";
const law = JSON.parse(await readFile(new URL(fixtureFile, import.meta.url), "utf8"));
const scenario = law.cases.find(row => row.titles[0] !== "" && row.titles[0] === row.titles[1]);
assert.ok(scenario, "The fixture contains two exactly equal authored names");
const labels = {
  en: { locale: "en-US", addPage: "Add Page", exportJson: "Export JSON" },
  de: { locale: "de-CH", addPage: "Seite hinzufügen", exportJson: "JSON exportieren" },
}[language];
const expected = scenario.expected[language];
assert.equal(expected.length, scenario.titles.length);
assert.equal(new Set(expected).size, expected.length);

async function run() {
  const ticket = dirname(fileURLToPath(import.meta.url));
  const names = ["report.json", "failure.png", "downloads", join("downloads", "a".repeat(36))];
  const { outDir } = planBrowserOutputPaths(ticket, tag, names);
  await mkdir(outDir, { recursive: true });
  const host = await serveStaticSite(resolve(candidate));
  const url = new URL("/?plugin=layout&example=blank", host.origin).href;
  const report = { url, language, stage: "boot", steps: [], errors: [], complete: false };
  const id = value => "[id=" + JSON.stringify(value) + "]";
  const artifact = "framework.panel.artifact";
  const inspector = "framework.panel.inspection";
  const modifier = process.platform === "darwin" ? "Meta" : "Control";
  const panel = key => '[data-slot="panel"][data-panel-visible="true"][data-active-tab-id=' + JSON.stringify(key) + "]:visible";
  const command = action => "app.layout.s.layout.layout@1/*#editor." + action;
  const blueprint = { id: "layout-blueprint", segment: "layoutBlueprint" };
  const preview = { id: "layout-preview", segment: "layoutPreview" };
  let browser, page;
  const stop = () => { void browser?.close().catch(() => {}); };
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  const deadline = setTimeout(stop, 600_000);
  try {
    process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
    const { chromium } = await import("playwright");
    browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
    page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, locale: labels.locale, acceptDownloads: true });
    page.setDefaultTimeout(45_000);
    page.on("pageerror", error => report.errors.push(String(error)));
    await page.goto(url, { waitUntil: "domcontentloaded", timeout: 90_000 });
    await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-error") ||
      document.documentElement.dataset.semioOsReady === "layout", null, { timeout: 180_000 });
    assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
    assert.equal(await page.locator("html").getAttribute("lang"), language);

    const tabs = window => page.locator('[data-slot="mode-dock-tab"][data-window-id=' + JSON.stringify(window.id) + "]:visible");
    const focusWindow = async window => {
      const row = tabs(window);
      const tab = row.getByRole("tab");
      if (await row.getAttribute("data-active") !== "true") await tab.click();
      await row.and(page.locator('[data-active="true"]')).waitFor();
      await tab.focus();
      await page.locator('[data-surface-id=' + JSON.stringify("window:" + window.id) + '] canvas:not([aria-hidden=true]):visible').waitFor();
    };
    const openPanel = async key => {
      const body = page.locator(panel(key));
      if (!await body.count()) await page.locator('[data-tab-id=' + JSON.stringify(key) + ']:visible').click();
      await body.waitFor();
      return body;
    };
    const pageRow = pageId => id("panel:" + artifact + "/layout-document.page." + pageId);
    const listPages = async () => {
      const body = await openPanel(artifact);
      const prefix = "panel:" + artifact + "/layout-document.page.";
      return body.locator('[role="treeitem"][id^=' + JSON.stringify(prefix) + "]:visible")
        .evaluateAll((rows, start) => rows.map(row => row.id.slice(start.length)), prefix);
    };
    const invoke = async action => {
      await page.keyboard.press(modifier + "+p");
      await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill(labels[action]);
      await page.locator('[role="dialog"] [data-command-item-id=' + JSON.stringify("command." + command(action)) + "]:visible").click();
    };
    const addPageAfter = async pageId => {
      await invoke("addPage");
      const field = page.locator(id("command." + command("addPage") + ".arg.afterPageId") + ' input:not([type="hidden"]):visible');
      await field.fill(pageId);
      await field.press("Tab");
      await page.locator(id("command-" + command("addPage") + "-execute") + ":visible").press("Enter");
    };
    const waitPageCount = async size => {
      await openPanel(artifact);
      const start = "panel:" + artifact + "/layout-document.page.";
      await page.waitForFunction(({ panelSelector, start, size }) => {
        const panel = document.querySelector(panelSelector.replace(":visible", ""));
        return [...(panel?.querySelectorAll('[role="treeitem"][id]') ?? [])]
          .filter(row => row.id.startsWith(start) && row.getClientRects().length > 0).length === size;
      }, { panelSelector: panel(artifact), start, size });
      return listPages();
    };

    report.stage = "Create four pages in Blueprint";
    await focusWindow(blueprint);
    let pages = await waitPageCount(1);
    while (pages.length < expected.length) {
      const prior = pages;
      await focusWindow(blueprint);
      await addPageAfter(prior.at(-1));
      pages = await waitPageCount(prior.length + 1);
      assert.deepEqual(pages.slice(0, -1), prior);
      assert.ok(!prior.includes(pages.at(-1)));
    }
    const showPicker = async window => {
      const trigger = page.locator(id(window.id + "/page") + '[role="combobox"]:visible');
      if (!await trigger.isVisible()) await page.locator(id("framework.window." + window.segment + ".measures.unfold") + ":visible").click();
      await trigger.waitFor();
      await trigger.and(page.getByRole("combobox", { name: law.locales[language], exact: true })).waitFor();
      return trigger;
    };
    const waitPage = async (window, pageId) => {
      const trigger = await showPicker(window);
      await trigger.and(page.locator("[data-published-value=" + JSON.stringify(pageId) + "]")).waitFor();
      return trigger;
    };

    report.stage = "Commit each authored page name through Inspector";
    for (const [index, title] of scenario.titles.entries()) {
      const tree = await openPanel(artifact);
      const row = tree.locator(pageRow(pages[index]) + ":visible");
      await row.click();
      await waitPage(blueprint, pages[index]);
      const fields = await openPanel(inspector);
      const input = fields.locator('input[id$="/layout-play-inspector.patchPage.name.input"]:visible');
      await input.fill(title);
      await input.press("Tab");
      const publishedName = title.trim() ? title : law.locales[language] + " " + (index + 1);
      const saved = (await openPanel(artifact)).locator(pageRow(pages[index]) + ":visible");
      const addressedName = title.trim() ? law.locales[language] + " " + (index + 1) + " · " + title.trim() : publishedName;
      const named = saved.getByText(publishedName, { exact: true });
      await (addressedName === publishedName ? named : named.or(saved.getByText(addressedName, { exact: true }))).waitFor();
    }
    const namedPages = await openPanel(artifact);
    for (const [index, pageId] of pages.entries()) {
      await namedPages.locator(pageRow(pageId) + ":visible").getByText(expected[index], { exact: true }).waitFor();
    }
    for (const key of [artifact, inspector]) {
      if (await page.locator(panel(key)).count()) await page.locator('[data-tab-id=' + JSON.stringify(key) + ']:visible').click();
    }
    const download = await awaitLayoutDownload(page, "exportJson", () => invoke("exportJson"));
    assert.equal(await download.failure(), null);
    const document = JSON.parse(await readFile(await download.path(), "utf8"));
    assert.deepEqual(document.pages.map(row => [row.id, row.name]), pages.map((pageId, i) => [pageId, scenario.titles[i]]));
    report.steps.push({ created: pages, authoredTitles: scenario.titles });

    const selectByKeyboard = async (window, target) => {
      await focusWindow(window);
      const trigger = await showPicker(window);
      await trigger.press("Enter");
      const controls = await trigger.getAttribute("aria-controls");
      assert.ok(controls, "The combobox has an addressed listbox");
      const options = page.locator(id(controls) + '[role="listbox"]:visible');
      await options.waitFor();
      assert.equal(await options.getByRole("option").count(), pages.length);
      for (const [i, name] of expected.entries()) {
        const option = options.getByRole("option", { name, exact: true });
        await option.waitFor();
        assert.equal(await option.getAttribute("data-value"), pages[i]);
      }
      await options.press("Home");
      for (let i = 0; i < target; i++) await options.press("ArrowDown");
      const addressed = options.getByRole("option", { name: expected[target], exact: true });
      const activeId = await addressed.getAttribute("id");
      assert.ok(activeId);
      await options.and(page.locator("[aria-activedescendant=" + JSON.stringify(activeId) + "]")).waitFor();
      await options.press("Enter");
      await options.waitFor({ state: "hidden" });
      await waitPage(window, pages[target]);
      report.steps.push({ picker: window.id, listbox: controls, labels: expected, selected: pages[target] });
    };
    const status = window => page.locator(id("framework.window." + window.segment + ".engagement") +
      ' [data-slot="engagement-status"][role="status"][aria-live="polite"][aria-atomic="true"]:visible');
    const expectStatus = async (window, index) => {
      await status(window).locator('[data-slot="engagement-status-item"]').getByText(expected[index], { exact: true }).waitFor();
    };
    const openStatus = async window => {
      if (!await status(window).isVisible()) {
        await page.locator(id("framework.window." + window.segment + ".engagement.toggle") + ":visible").click();
      }
      await status(window).waitFor();
    };
    const relative = async (window, index, direction) => {
      await tabs(window).getByRole("tab").focus();
      await page.keyboard.press(modifier + "+Shift+" + direction);
      await expectStatus(window, index);
      await waitPage(window, pages[index]);
      report.steps.push({ shortcut: direction, window: window.id, selected: pages[index], status: expected[index] });
    };

    report.stage = "Choose both first pages with keyboard";
    await selectByKeyboard(blueprint, 0);
    await selectByKeyboard(preview, 0);
    report.stage = "Blueprint status changes while Preview stays on its page";
    await focusWindow(blueprint);
    await openStatus(blueprint);
    await expectStatus(blueprint, 0);
    await relative(blueprint, 1, "ArrowDown");
    report.stage = "Preview status changes independently and returns to first page";
    await focusWindow(preview);
    await waitPage(preview, pages[0]);
    await openStatus(preview);
    await expectStatus(preview, 0);
    await relative(preview, 1, "ArrowDown");
    await openStatus(preview);
    await expectStatus(preview, 1);
    await relative(preview, 0, "ArrowUp");
    await focusWindow(blueprint);
    await waitPage(blueprint, pages[1]);
    assert.deepEqual(report.errors, []);
    report.complete = true;
  } catch (error) {
    report.failure = String(error?.stack ?? error);
    await page?.screenshot({ path: join(outDir, "failure.png") }).catch(() => {});
    throw error;
  } finally {
    clearTimeout(deadline);
    process.removeListener("SIGINT", stop);
    process.removeListener("SIGTERM", stop);
    await browser?.close().catch(() => {});
    host.server.closeAllConnections();
    await new Promise(done => host.server.close(done));
    await writeFile(join(outDir, "report.json"), JSON.stringify(report, null, 2));
  }
}

if (candidate === "--check") {
  for (const [locale, names] of Object.entries(scenario.expected)) {
    assert.equal(new Set(names).size, names.length);
    assert.ok(names[0].includes(law.locales[locale]) && names[1].includes(law.locales[locale]));
  }
  console.log("Mounted page journey imports resolve and the bilingual fixture has distinct page labels.");
} else {
  await run();
}

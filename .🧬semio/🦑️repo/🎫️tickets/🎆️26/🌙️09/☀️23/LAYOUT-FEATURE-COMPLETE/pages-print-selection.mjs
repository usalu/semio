/** 🖨️ Proves public page-range controls, ZIP names, PDF navigation, and physical print geometry. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { unzipSync, zipSync } from "fflate";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import sharp from "sharp";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { planBrowserOutputPaths } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-output-paths.mjs";
import { awaitLayoutDownload } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/layout-download-wait.mjs";
import { inspectBlankLayoutSvg } from "./pages-file-new-journey.mjs";
import fixture from "./pages-print-selection.json" with { type: "json" };

const ticket = dirname(fileURLToPath(import.meta.url));
const id = value => `[id=${JSON.stringify(value)}]`;
const commandId = action => `app.layout.s.layout.layout@1/*#editor.${action}`;
const panel = key => `[data-slot=panel][data-panel-visible=true][data-active-tab-id=${JSON.stringify(key)}]:visible`;
const suffixName = (page, extension) => `${fixture.stem}-page-${String(page).padStart(2, "0")}.${extension}`;

async function inspectPdf(bytes, selectedPages, title) {
  const document = await getDocument({ data: new Uint8Array(bytes) }).promise;
  try {
    assert.equal(document.numPages, selectedPages.length);
    assert.deepEqual(await document.getPageLabels(), selectedPages.map(({ label }) => label));
    assert.equal((await document.getMetadata()).info.Title, title);
    for (const [ordinal, { size }] of selectedPages.entries()) {
      const { view } = await document.getPage(ordinal + 1);
      assert.deepEqual(view.slice(0, 2), [0, 0]);
      assert.ok(size.every((points, axis) => Math.abs(points - view[axis + 2]) < 0.0001));
    }
  } finally { await document.destroy(); }
}

async function inspectPng(bytes, dpi) {
  const { width, height, density } = await sharp(bytes).metadata();
  const expected = fixture.png[String(dpi)];
  assert.deepEqual([width, height, density], [...expected.pixels, dpi]);
  assert.equal(bytes.readUInt32BE(8), 13);
  assert.equal(bytes.toString("ascii", 12, 16), "IHDR");
  let at = 8;
  while (at + 12 <= bytes.length) {
    const length = bytes.readUInt32BE(at);
    const chunk = bytes.toString("ascii", at + 4, at + 8);
    assert.ok(at + 12 + length <= bytes.length, "PNG chunk stays in its downloaded extent");
    if (chunk === "pHYs") {
      assert.equal(length, 9);
      assert.deepEqual([bytes.readUInt32BE(at + 8), bytes.readUInt32BE(at + 12), bytes[at + 16]],
        [expected.metre, expected.metre, 1]);
      return;
    }
    assert.notEqual(chunk, "IDAT", "Physical density appears before image data");
    at += 12 + length;
  }
  assert.fail("PNG has no physical density");
}

function requireUtf8Zip(bytes, names) {
  const end = bytes.length - 22;
  assert.equal(bytes.readUInt32LE(end), 0x06054b50);
  assert.equal(bytes.readUInt16LE(end + 10), names.length);
  assert.equal(bytes.readUInt16LE(end + 20), 0);
  let at = bytes.readUInt32LE(end + 16);
  for (const expected of names) {
    assert.equal(bytes.readUInt32LE(at), 0x02014b50);
    assert.ok(bytes.readUInt16LE(at + 8) & 0x800);
    const size = bytes.readUInt16LE(at + 28);
    assert.equal(bytes.toString("utf8", at + 46, at + 46 + size), expected);
    const local = bytes.readUInt32LE(at + 42);
    assert.equal(bytes.readUInt32LE(local), 0x04034b50);
    assert.ok(bytes.readUInt16LE(local + 6) & 0x800);
    assert.equal(bytes.readUInt16LE(local + 26), size);
    assert.equal(bytes.toString("utf8", local + 30, local + 30 + size), expected);
    at += 46 + size + bytes.readUInt16LE(at + 30) + bytes.readUInt16LE(at + 32);
  }
  assert.equal(at, end);
}

async function inspectArchive(bytes, extension, titles) {
  const names = fixture.selected.map(page => suffixName(page, extension));
  requireUtf8Zip(bytes, names);
  const files = unzipSync(bytes);
  assert.deepEqual(Object.keys(files), names);
  for (const [index, name] of names.entries()) {
    const payload = Buffer.from(files[name]);
    if (extension === "svg") await inspectBlankLayoutSvg(payload, titles?.[index]);
    else await inspectPng(payload, 300);
  }
}

async function reference() {
  const svg = Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="595.275590551pt" height="841.88976378pt" viewBox="0 0 595.275590551 841.88976378"><title>Blatt &amp; 東京</title><rect width="100%" height="100%" fill="white"/></svg>');
  const makePng = dpi => {
    const [width, height] = fixture.png[String(dpi)].pixels;
    return sharp({ create: { width, height, channels: 3, background: "white" } }).withMetadata({ density: dpi }).png().toBuffer();
  };
  const png = await makePng(300);
  for (const [extension, data] of Object.entries({ svg, png })) {
    const files = Object.fromEntries(fixture.selected.map(page => [suffixName(page, extension), data]));
    await inspectArchive(Buffer.from(zipSync(files)), extension, fixture.selected.map(() => "Blatt & 東京"));
  }
  await inspectPng(await makePng(600), 600);
  await assert.rejects(() => inspectPng(png, 600));
  await assert.rejects(() => inspectArchive(Buffer.from(zipSync({ "misnamed.svg": svg })), "svg"));
  await assert.rejects(() => inspectBlankLayoutSvg(svg, "Wrong title"));
  console.log("Independent ZIP, SVG, 300 dpi and 600 dpi references and negative controls verified");
}

async function run(candidate, language, tag) {
  const locale = fixture.locales[language];
  assert.ok(locale, "A configured locale is required");
  const children = ["run.json", "failure.png", "p300.zip", "p600.png", "pages-svg.zip", "pages.pdf", "downloads", join("downloads", "a".repeat(36))];
  const { outDir } = planBrowserOutputPaths(ticket, tag, children);
  await mkdir(dirname(outDir), { recursive: true });
  await mkdir(outDir);
  const host = await serveStaticSite(resolve(candidate));
  const report = { stage: "launch", language, errors: [] };
  let browser, page;
  try {
    process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
    const { chromium } = await import("playwright");
    browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
    page = await browser.newPage({ viewport: fixture.viewport, locale: locale.browser, acceptDownloads: true });
    page.setDefaultTimeout(45_000);
    page.on("pageerror", error => report.errors.push(error.message));
    const search = page.locator('[role="dialog"] [data-slot="command-input"]:visible');
    const invoke = async action => {
      if (!await search.isVisible()) await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
      await search.fill(locale[action]);
      await page.locator(`[role=dialog] [data-command-item-id=${JSON.stringify("command." + commandId(action))}]:visible`).click();
    };
    const execute = action => page.locator(`${id("command-" + commandId(action) + "-execute")}:visible`);
    const field = (action, name) => page.locator(`${id("command." + commandId(action) + ".arg." + name)}:visible`);
    const selectPanel = async key => {
      const current = page.locator(panel(key));
      if (!await current.isVisible()) await page.locator(`[data-tab-id=${JSON.stringify(key)}]:visible`).click();
      await current.waitFor();
      return current;
    };
    const snapshot = async () => {
      const download = await awaitLayoutDownload(page, "exportJson", () => invoke("exportJson"));
      assert.equal(await download.failure(), null);
      return JSON.parse(await readFile(await download.path(), "utf8"));
    };

    await page.goto(new URL("/?plugin=layout&example=blank", host.origin).href, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "layout" ||
      document.documentElement.hasAttribute("data-semio-os-error"), null, { timeout: 180_000 });
    assert.equal(await page.locator("html").getAttribute("data-semio-os-error-detail"), null);
    assert.equal(await page.locator("html").getAttribute("lang"), language);
    await page.locator('[data-surface-window-kind-id="layout-blueprint"] canvas:not([aria-hidden=true]):visible').first().waitFor();

    report.stage = "Set the document name";
    const inspector = await selectPanel("framework.panel.inspection");
    const name = inspector.locator('input[id$="/layout-play-inspector.patchDocument.name.input"]:visible');
    await name.fill(fixture.document);
    await name.press("Tab");
    assert.equal((await snapshot()).name, fixture.document);

    report.stage = "Add two ISO A4 sheets";
    const artifact = await selectPanel("framework.panel.artifact");
    const rows = artifact.locator('[role=treeitem][id^="panel:framework.panel.artifact/layout-document.page."]:visible');
    for (let count = 2; count <= fixture.pageCount; count++) {
      await invoke("addPage");
      await execute("addPage").click();
      await rows.nth(count - 1).waitFor();
    }
    const document = await snapshot();
    assert.equal(document.pages.length, fixture.pageCount);
    assert.ok(document.pages.every(page => page.frames.length === 0 &&
      Math.abs(page.width * 25.4 / 72 - fixture.sizeMm[0]) < 0.0001 &&
      Math.abs(page.height * 25.4 / 72 - fixture.sizeMm[1]) < 0.0001));

    async function download(action, pages, file, dpi) {
      report.stage = `Download ${file}`;
      const transfer = await awaitLayoutDownload(page, action, async () => {
        await invoke(action);
        const range = field(action, "range").locator('input:not([type="hidden"]):visible');
        await range.fill(pages);
        await range.press("Tab");
        if (dpi !== undefined) {
          const choice = field(action, "dpi").getByRole("combobox");
          await choice.click();
          const controls = await choice.getAttribute("aria-controls");
          assert.ok(controls, "The resolution selector owns its option list");
          await page.locator(`${id(controls)} [role=option][data-value=${JSON.stringify(String(dpi))}]:visible`).click();
        }
        await execute(action).click();
      });
      assert.equal(await transfer.failure(), null);
      assert.ok(transfer.suggestedFilename().endsWith(file.slice(file.lastIndexOf("."))));
      const path = join(outDir, file);
      await transfer.saveAs(path);
      return readFile(path);
    }

    const choice = fixture.selected.join(", ");
    const pdfPages = fixture.selected.map(number => {
      const { name, width, height } = document.pages[number - 1];
      return { label: name || String(number), size: [width, height] };
    });
    await inspectPdf(await download("exportPdf", choice, "pages.pdf"), pdfPages, document.name);
    await inspectArchive(await download("exportSvg", choice, "pages-svg.zip"), "svg",
      fixture.selected.map(number => document.pages[number - 1].name || document.name));
    await inspectArchive(await download("exportPng", choice, "p300.zip", 300), "png");
    await inspectPng(await download("exportPng", String(fixture.selected[0]), "p600.png", 600), 600);
    assert.deepEqual(report.errors, []);
    report.stage = "complete";
    console.log(JSON.stringify({ complete: true, language, outDir, pages: fixture.selected, px: fixture.png }));
  } catch (error) {
    report.failure = error.message;
    await page?.screenshot({ path: join(outDir, "failure.png") }).catch(() => undefined);
    throw error;
  } finally {
    await browser?.close();
    host.server.closeAllConnections();
    await new Promise(finish => host.server.close(finish));
    await writeFile(join(outDir, "run.json"), JSON.stringify(report, null, 2));
  }
}

const [candidate, language, tag = "print-sel", ...extra] = process.argv.slice(2);
if (candidate === "--reference" && !language) await reference();
else {
  assert.ok(candidate && language && !extra.length, "Pass <Pages build> <en|de> [short output tag] or --reference");
  await run(candidate, language, tag);
}

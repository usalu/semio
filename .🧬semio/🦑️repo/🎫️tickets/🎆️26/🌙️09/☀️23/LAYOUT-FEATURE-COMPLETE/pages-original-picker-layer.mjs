/** 🖼️ Verifies the destination captured by Place Image through the real Layout file chooser. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { awaitLayoutDownload } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/layout-download-wait.mjs";

const [candidate, language, ...rest] = process.argv.slice(2);
const rotated = rest[0] === "--rotated-jpeg";
assert.ok(candidate && ["en", "de"].includes(language) && (rest.length === 0 || (rest.length === 1 && rotated)),
  "Pass a Pages build, en or de, and optionally --rotated-jpeg");
const labels = {
  en: { locale: "en-US", chooser: "Frame Placement Layer", pickImage: "Place Image", exportJson: "Export JSON" },
  de: { locale: "de-CH", chooser: "Ebene zum Platzieren von Rahmen", pickImage: "Bild platzieren", exportJson: "JSON exportieren" },
}[language];
const fixture = { width: 160, height: 100, channels: 4, background: "#286a9c" };
const blue = [40, 106, 156];
const green = [37, 138, 67];
const raw = Buffer.alloc(fixture.width * fixture.height * 3);
for (let offset = 0; offset < raw.length; offset += 3) {
  raw.set(offset < raw.length / 2 ? blue : green, offset);
}
const image = rotated
  ? await sharp(raw, { raw: { width: fixture.width, height: fixture.height, channels: 3 } }).withMetadata({ orientation: 6 }).jpeg().toBuffer()
  : await sharp({ create: fixture }).png().toBuffer();
const extent = rotated ? [fixture.height, fixture.width] : [fixture.width, fixture.height];
const imageName = rotated ? "portrait-source.jpg" : "placed-source.png";
const mimeType = rotated ? "image/jpeg" : "image/png";
const hash = "blake3:" + Buffer.from(blake3(image)).toString("hex");
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const out = await mkdtemp(join(generated, "layer-picker-"));
const host = await serveStaticSite(resolve(candidate));
const id = value => "[id=" + JSON.stringify(value) + "]";
const tab = value => "[data-tab-id=" + JSON.stringify(value) + "]:visible";
const panel = value => "[data-slot=panel][data-panel-visible=true][data-active-tab-id=" + JSON.stringify(value) + "]:visible";
const segment = raw => raw.split(/[-_ .]+/u).filter(Boolean).map((part, index) => index ? part[0].toUpperCase() + part.slice(1) : part[0].toLowerCase() + part.slice(1)).join("");
const artifact = "framework.panel.artifact";
const inspector = "framework.panel.inspection";
const shortcut = process.platform === "darwin" ? "Meta+p" : "Control+p";
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
let browser, page;
try {
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: out });
  page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, locale: labels.locale, acceptDownloads: true });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.setDefaultTimeout(45_000);
  await page.goto(new URL("/?plugin=layout&example=blank", host.origin).href, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-error") ||
    document.documentElement.dataset.semioOsReady === "layout", null, { timeout: 180_000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error-detail"), null);
  assert.equal(await page.locator("html").getAttribute("lang"), language);
  const surface = page.locator('[data-surface-window-kind-id="layout-blueprint"]:visible').filter({ has: page.locator("canvas:not([aria-hidden=true]):visible") }).first();
  await surface.waitFor();
  const openPanel = async name => {
    const target = page.locator(panel(name));
    if (!await target.count()) await page.locator(tab(name)).click();
    await target.waitFor();
    return target;
  };
  const invoke = async action => {
    await page.keyboard.press(shortcut);
    await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill(labels[action]);
    await page.locator('[role="dialog"] [data-command-item-id=' +
      JSON.stringify("command.app.layout.s.layout.layout@1/*#editor." + action) + ']:visible').click();
  };
  const readSnapshot = async () => {
    const result = await awaitLayoutDownload(page, "exportJson", () => invoke("exportJson"));
    assert.equal(await result.failure(), null);
    assert.ok(result.suggestedFilename().endsWith(".json"));
    return JSON.parse(await readFile(await result.path(), "utf8"));
  };
  const before = await readSnapshot();
  assert.equal(before.pages.length, 1);
  assert.deepEqual(before.pages[0].frames, []);
  assert.equal(before.pages[0].layers.length, 1);
  const originalLayer = before.pages[0].layers[0].id;
  const pageRow = id("panel:" + artifact + "/layout-document.page." + before.pages[0].id);
  await (await openPanel(artifact)).locator(pageRow).click();
  await (await openPanel(inspector)).locator('button[id$="/layout-play-inspector.patchPage.addLayer.input"]:visible').click();

  const windowId = await surface.getAttribute("data-surface-window-id");
  assert.ok(windowId);
  const chooser = page.locator(id(windowId + "/layout-authoring-layer") + '[role="combobox"]:visible');
  if (!await chooser.count()) {
    await page.locator(id("framework.window." + segment(windowId) + ".measures.unfold") + ":visible").click();
  }
  await chooser.waitFor();
  await chooser.and(page.getByRole("combobox", { name: labels.chooser, exact: true })).waitFor();
  const select = async (value, opened = false) => {
    if (!opened) await chooser.click();
    const controls = await chooser.getAttribute("aria-controls");
    assert.ok(controls, "The chooser owns its listbox");
    const list = page.locator(id(controls));
    await list.locator('[role="option"][data-value=' + JSON.stringify(value) + ']:visible').click();
    await chooser.and(page.locator("[data-published-value=" + JSON.stringify(value) + "]")).waitFor();
  };
  await chooser.press("Enter");
  const controls = await chooser.getAttribute("aria-controls");
  assert.ok(controls);
  const addedChoice = page.locator(id(controls) + ' [role="option"][data-value^="layer:"]:not([data-value=' + JSON.stringify("layer:" + originalLayer) + "]):visible");
  const chosen = await addedChoice.getAttribute("data-value");
  assert.match(chosen ?? "", /^layer:.+/u);
  const targetLayer = chosen.slice("layer:".length);
  await select(chosen, true);

  const pending = page.waitForEvent("filechooser");
  const [picked] = await Promise.all([pending, invoke("pickImage")]);
  assert.equal(picked.isMultiple(), false);
  await select("automatic");
  await picked.setFiles({ name: imageName, mimeType, buffer: image });
  const frameRow = (await openPanel(artifact)).locator('[role=treeitem][id^="panel:framework.panel.artifact/frame-"]:visible');
  await frameRow.waitFor({ timeout: 90_000 });
  const after = await readSnapshot();
  const [sheet] = after.pages;
  assert.equal(sheet.id, before.pages[0].id);
  assert.equal(sheet.frames.length, 1);
  const [frame] = sheet.frames;
  assert.deepEqual([frame.kind, frame.cardKind], ["card", "image"]);
  assert.equal(frame.layerId, targetLayer);
  assert.deepEqual(sheet.layers.find(layer => layer.id === targetLayer)?.objectIds, [frame.id]);
  assert.deepEqual(sheet.layers.find(layer => layer.id === originalLayer)?.objectIds, []);
  const link = after.links.find(link => link.id === frame.linkId);
  assert.deepEqual([link?.state, link?.hash, link?.width, link?.height], ["ready", hash, ...extent]);
  const canvas = surface.locator("canvas:not([aria-hidden=true]):visible").first();
  const paintDeadline = Date.now() + 30_000;
  let bluePaint = { count: 0, x: 0 };
  let greenPaint = { count: 0, x: 0 };
  const matches = (rgb, offset, expected) => expected.every((value, channel) => Math.abs(rgb[offset + channel] - value) <= 5);
  const painted = () => bluePaint.count >= 20 && (!rotated || greenPaint.count >= 20);
  do {
    const capture = await canvas.screenshot({ timeout: 5000 });
    const { data: rgb, info } = await sharp(capture).removeAlpha().raw().toBuffer({ resolveWithObject: true });
    bluePaint = { count: 0, x: 0 };
    greenPaint = { count: 0, x: 0 };
    for (let i = 0; i < rgb.length; i += 3) {
      const match = matches(rgb, i, blue) ? bluePaint : rotated && matches(rgb, i, green) ? greenPaint : undefined;
      if (match) {
        match.count++;
        match.x += (i / 3) % info.width;
      }
    }
    if (!painted()) await delay(200);
  } while (!painted() && Date.now() < paintDeadline);
  assert.ok(painted(), "Blueprint paints the Original's authored colors");
  if (rotated) {
    assert.ok(greenPaint.x / greenPaint.count < bluePaint.x / bluePaint.count - 5,
      "The encoded bottom half paints on the left after clockwise orientation");
  }

  const preflight = await openPanel("layout.panel.preflight");
  const originalCheck = language === "en" ? "The Original for " + frame.id + " will be checked on export" :
    "Die Originaldatei für " + frame.id + " wird beim Export geprüft";
  await preflight.getByText(originalCheck, { exact: true }).waitFor();
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ language, targetLayer, frame: frame.id, original: link.hash, rotated, extent, bluePaint, greenPaint }));
} catch (error) {
  await page?.screenshot({ path: join(out, "failure.png") }).catch(() => undefined);
  throw error;
} finally {
  await browser?.close();
  host.server.closeAllConnections();
  await new Promise(finish => host.server.close(finish));
}

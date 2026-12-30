/** 🖼️ Verifies two same-Original proxy cards through Layout import, canvas pan, and Catalogue placement. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { planBrowserOutputPaths } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-output-paths.mjs";
import { awaitLayoutDownload } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/layout-download-wait.mjs";
import { countLinkedProxyColors } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-physical-interactions.mjs";

const [candidate, tag = "proxy-cards", ...extra] = process.argv.slice(2);
assert.ok(candidate && extra.length === 0, "Pass a fresh Layout Pages package and optional proof tag, or --oracle");
const ticket = dirname(fileURLToPath(import.meta.url));
const law = JSON.parse(await readFile(join(ticket, "layout-card-proxy-source-alias.json"), "utf8"));
const cases = law.cases.map((row, i) => ({ ...row, id: i ? "proxy-blue" : "proxy-red", color: row.pixel.slice(0, 3) }));
const [red, blue] = cases;
assert.equal(red.dataUrl.length, blue.dataUrl.length);
assert.equal(red.dataUrl.slice(-law.legacySuffixBytes), blue.dataUrl.slice(-law.legacySuffixBytes));
assert.notEqual(red.dataUrl, blue.dataUrl);
const pixels = bytes => sharp(bytes).removeAlpha().raw().toBuffer({ resolveWithObject: true });
const tolerable = 16;

function observedCards(paint) {
  const { width, height, channels } = paint.info;
  const counts = countLinkedProxyColors(paint, [0, 0, width, height], cases.map(row => row.color), tolerable);
  if (!counts.every(count => count >= 12)) return null;
  const sums = [[0, 0], [0, 0]];
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = (y * width + x) * channels;
    for (const [index, { color }] of cases.entries()) {
      if (color.every((value, channel) => Math.abs(value - paint.data[at + channel]) <= tolerable)) {
        sums[index][0] += x;
        sums[index][1] += y;
      }
    }
  }
  const points = sums.map(([x, y], i) => [x / counts[i], y / counts[i]]);
  if (points[1][0] <= points[0][0] + 30 || Math.abs(points[0][1] - points[1][1]) > 12) return null;
  return { counts, points, width, height };
}

function followsPan(before, after, dx, dy) {
  return after !== null && before.width === after.width && before.height === after.height &&
    before.points.every(([x, y], i) => Math.abs(after.points[i][0] - x - dx) <= 10 && Math.abs(after.points[i][1] - y - dy) <= 10);
}

function fixtureDocument(blank) {
  const [page] = blank.pages;
  assert.equal(blank.pages.length, 1);
  assert.deepEqual(page.frames, []);
  const [layer] = page.layers;
  assert.ok(layer.id);
  const size = Math.min(140, page.width / 4, page.height / 5);
  const [width, height] = law.dimensions;
  const links = cases.map(row => ({
    id: row.id, path: row.id + ".png", hash: law.sameOriginal, width, height, dpi: 72,
    colorProfile: null, state: "missing", proxyDataUrl: row.dataUrl,
  }));
  const frames = cases.map((row, index) => ({
    kind: "card", id: "frame-" + row.id, layerId: layer.id, linkId: row.id, cardKind: "image", content: "{}",
    visible: null, locked: null,
    bounds: { x: page.width * (index ? .57 : .18), y: page.height * .25, w: size, h: size, rotation: 0 },
  }));
  return {
    ...blank, name: "Exact Proxy Cards",
    links,
    pages: [{ ...page, frames, layers: page.layers.map(item => item.id === layer.id ? { ...item, objectIds: frames.map(frame => frame.id) } : item) }],
  };
}

async function verifyPaintOracle() {
  const rgb = values => values.slice(0, 3);
  const enlarged = await Promise.all(cases.map(async row => {
    const png = Buffer.from(row.dataUrl.split(",")[1], "base64");
    const width = law.dimensions[0];
    const [x, y] = law.sample;
    const source = await pixels(png);
    assert.deepEqual([...source.data.subarray(3 * (y * width + x), 3 * (y * width + x) + 3)], rgb(row.pixel));
    return sharp(png).resize(60, 60, { kernel: "nearest" }).png().toBuffer();
  }));
  const capture = async (second, dx = 0, dy = 0) => pixels(await sharp({
    create: { width: 360, height: 240, channels: 3, background: "#ffffff" },
  }).composite([
    { input: enlarged[0], left: 30 + dx, top: 40 + dy },
    { input: enlarged[second], left: 170 + dx, top: 40 + dy },
  ]).png().toBuffer());
  assert.equal(observedCards(await capture(0)), null, "Old sampled cache paints the red asset twice and must fail");
  const distinct = observedCards(await capture(1));
  assert.ok(distinct);
  assert.ok(followsPan(distinct, observedCards(await capture(1, 68, 42)), 68, 42));
  assert.equal(followsPan(distinct, distinct, 68, 42), false, "A static repaint must fail the pan checkpoint");
}

async function runBrowser() {
  const { outDir } = planBrowserOutputPaths(ticket, tag, ["report.json", "failure.png", "before.png", "panned.png", "downloads", join("downloads", "a".repeat(36))]);
  await mkdir(outDir, { recursive: true });
  const host = await serveStaticSite(resolve(candidate));
  const report = { steps: {}, errors: [], complete: false };
  let browser, page;
  const save = () => writeFile(join(outDir, "report.json"), JSON.stringify(report, null, 2));
  const stop = () => { void browser?.close().catch(() => {}); };
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  const deadline = setTimeout(stop, 600_000);
  const id = value => "[id=" + JSON.stringify(value) + "]";
  const suffix = value => "[id$=" + JSON.stringify("/" + value) + "]";
  const artifact = "framework.panel.artifact";
  const catalogue = "framework.panel.catalogue";
  const shortcut = process.platform === "darwin" ? "Meta+p" : "Control+p";
  try {
    process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
    const { chromium } = await import("playwright");
    browser = await chromium.launch({ channel: "chromium", headless: true, downloadsPath: join(outDir, "downloads") });
    page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, deviceScaleFactor: 1, locale: "en-US", acceptDownloads: true });
    page.on("pageerror", error => report.errors.push(String(error)));
    page.setDefaultTimeout(40_000);
    await page.goto(new URL("/?plugin=layout&example=blank", host.origin).href, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.documentElement.hasAttribute("data-semio-os-error") ||
      document.documentElement.dataset.semioOsReady === "layout", null, { timeout: 180_000 });
    assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);

    const invoke = async (action, label) => {
      await page.keyboard.press(shortcut);
      await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill(label);
      await page.locator('[role="dialog"] [data-command-item-id=' +
        JSON.stringify("command.app.layout.s.layout.layout@1/*#editor." + action) + ']:visible').click();
    };
    const downloadJson = async () => {
      const file = await awaitLayoutDownload(page, "exportJson", () => invoke("exportJson", "Export JSON"));
      assert.equal(await file.failure(), null);
      return JSON.parse(await readFile(await file.path(), "utf8"));
    };
    const panelTab = key => page.locator('[data-tab-id=' + JSON.stringify(key) + ']:visible');
    const panel = key => page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id=' + JSON.stringify(key) + ']:visible');
    const openPanel = async key => {
      const body = panel(key);
      if (await body.count() === 0) await panelTab(key).click();
      await body.waitFor();
      return body;
    };
    const closePanel = async key => {
      if (await panel(key).count()) await panelTab(key).click();
      await panel(key).waitFor({ state: "hidden" });
    };
    const ownerTab = page.locator('[data-slot="mode-dock-tab"][data-active=true][data-window-id*="blueprint" i]:visible');
    const waitFrame = (body, key) => body.locator(':is(' + id(key) + ',' + suffix(key) + '):visible').waitFor();
    const before = await downloadJson();
    const fixture = fixtureDocument(before);
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      invoke("pickImportFile", "Import File"),
    ]);
    await chooser.setFiles({ name: "exact-proxy-cards.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(fixture)) });
    const tree = await openPanel(artifact);
    for (const row of cases) await waitFrame(tree, "frame-" + row.id);
    await closePanel(artifact);
    const imported = await downloadJson();
    assert.deepEqual(imported.links.map(({ id, hash, state, proxyDataUrl }) => ({ id, hash, state, proxyDataUrl })),
      fixture.links.map(({ id, hash, state, proxyDataUrl }) => ({ id, hash, state, proxyDataUrl })));
    assert.deepEqual(imported.pages[0].frames.map(frame => [frame.kind, frame.cardKind, frame.linkId, frame.content]),
      fixture.pages[0].frames.map(frame => [frame.kind, frame.cardKind, frame.linkId, frame.content]));

    const owner = await ownerTab.getAttribute("data-window-id");
    assert.ok(owner);
    const surface = page.locator('[data-drawing-surface][data-surface-id=' + JSON.stringify("window:" + owner) + ']:visible');
    const canvas = surface.locator('canvas:not([aria-hidden=true]):visible');
    const observe = async (name, validate = Boolean) => {
      const end = Date.now() + 40_000;
      do {
        const shot = await canvas.screenshot({ timeout: 5000 });
        const value = observedCards(await pixels(shot));
        if (validate(value)) {
          await writeFile(join(outDir, name + ".png"), shot);
          report.steps[name] = value;
          await save();
          return value;
        }
        await page.waitForTimeout(140);
      } while (Date.now() < end);
      assert.fail(name + " did not paint both separate proxy colors at the expected positions");
    };
    const initial = await observe("before");
    const box = await canvas.boundingBox();
    assert.ok(box);
    await surface.press("h");
    const panX = 68, panY = 42;
    const x = box.x + box.width * .42, y = box.y + box.height * .66;
    await page.mouse.move(x, y);
    await page.mouse.down();
    try { await page.mouse.move(x + panX, y + panY, { steps: 8 }); }
    finally { await page.mouse.up(); }
    const panned = await observe("panned", value => followsPan(initial, value, panX, panY));
    await page.keyboard.press("h");

    const drag = async (row, fraction) => {
      const links = await openPanel(catalogue);
      const handle = links.locator(':is(' + id("layout-catalogue.link." + row.id) + ',' + suffix("layout-catalogue.link." + row.id) +
        ') [data-slot="drag-handle"][data-drag-role="transfer"]:visible');
      const [from, to] = await Promise.all([handle.boundingBox(), canvas.boundingBox()]);
      assert.ok(from && to, "Catalogue transfer handle and real Blueprint canvas");
      const start = { x: from.x + from.width / 2, y: from.y + from.height / 2 };
      const end = { x: to.x + to.width * fraction, y: to.y + to.height * .73 };
      const hit = await page.evaluate(({ start, end }) => [
        document.elementFromPoint(start.x, start.y)?.closest('[data-slot="drag-handle"]')?.getAttribute("data-drag-role"),
        document.elementFromPoint(end.x, end.y)?.closest("[data-surface-id]")?.getAttribute("data-surface-id"),
      ], { start, end });
      assert.deepEqual(hit, ["transfer", "window:" + owner]);
      assert.ok(end.y - to.y > panned.points[0][1] + 90, "Placement is below the proxy-card paint checkpoint");
      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      try { await page.mouse.move(end.x, end.y, { steps: 12 }); }
      finally { await page.mouse.up(); }
      await closePanel(catalogue);
    };
    for (const [index, row] of cases.entries()) {
      await drag(row, index ? .61 : .39);
      const body = await openPanel(artifact);
      await page.waitForFunction(({ panelId, expected }) => {
        const tree = document.querySelector('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id=' + JSON.stringify(panelId) + "]");
        return [...(tree?.querySelectorAll('[role="treeitem"][id]') ?? [])]
          .filter(row => row.id.split("/").at(-1).startsWith("frame-")).length === expected;
      }, { panelId: artifact, expected: 3 + index });
      assert.ok(await body.isVisible());
      await closePanel(artifact);
    }
    const after = await downloadJson();
    const placed = after.pages[0].frames.filter(frame => frame.kind === "image");
    assert.deepEqual(placed.map(frame => frame.linkId).sort(), cases.map(row => row.id).sort());
    assert.equal(after.links.length, 2, "Linked placement references the existing sources");
    assert.deepEqual(report.errors, []);
    report.steps.placement = placed.map(frame => ({ id: frame.id, link: frame.linkId, bounds: frame.bounds }));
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
    await save();
  }
}

await verifyPaintOracle();
if (candidate === "--oracle") console.log("Distinct PNG cards and translated paint pass; aliased and static paint fail.");
else await runBrowser();

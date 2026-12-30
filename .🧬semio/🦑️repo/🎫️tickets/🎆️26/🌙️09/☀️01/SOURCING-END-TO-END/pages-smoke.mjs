import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createReadStream } from "node:fs";
import { lstat, mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { dirname, extname, join, resolve } from "node:path";
import { assertReleaseBrowserEvidence, captureRelease, phoneTabsVerified, productionCatalogue, readReleaseInventory } from "./stage-pages.mjs";
import modules from "./pages-catalogue.json" with { type: "json" };
import appChannel from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json" with { type: "json" };
import { exercisePortableArchive } from "./pages-archive.mjs";
import { exerciseSliderHistory, exerciseStockDetails } from "./pages-details.mjs";
import { exerciseRestockExample } from "./pages-restock-example.mjs";
import { exerciseStockCsv } from "./pages-stock-csv.mjs";
import { exerciseGridKeyboard } from "./pages-grid-keyboard.mjs";
import { exerciseRecoveryV1 } from "./pages-recovery.mjs";
import { exercisePlacement } from "./pages-placement.mjs";
import { exercisePhotoCaption, exercisePhotoPreview, exercisePhotoUpload } from "./pages-photo-preview.mjs";
import { createCoreStartupProbe, installPagesStartupProbe, nativeSiteIdentityForStartup } from "./pages-startup-probe.mjs";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const { PNG } = require("pngjs");

const mime = {
  ".css": "text/css",
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".json": "application/json",
  ".mjs": "text/javascript",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
  ".woff2": "font/woff2",
};

/** 🧩️ Requires browser components whose descriptors and receipts match the current release. */
export async function verifyCatalogue(directory, profile = "release") {
  const { rows } = await readReleaseInventory(directory);
  const files = new Set(rows.map(row => row.path));
  const expected = profile === "prototype" ? modules.typology : productionCatalogue;
  const components = expected.map(id => ({ id, pluginId: "sourcing-module-" + id, tree: "🧩️extension-modules", role: "extension" }));
  if (profile === "release") components.unshift({ id: "sourcing", pluginId: "sourcing", tree: "🔌️plugin-modules", role: "plugin" });
  for (const { id, pluginId, tree, role } of components) {
    const parents = [...files].map(file => file.split("/")).filter(([section, folder, name, extra]) =>
      section === tree && folder?.endsWith(pluginId) &&
      !/[\\:]/u.test(folder) && name === "🌉️bridge.js" && extra === undefined
    ).map(parts => parts.slice(0, 2).join("/"));
    assert.equal(parents.length, 1, `Missing or duplicate catalogue module ${id}`);
    const [parent] = parents;
    const receiptPath = `${parent}/🧾️receipt.json`;
    assert.ok(files.has(receiptPath), `Missing catalogue module receipt ${id}`);
    assert.ok([...files].some(file => file.startsWith(`${parent}/`) && /\.wasm(?:\.gz\.bin)?$/u.test(file)), `Missing catalogue module binary ${id}`);
    const receiptText = await readFile(join(directory, receiptPath), "utf8");
    const receipt = profile === "release" ? parseComponentReceiptV1(receiptText) : JSON.parse(receiptText);
    assert.equal(receipt.profile, profile, `Wrong build profile for catalogue module ${id}`);
    if (profile !== "release") continue;
    const descriptorPath = `${parent}/🔣️.json`;
    assert.ok(files.has(descriptorPath), `Missing catalogue module descriptor ${id}`);
    const descriptor = JSON.parse(await readFile(join(directory, descriptorPath), "utf8"));
    assert.equal(descriptor.manifest?.pluginId, pluginId, `Wrong descriptor component for catalogue module ${id}`);
    assert.equal(descriptor.role, role, `Wrong component role for catalogue module ${id}`);
    assert.equal(descriptor.executionProtocol?.appChannelVersion, appChannel.channelVersion, `Wrong app channel for catalogue module ${id}`);
    assert.equal(receipt.pluginId, pluginId, `Wrong receipt component for catalogue module ${id}`);
    assert.equal(receipt.packageId, "semio:" + pluginId, `Wrong receipt package for catalogue module ${id}`);
    assert.equal(descriptor.packageId, receipt.packageId, `Wrong descriptor package for catalogue module ${id}`);
    const semanticPath = `${parent}/🛂️.descriptor.semio`;
    assert.ok(files.has(semanticPath), `Missing packed semantic descriptor for catalogue module ${id}`);
    const semanticDigest = createHash("sha256");
    for await (const chunk of createReadStream(join(directory, semanticPath))) semanticDigest.update(chunk);
    assert.equal(semanticDigest.digest("hex"), receipt.semanticDescriptorSha256, `Wrong semantic descriptor digest for catalogue module ${id}`);
  }
  return expected;
}

export async function verifyPreviewDecoders(directory) {
  const { rows } = await readReleaseInventory(directory);
  const files = rows.map(row => row.path);
  const layout = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📇️layout.json", import.meta.url), "utf8"));
  const workspace = new URL("../../../../../../../", import.meta.url);
  const owners = [...layout.chunks, ...layout.assets].filter(row => row.output.startsWith("🧊️model-decoders/"));
  assert.ok(owners.length, "No preview decoder assets in the production layout");
  return Promise.all(owners.map(async owner => {
    const [prefix, suffix] = owner.output.split("[hash]");
    const matches = files.filter(path => path.startsWith(`${layout.bundles}/${prefix}`) && path.endsWith(suffix));
    assert.equal(matches.length, 1, `Missing or duplicate preview decoder output for ${owner.source}`);
    const path = matches[0];
    if (extname(path) === ".wasm" || owner.kind === "source") {
      const emitted = await readFile(join(directory, path));
      if (extname(path) === ".wasm") assert.ok(WebAssembly.validate(emitted), "Invalid preview decoder binary: " + path);
      if (owner.kind === "source") {
        const supplied = await readFile(new URL(owner.source, workspace));
        assert.ok(emitted.equals(supplied), "Decoder asset differs from source: " + path);
      }
    }
    return path;
  }));
}

async function catalogueRows(profile = "release") {
  const sourcing = new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/", import.meta.url);
  const extensions = new URL("🧩️extensions/", sourcing);
  const directories = (await readdir(extensions, { withFileTypes: true })).filter(entry => entry.isDirectory());
  const definitions = new Map();
  for (const { name } of directories) {
    const definition = await readFile(new URL(`${name}/🧬️typology/🔣️.json`, extensions), "utf8").catch(error => {
      if (error.code !== "ENOENT") throw error;
    });
    if (definition === undefined) continue;
    const value = JSON.parse(definition);
    assert.ok(!definitions.has(value.id), `Duplicate catalogue definition ${value.id}`);
    definitions.set(value.id, value);
  }
  const fixtures = new URL("🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/", sourcing);
  const fixture = async name => JSON.parse(await readFile(new URL(name, fixtures), "utf8"));
  const { rich, combinedCounts, combinedIds } = await fixture("📦️expected-rich-demo.json");
  const richNames = rich.map(({ id, moduleId }) => {
    const definition = definitions.get(moduleId);
    const preset = definition?.presets.find(entry => `${moduleId}-${entry.id}` === id);
    assert.ok(preset, `Missing catalogue preset ${id}`);
    return { id, moduleId, label: preset.label };
  });
  const includesRecipes = profile !== "prototype";
  const recipeNames = includesRecipes ? (await fixture("📦️expected-stock.json")).map(({ id, moduleId, name }) => {
    const german = modules.recipeStockGerman[id];
    assert.ok(german, `Missing German demo stock name for ${id}`);
    return { id, moduleId, label: { en: name, de: german } };
  }) : [];
  const stock = [...richNames, ...recipeNames];
  if (includesRecipes) assert.deepEqual(stock.map(row => row.id).sort(), [...combinedIds].sort());
  const ids = includesRecipes ? [...productionCatalogue, "reuse"] : modules.typology;
  return ids.map(id => {
    const label = definitions.get(id)?.label ?? modules.recipeLabels[id];
    assert.ok(label, `Missing catalogue label for ${id}`);
    const names = stock.filter(row => row.moduleId === id).map(row => row.label);
    assert.ok(names.length > 0, `No demo stock for catalogue module ${id}`);
    if (includesRecipes) assert.equal(names.length, combinedCounts[id], `Demo stock fixture count for ${id}`);
    return { id, label, names };
  });
}

async function exerciseCatalogue(pool, catalogue, locale, touch) {
  const language = locale.startsWith("de") ? "de" : "en";
  const options = language === "de" ? /^Weitere Filter/u : /^More filters/u;
  const all = language === "de" ? "Alle Module" : "All modules";
  const button = name => pool.getByRole("button", { name, exact: true });
  const disclosure = pool.getByRole("button", { name: options });
  const opened = !await button(catalogue[0].label[language]).isVisible();
  const activate = control => touch ? control.tap({ timeout: 5000 }) : control.click({ timeout: 5000 });
  if (opened) await activate(disclosure);
  const rows = pool.locator("tbody tr");
  for (const module of catalogue) {
    await activate(button(module.label[language]));
    const expected = module.names.map(name => name[language]).sort();
    const sample = () => rows.evaluateAll(items => items.map(row =>
      (row.querySelector("td")?.textContent ?? "").replace(/^\s*(Drag to window|Verschieben)\s*/u, "").trim(),
    ).sort());
    const deadline = Date.now() + 10_000;
    let actual = await sample();
    while (JSON.stringify(actual) !== JSON.stringify(expected) && Date.now() < deadline) {
      await new Promise(resolve => setTimeout(resolve, 100));
      actual = await sample();
    }
    assert.deepEqual(actual, expected, `${locale}: catalogue module ${module.id}`);
    await activate(button(all));
    await pool.getByRole("button", { name: all, exact: true, pressed: true }).waitFor({ timeout: 5000 });
  }
  if (opened) await activate(disclosure);
}

async function tapStockName(page, control, title) {
  await control.scrollIntoViewIfNeeded({ timeout: 5_000 });
  const point = await control.evaluate((element, expected) => {
    const text = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = text.nextNode(); node; node = text.nextNode()) {
      if (node.textContent.trim() !== expected) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      for (const rect of range.getClientRects()) {
        const x = rect.x + rect.width / 2;
        const y = rect.y + rect.height / 2;
        const target = document.elementFromPoint(x, y);
        if (target && element.contains(target) && !target.closest('[data-slot="drag-handle"]')) return { x, y };
      }
    }
    return null;
  }, title);
  assert.ok(point, `Visible touch target for stock name ${title}`);
  await page.touchscreen.tap(point.x, point.y);
}

/** 🎨️ Measures the painted viewport so presence of a canvas alone cannot pass the preview gate. */
async function paintedPreview(canvas) {
  const snapshot = await canvas.screenshot({ scale: "css", timeout: 5000 });
  const { data, width, height } = PNG.sync.read(snapshot);
  const palette = new Set();
  for (let i = 0; i < data.length; i += 28) {
    if (data[i + 3] < 128) continue;
    palette.add((data[i] >> 3) * 1024 + (data[i + 1] >> 3) * 32 + (data[i + 2] >> 3));
  }
  return { width, height, colors: palette.size, sha256: createHash("sha256").update(snapshot).digest("hex") };
}

/** ⌨️ Verifies the production preview can be zoomed using its focused keyboard control. */
async function exercisePreviewKeyboard(canvas) {
  const world = canvas.locator("xpath=ancestor::*[@data-viewport-camera-json][1]");
  assert.equal(await world.getAttribute("tabindex"), "0", "Preview is missing from keyboard navigation");
  const distance = host => {
    const pose = JSON.parse(host.getAttribute("data-viewport-camera-json") ?? "null");
    if (!Array.isArray(pose?.position) || !Array.isArray(pose?.target)) return null;
    return Math.hypot(...pose.position.map((coordinate, axis) => coordinate - pose.target[axis]));
  };
  await world.focus();
  assert.ok(await world.evaluate(host => host === host.ownerDocument.activeElement), "Preview did not receive focus");
  const before = await world.evaluate(distance);
  assert.ok(Number.isFinite(before) && before > 0, "Preview has no finite camera distance");
  const zoomIn = before > 0.75;
  await world.press(zoomIn ? "Equal" : "Minus");
  const within = Date.now() + 5000;
  let after = before;
  while (Date.now() < within) {
    await world.evaluate(() => new Promise(resolve => requestAnimationFrame(resolve)));
    after = await world.evaluate(distance);
    if (Number.isFinite(after) && (zoomIn ? after < before * 0.92 : after > before * 1.08)) {
      return Number((after / before).toFixed(3));
    }
  }
  assert.fail(`Keyboard zoom did not change the preview camera distance (${before} to ${after})`);
}

/** 🕹️ Moves the actual 3D camera through the canvas and records its position change. */
async function exercisePreviewOrbit(page, canvas, touch) {
  const selector = "[data-viewport-camera-json]";
  const world = canvas.locator("xpath=ancestor::*[@data-viewport-camera-json][1]");
  const worldId = await world.getAttribute("data-surface-id");
  assert.ok(worldId, "Preview canvas has no identified drawing surface");
  const settled = await world.evaluate(async (host, attribute) => {
    let last = "", stable = 0;
    for (let frame = 0; frame < 60 && stable < 3; frame++) {
      await new Promise(resolve => requestAnimationFrame(resolve));
      const value = host.getAttribute(attribute) ?? "";
      stable = value === last ? stable + 1 : 0;
      last = value;
    }
    return stable >= 3 ? last : "";
  }, "data-viewport-camera-json");
  assert.ok(settled, "Preview camera did not settle before input");
  const before = JSON.parse(settled).position;
  assert.ok(Array.isArray(before) && before.length === 3 && before.every(Number.isFinite), "Preview has no finite camera position");
  const box = await canvas.boundingBox();
  assert.ok(box && box.width > 32 && box.height > 32, "Preview canvas cannot receive a gesture");
  const x = box.x + box.width * 0.34, y = box.y + box.height * 0.58;
  const dx = Math.min(64, box.width * 0.21), dy = -Math.min(38, box.height * 0.18);
  if (touch) {
    const input = await page.context().newCDPSession(page);
    try {
      await input.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      for (let step = 1; step <= 8; step++) {
        await input.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + dx * step / 8, y: y + dy * step / 8 }] });
      }
      await input.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    } finally { await input.detach(); }
  } else {
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x + dx, y + dy, { steps: 8 });
    await page.mouse.up();
  }
  const motion = await page.waitForFunction(({ selector, worldId, before }) => {
    const host = [...document.querySelectorAll(selector)].find(element => element.getAttribute("data-surface-id") === worldId && element.getBoundingClientRect().width > 0);
    const pose = JSON.parse(host?.getAttribute("data-viewport-camera-json") ?? "null");
    if (!Array.isArray(pose?.position)) return false;
    const distance = Math.hypot(...pose.position.map((coordinate, axis) => coordinate - before[axis]));
    return distance > 0.02 ? distance : false;
  }, { selector, worldId, before }, { timeout: 5000 });
  return Number((await motion.jsonValue()).toFixed(3));
}


/** ↩️ A keyboard history round trip leaves the curated item and its quantity intact. */
export async function exerciseCurationHistory(page, panel, title) {
  const row = panel.getByRole("row").filter({ hasText: title }).first();
  const amount = row.getByRole("spinbutton").first();
  await amount.waitFor({ timeout: 10000 });
  const curatedAmount = await amount.inputValue();
  assert.ok(Number(curatedAmount) > 0, "Curation must create a non-zero quantity");
  await page.locator("body").click({ position: { x: 5, y: 5 } });
  await page.keyboard.press("ControlOrMeta+z");
  await row.waitFor({ state: "detached", timeout: 10000 });
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await amount.waitFor({ timeout: 10000 });
  assert.equal(await amount.inputValue(), curatedAmount, "Redo restores the same quantity");
}

/** 📚️ Exercise the real read-write document library after an offline reload. */
async function exerciseDocumentLibrary(page, locale) {
  const language = locale.startsWith("de") ? "de" : "en";
  const terms = language === "de"
    ? { library: "Dokumente in diesem Browser", confirm: "Name übernehmen", copied: " (Kopie)", undo: "Rückgängig", fresh: "Neuen Verlauf beginnen", freshName: " (neuer Verlauf)" }
    : { library: "Documents in this browser", confirm: "Apply name", copied: " (copy)", undo: "Undo", fresh: "Start a fresh history", freshName: " (fresh history)" };
  const openLibrary = async () => {
    await page.keyboard.press("ControlOrMeta+p");
    const dialog = page.getByRole("dialog");
    await dialog.locator('input[id$="ui.search.input"]').fill(terms.library, { timeout: 5000 });
    await dialog.locator('[data-command-item-id="documents.show"]').click({ timeout: 5000 });
    const library = page.getByRole("region", { name: terms.library, exact: true });
    await library.waitFor({ timeout: 5000 });
    return library;
  };
  const library = await openLibrary();
  const current = library.getByRole("listitem").filter({ has: page.locator('[data-semio-action="open"][aria-current="true"]') });
  const originalId = await current.getAttribute("data-semio-document-id", { timeout: 5000 });
  assert.ok(originalId, "The active browser document needs a persistent identity");
  const original = library.locator(`[data-semio-document-id=${JSON.stringify(originalId)}]`);
  const title = "Sourcing browser check";
  await original.locator('[data-semio-action="rename"]').click({ timeout: 5000 });
  await original.getByRole("textbox", { name: "Name" }).fill(title);
  await original.getByRole("button", { name: terms.confirm, exact: true }).click();
  await original.getByText(title, { exact: true }).waitFor({ timeout: 5000 });
  await original.locator('[data-semio-action="duplicate"]').click({ timeout: 5000 });
  const copy = library.getByRole("listitem").filter({ has: page.getByText(title + terms.copied, { exact: true }) });
  await copy.waitFor({ timeout: 5000 });
  assert.notEqual(await original.getAttribute("data-semio-document-id"), await copy.getAttribute("data-semio-document-id"));
  await copy.locator('[data-semio-action="delete"]').click({ timeout: 5000 });
  await copy.waitFor({ state: "detached", timeout: 5000 });
  await library.getByRole("button", { name: terms.undo, exact: true }).click({ timeout: 5000 });
  await copy.waitFor({ timeout: 5000 });
  const sourceId = await copy.getAttribute("data-semio-document-id");
  assert.ok(sourceId, "The source copy needs a persistent identity");
  await copy.locator('[data-semio-action="open"]').click({ timeout: 5000 });
  await library.waitFor({ state: "detached", timeout: 20_000 });
  const reopened = await openLibrary();
  await reopened.getByRole("listitem").filter({
    has: page.locator('[data-semio-action="open"][aria-current="true"]').filter({ hasText: title + terms.copied }),
  }).waitFor({ timeout: 10_000 });
  await reopened.locator(`[data-semio-document-id=${JSON.stringify(sourceId)}]`).locator('[data-semio-action="open"]').click({ timeout: 5000 });
  await reopened.waitFor({ state: "detached", timeout: 5000 });
  const activeKey = await page.evaluate(id => Object.keys(localStorage).find(key => key.endsWith(":last") && localStorage.getItem(key) === id), sourceId);
  assert.ok(activeKey, "The active source must be recorded before starting fresh history");
  await page.keyboard.press("ControlOrMeta+p");
  const dialog = page.getByRole("dialog");
  await dialog.locator('input[id$="ui.search.input"]').fill(terms.fresh, { timeout: 5000 });
  const command = dialog.locator('[data-command-item-id="documents.fresh-history"]');
  assert.ok((await command.textContent())?.includes(terms.fresh), "Fresh history command must be localized");
  await command.click({ timeout: 5000 });
  await page.waitForFunction(({ key, id }) => { const current = localStorage.getItem(key); return current !== null && current !== id; }, { key: activeKey, id: sourceId }, { timeout: 20_000 });
  const after = await openLibrary();
  const source = after.locator(`[data-semio-document-id=${JSON.stringify(sourceId)}]`);
  await source.getByText(title + terms.copied, { exact: true }).waitFor({ timeout: 10_000 });
  const fresh = after.getByRole("listitem").filter({ has: page.locator('[data-semio-action="open"][aria-current="true"]').filter({ hasText: title + terms.copied + terms.freshName }) });
  await fresh.waitFor({ timeout: 20_000 });
  const freshId = await fresh.getAttribute("data-semio-document-id");
  assert.ok(freshId, "The fresh history needs a persistent identity");
  assert.notEqual(freshId, sourceId, "Fresh history must preserve its source identity");
  await fresh.locator('[data-semio-action="open"]').click({ timeout: 5000 });
  await after.waitFor({ state: "detached", timeout: 5000 });
}

async function browserSceneFailure(page, label, error, faults) {
  let evidence;
  try {
    const [tabs, panels] = await Promise.all([
      page.getByRole("tab").allTextContents(),
      page.getByRole("tabpanel").evaluateAll(nodes => nodes.map(node => ({
        label: node.getAttribute("aria-label") ?? document.getElementById(node.getAttribute("aria-labelledby"))?.textContent,
        text: node.innerText.slice(0, 300),
        filters: [...node.querySelectorAll("button, [role=switch]")].slice(0, 35).map(control => [control.getAttribute("aria-label"), control.getAttribute("title"), control.textContent?.trim().slice(0, 125)]),
      }))),
    ]);
    evidence = { tabs, panels };
  } catch {
    evidence = { pageClosed: page.isClosed() };
  }
  return new Error(`${label} failed (${JSON.stringify({ ...evidence, faults: faults.slice(0, 5) })}) — ${error instanceof Error ? error.message : String(error)}`, { cause: error });
}

/** 🌐️ Exercise a sourcing release with static file delivery and no development middleware. */
async function readPhoneTabEvidence(page) {
  const selector = '[data-slot="mode-dock-tabs"][data-mobile]';
  const strip = page.locator(selector).filter({ visible: true }).first();
  await strip.waitFor({ timeout: 8000 });
  const result = await strip.evaluate(element => {
    const rows = [...element.querySelectorAll(':scope > [data-slot="mode-dock-tab"]')];
    const tabs = rows.flatMap(row => [...row.querySelectorAll(':scope > [role="tab"]')]);
    const shown = rows.filter(row => row.querySelector(':scope > [role="tab"][aria-selected="true"]'));
    const dismiss = rows.flatMap(row => [...row.querySelectorAll(':scope [data-slot="mode-dock-tab-close"]')]);
    const bounds = element.getBoundingClientRect();
    const shownBounds = shown[0]?.getBoundingClientRect();
    const dimensions = [...tabs, ...dismiss].map(control => {
      const rect = control.getBoundingClientRect();
      return Math.min(rect.width, rect.height);
    });
    return {
      namedTabs: tabs.filter(tab => tab.innerText.trim()).length,
      minimumTargetPixels: dimensions.length ? Math.round(Math.min(...dimensions) * 100) / 100 : 0,
      shownInView: shown.length === 1 && shownBounds.left >= bounds.left - 1 && shownBounds.right <= bounds.right + 1,
      onlyShownClose: dismiss.length === 0 || (dismiss.length === 1 && shown[0]?.contains(dismiss[0])),
      dragHandles: rows.reduce((total, row) => total + row.querySelectorAll('[data-slot="drag-handle"]').length, 0),
    };
  });
  assert.ok(phoneTabsVerified(result), "Phone tab targets must be named, in view and touch sized " + JSON.stringify(result));
  return result;
}

/** 🌐️ Serves only the checksummed release roster to the browser. */
export function createPagesSmokeServer(root, files, nativeSite) {
  return createServer((request, response) => {
    let path;
    try {
      path = decodeURIComponent(new URL(request.url, "http://127.0.0.1").pathname).slice(1) || "index.html";
    } catch {
      response.writeHead(400).end();
      return;
    }
    const found = files.has(path) && !path.split("/").some(part => part === ".." || part.includes("\\"));
    if (!found) {
      if (!nativeSite || !request.headers.accept?.includes("text/html")) {
        response.writeHead(404).end();
        return;
      }
      path = "404.html";
    }
    response.writeHead(found ? 200 : 404, {
      "Content-Type": mime[extname(path)] ?? "application/octet-stream",
      "Content-Length": files.get(path),
    });
    if (request.method === "HEAD") { response.end(); return; }
    createReadStream(join(root, path)).on("error", () => response.destroy()).pipe(response);
  });
}

export async function smokePages(directory, viewport = { width: 1800, height: 1100 }, { catalogue, catalogueOnly = false, touch = false, prototypeProof = false, gpuUnavailable = false, startupOnly = false, roleOnly = false, restockExampleOnly = false, pointCloudOnly = false, recoveryOnly = false, signal, progress } = {}) {
  signal?.throwIfAborted();
  const root = resolve(directory);
  const inventory = await readReleaseInventory(root);
  const cases = JSON.parse(await readFile(new URL("./pages-smoke.json", import.meta.url), "utf8"));
  const files = new Map();
  let totalBytes = 0;
  for (const file of [inventory.file, ...inventory.rows.map(row => row.path)]) {
    assert.ok(file.split("/").every(part => part && part !== "." && part !== ".." && !part.includes("\\") && !part.includes(":")), `Invalid release file ${file}`);
    const info = await lstat(join(root, file));
    assert.ok(info.isFile(), `Release file must be a regular file: ${file}`);
    assert.ok(info.size <= 100 * 1024 ** 2, `File exceeds GitHub’s 100 MiB limit: ${file}`);
    files.set(file, info.size);
    totalBytes += info.size;
  }
  assert.ok(totalBytes <= 1_000_000_000, "Site exceeds GitHub Pages’ 1 GB limit");
  const server = createPagesSmokeServer(root, files, inventory.site);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  let browser, closing;
  const closeBrowser = () => { if (browser) closing ??= browser.close(); return closing; };
  const cancel = () => { void closeBrowser()?.catch(() => undefined); };
  signal?.addEventListener("abort", cancel, { once: true });
  try {
    signal?.throwIfAborted();
    browser = await chromium.launch(gpuUnavailable ? { args: ["--disable-webgl"] } : undefined);
    signal?.throwIfAborted();
    const newPage = locale => browser.newPage({ locale, viewport, hasTouch: touch, isMobile: touch });
    const verifyViewerCopyRole = async labels => {
      const page = await newPage(labels.locale), faults = [];
      page.on("pageerror", error => faults.push(error.message));
      page.on("response", response => { if (response.status() >= 400) faults.push(`${response.status()} ${response.url()}`); });
      page.on("requestfailed", request => { if (request.failure()?.errorText !== "net::ERR_ABORTED") faults.push(`${request.failure()?.errorText} ${request.url()}`); });
      try {
        await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: "domcontentloaded" });
        await page.getByRole("tabpanel", { name: labels.pool, exact: true }).locator("tbody tr").first().waitFor({ timeout: 60_000 });
        const veil = page.locator('[data-slot="introduction-veil"]');
        if (await veil.isVisible()) {
          const skip = veil.getByRole("button", { name: new RegExp(labels.skip, "iu") }).first();
          if (await skip.isVisible()) await skip.click(); else await page.keyboard.press("Escape");
          await veil.waitFor({ state: "detached", timeout: 10_000 });
        }
        const viewer = page.locator('[id="playground.navbar.roles.viewer"]');
        const editor = page.locator('[id="playground.navbar.roles.editor"]');
        assert.equal(await page.getByRole("button", { name: labels.viewer, exact: true }).getAttribute("id"), "playground.navbar.roles.viewer");
        assert.equal(await page.getByRole("button", { name: labels.editor, exact: true }).getAttribute("id"), "playground.navbar.roles.editor");
        await viewer.click();
        await page.locator('[id="playground.navbar.roles.viewer"][aria-pressed="true"]').waitFor({ timeout: 30_000 });
        await page.getByRole("tabpanel", { name: labels.preview, exact: true }).getByText(labels.noSelection, { exact: true }).waitFor({ timeout: 30_000 });
        await page.evaluate(() => {
          globalThis.__viewerCopyNotices = [];
          const scan = () => document.querySelectorAll("[data-notice-code]").forEach(element => {
            const code = element.getAttribute("data-notice-code");
            if (code && !globalThis.__viewerCopyNotices.includes(code)) globalThis.__viewerCopyNotices.push(code);
          });
          new MutationObserver(scan).observe(document.body, { childList: true, subtree: true, attributes: true });
          scan();
        });
        const category = page.locator('[id="command.category.edit"]');
        if (!await category.isVisible()) await page.locator('[id="framework.category.command"]').click();
        await category.waitFor({ timeout: 10_000 });
        const copy = page.locator('[id^="command."][id$=".copy"]:not([id^="command.category."])').first();
        if (!await copy.isVisible()) await category.click();
        await copy.waitFor({ timeout: 10_000 });
        assert.equal((await copy.innerText()).split("\n")[0].trim(), labels.copy);
        await copy.click();
        await editor.click();
        await page.locator('[id="playground.navbar.roles.editor"][aria-pressed="true"]').waitFor({ timeout: 130_000 });
        await page.waitForFunction(() => globalThis.__viewerCopyNotices.includes("clipboard.copy.empty-selection"), undefined, { timeout: 30_000 });
        assert.deepEqual(faults, [], labels.locale);
        return { locale: labels.locale, viewerPressed: true, emptySelectionFault: "clipboard.copy.empty-selection", editorPressedAfterFirstClick: true };
      } catch (error) {
        signal?.throwIfAborted();
        throw await browserSceneFailure(page, `${labels.locale}: Viewer Copy and first Editor click`, error, faults);
      } finally { await page.close(); }
    };
    const verifyRestockExample = async labels => {
      const page = await newPage(labels.locale);
      const faults = [];
      try {
        page.on("pageerror", error => faults.push(error.message));
        page.on("requestfailed", request => { if (request.failure()?.errorText !== "net::ERR_ABORTED") faults.push(`${request.failure()?.errorText} ${request.url()}`); });
        await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: "domcontentloaded" });
        const result = await exerciseRestockExample(page, labels);
        assert.deepEqual(faults, [], labels.locale);
        return result;
      } catch (error) {
        signal?.throwIfAborted();
        throw await browserSceneFailure(page, `${labels.locale}: Restock and No example`, error, faults);
      } finally { await page.close(); }
    };
    const verifyRecovery = async labels => {
      const page = await newPage(labels.locale), faults = [];
      page.on("pageerror", error => faults.push(error.message));
      page.on("requestfailed", request => { if (request.failure()?.errorText !== "net::ERR_ABORTED") faults.push(`${request.failure()?.errorText} ${request.url()}`); });
      page.on("response", response => { if (response.status() >= 400) faults.push(`${response.status()} ${response.url()}`); });
      try {
        const result = await exerciseRecoveryV1(page, `http://127.0.0.1:${server.address().port}/`, labels);
        assert.deepEqual(faults, [], `${labels.locale}: recovery diagnostic`);
        return result;
      } catch (error) {
        throw await browserSceneFailure(page, `${labels.locale}: recovery diagnostic`, error, faults);
      } finally { await page.close(); }
    };
    const verifyJourney = async labels => {
      const page = await newPage(labels.locale);
      const faults = [];
      try {
        const pageErrors = [];
        const wasmResponses = [];
        const started = performance.now();
        await page.addInitScript(installPagesStartupProbe);
        const coreStartup = startupOnly ? createCoreStartupProbe() : null;
        if (coreStartup) {
          await page.addInitScript(() => { if (location.origin !== "null") localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); });
          page.on("console", message => { if (message.type() === "debug") coreStartup.observe(message.text(), message.location().url); });
        }
        page.on("pageerror", error => { pageErrors.push(error.message); faults.push(error.message); });
        page.context().on("response", response => {
          if (response.status() >= 400) faults.push(`${response.status()} ${response.url()}`);
          const path = new URL(response.url()).pathname;
          if (response.ok() && /\.wasm(?:\.gz\.bin)?$/u.test(path)) {
            const entry = { path, milliseconds: Math.round(performance.now() - started), bodyEndMilliseconds: null, transmittedBodyBytes: null };
            wasmResponses.push(entry);
            void response.finished().then(async error => {
              if (error !== null) return;
              entry.bodyEndMilliseconds = Math.round(performance.now() - started);
              entry.transmittedBodyBytes = (await response.request().sizes()).responseBodySize;
            }).catch(() => undefined);
          }
        });
        page.on("requestfailed", request => {
          const error = request.failure()?.errorText;
          if (error !== "net::ERR_ABORTED") faults.push(`${error} ${request.url()}`);
        });
        await page.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: "domcontentloaded" });
        const panel = name => page.getByRole("tabpanel", { name, exact: true });
        const activate = (control, options = { timeout: 5_000 }) => touch ? control.tap(options) : control.click(options);
        const reveal = async name => {
          const tab = page.getByRole("tab").filter({ hasText: new RegExp("^" + name + "$", "u") });
          await panel(name).filter({ visible: true }).or(tab.filter({ visible: true })).first().waitFor({ timeout: 20_000 });
          if (!await panel(name).isVisible()) await activate(tab);
        };
        const revealSelection = async () => {
          await reveal(labels.preview);
          const preview = panel(labels.preview);
          const canvas = preview.locator("canvas").filter({ visible: true }).first();
          await canvas.waitFor({ timeout: 10_000 });
          await preview.getByText(labels.noSelection, { exact: true }).waitFor({ state: "hidden", timeout: 10_000 });
          const deadline = Date.now() + 5000;
          let raster = await paintedPreview(canvas);
          while (raster.colors < 4 && Date.now() < deadline) raster = await paintedPreview(canvas);
          assert.ok(raster.width >= 32 && raster.height >= 32 && raster.colors >= 4, `${labels.locale}: blank or unusable preview canvas ${JSON.stringify(raster)}`);
          return { raster, canvas };
        };
        const increase = new RegExp(`^${labels.increase}`, "u");
        const poolRows = panel(labels.pool).locator("tbody tr").filter({ has: page.getByRole("button", { name: increase }) });
        const stock = async row => {
          const label = await row.getByRole("button", { name: increase }).getAttribute("aria-label", { timeout: 60_000 });
          const separator = label.indexOf(", ");
          assert.ok(separator > 0 && separator < label.length - 2, `Missing stock name in ${label}`);
          return {
            title: label.slice(separator + 2),
            row: poolRows.filter({ has: page.getByRole("button", { name: label, exact: true }) }).first(),
          };
        };
        const { title, row: item } = await stock(poolRows.first());
        const firstRowMilliseconds = Math.round(performance.now() - started);
        const contacts = wasmResponses.map(entry => ({ ...entry }));
        const firstRowNavigation = await page.evaluate(() => {
          const navigation = performance.getEntriesByType("navigation")[0];
          const resources = performance.getEntriesByType("resource");
          const wasm = resources.filter(entry => /\.wasm(?:\.gz\.bin)?$/u.test(new URL(entry.name).pathname));
          const scripts = resources.filter(entry => /\.m?js$/u.test(new URL(entry.name).pathname));
          const startup = globalThis.sourcingSmokeStartup;
          return {
            domContentLoadedMilliseconds: Math.round(navigation.domContentLoadedEventEnd),
            observedMilliseconds: Math.round(performance.now()),
            wasmResponses: wasm.length,
            scriptResponses: scripts.length,
            scriptTransferredBytes: scripts.reduce((total, entry) => total + entry.transferSize, 0),
            scriptDecodedBytes: scripts.reduce((total, entry) => total + entry.decodedBodySize, 0),
            longTasks: startup?.longTasks ?? null,
            workerObservation: startup ? { available: startup.workerObservationAvailable, workers: startup.workers, milestones: startup.workerMilestones, droppedMilestones: startup.droppedMilestones } : null,
            lastWasmResponseMilliseconds: wasm.length ? Math.round(Math.max(...wasm.map(entry => entry.responseEnd))) : null,
          };
        });
        firstRowNavigation.contextWasmResponses = contacts;
        if (coreStartup) {
          assert.deepEqual(faults, [], labels.locale);
          return { locale: labels.locale, firstRowMilliseconds, firstRowNavigation, coreStartup: coreStartup.snapshot() };
        }
        const { row: otherRow } = await stock(poolRows.nth(1));
        const name = item.getByText(title, { exact: true }).first();
        const veil = page.locator('[data-slot="introduction-veil"]');
        if (await veil.count()) {
          const skip = veil.getByRole("button", { name: new RegExp(labels.skip, "iu") }).first();
          if (await skip.count()) await activate(skip, { force: true, timeout: 5_000 });
          else await page.keyboard.press("Escape");
          await veil.waitFor({ state: "detached", timeout: 5_000 });
        }
        if (catalogue) {
          await exerciseCatalogue(panel(labels.pool), catalogue, labels.locale, touch);
          assert.deepEqual(faults, [], labels.locale);
          console.log(`${labels.locale}: all ${catalogue.length} catalogue module filters passed`);
          if (catalogueOnly) return;
          await panel(labels.pool).getByRole("row").filter({ hasText: title }).first().waitFor({ timeout: 10_000 });
        }
        const increaseControl = item.getByRole("button", { name: increase });
        const curationStarted = performance.now();
        if (touch) await activate(increaseControl);
        else await increaseControl.press("Enter", { timeout: 5_000 });
        await reveal(labels.curated);
        await panel(labels.curated).getByRole("row").filter({ hasText: title }).first().waitFor({ timeout: 10_000 });
        const curationMilliseconds = Math.round(performance.now() - curationStarted);
        if (gpuUnavailable) {
          const quantity = panel(labels.curated).getByRole("row").filter({ hasText: title }).first().getByRole("spinbutton").first();
          const amount = await quantity.inputValue({ timeout: 10_000 });
          assert.ok(Number(amount) > 0, "Curation must work without WebGL");
          await name.click();
          await reveal(labels.preview);
          const description = labels.locale === "de-DE" ? /3D-Ansicht nicht verfügbar.*WebGL 2/u : /3D view unavailable.*WebGL 2/u;
          await panel(labels.preview).getByText(description).waitFor({ timeout: 10_000 });
          assert.equal(await quantity.inputValue(), amount);
          assert.deepEqual(faults, [], labels.locale);
          console.log(`${labels.locale}: localized preview fallback and curation passed with WebGL disabled`);
          return { locale: labels.locale, curationWithoutWebGLVerified: true };
        }
        let curationHistoryVerified = false, portableArchiveVerified = false;
        if (inventory.site && !touch) {
          await exerciseCurationHistory(page, panel(labels.curated), title);
          curationHistoryVerified = true;
          await exercisePortableArchive(page, panel(labels.curated), title, labels.locale);
          portableArchiveVerified = true;
        }
        await reveal(labels.pool);
        const filter = panel(labels.pool).getByRole("button", { name: labels.onlyCurated, exact: true });
        if (!prototypeProof) {
          await activate(filter);
          await otherRow.waitFor({ state: "detached", timeout: 10_000 });
          await item.waitFor({ state: "visible", timeout: 10_000 });
          await activate(filter);
          await otherRow.waitFor({ timeout: 10_000 });
        }
        const previewStarted = performance.now();
        if (touch) await tapStockName(page, name, title);
        else await activate(name);
        const { raster: previewRaster, canvas } = await revealSelection();
        const previewMilliseconds = Math.round(performance.now() - previewStarted);
        const previewKeyboardZoom = touch || prototypeProof ? null : await exercisePreviewKeyboard(canvas);
        const previewOrbitDistance = await exercisePreviewOrbit(page, canvas, touch);
        const gridKeyboard = inventory.site && !prototypeProof && !touch ? await exerciseGridKeyboard(page) : null;
        const phoneTabs = inventory.site && !prototypeProof && touch && viewport.width <= 600 ? await readPhoneTabEvidence(page) : null;
        await reveal(labels.curated);
        if (!prototypeProof) {
          const curatedRow = panel(labels.curated).getByRole("row").filter({ hasText: title }).first();
          await curatedRow.getByRole("spinbutton").waitFor({ timeout: 5_000 });
          await activate(page.getByRole("button", { name: labels.viewer, exact: true }));
          await curatedRow.getByRole("spinbutton").waitFor({ state: "detached", timeout: 10_000 });
          const curatedName = curatedRow.getByText(title, { exact: true }).first();
          if (touch) await tapStockName(page, curatedName, title);
          else await activate(curatedName, { timeout: 10_000 });
          await revealSelection();
        }
        if (inventory.site) {
          await page.waitForFunction(() => Boolean(navigator.serviceWorker.controller), undefined, { timeout: 15_000 });
        }
        const warmStarted = performance.now();
        await page.reload({ waitUntil: "domcontentloaded" });
        await reveal(labels.curated);
        await panel(labels.curated).getByRole("row").filter({ hasText: title }).first().waitFor({ timeout: 20_000 });
        const warmReloadMilliseconds = Math.round(performance.now() - warmStarted);
        assert.deepEqual(faults, [], labels.locale);
        let documentLibraryVerified = false, freshHistoryVerified = false, offlineReloadMilliseconds = null;
        let offlinePreviewRaster = null, offlinePreviewMilliseconds = null;
        if (inventory.site) {
          await page.context().setOffline(true);
          const offlineStarted = performance.now();
          await page.reload({ waitUntil: "domcontentloaded" });
          await reveal(labels.curated);
          await panel(labels.curated).getByRole("row").filter({ hasText: title }).first().waitFor({ timeout: 20_000 });
          offlineReloadMilliseconds = Math.round(performance.now() - offlineStarted);
          assert.deepEqual(pageErrors, [], labels.locale);
          console.log(`${labels.locale}: warm offline reload retained curated stock in ${offlineReloadMilliseconds} ms`);
          const offlineRow = panel(labels.curated).getByRole("row").filter({ hasText: title }).first();
          if (!prototypeProof) {
            const previewStarted = performance.now();
            const offlineName = offlineRow.getByText(title, { exact: true }).first();
            if (touch) await tapStockName(page, offlineName, title);
            else await activate(offlineName);
            ({ raster: offlinePreviewRaster } = await revealSelection());
            offlinePreviewMilliseconds = Math.round(performance.now() - previewStarted);
            assert.deepEqual(pageErrors, [], labels.locale);
            console.log(`${labels.locale}: offline stock preview painted in ${offlinePreviewMilliseconds} ms`);
          }
          if (!touch) {
            await reveal(labels.curated);
            const curatedQuantity = await offlineRow.getByRole("spinbutton").first().inputValue();
            assert.ok(Number(curatedQuantity) > 0, "Fresh history needs curated source content");
            await exerciseDocumentLibrary(page, labels.locale);
            await reveal(labels.curated);
            const freshQuantity = panel(labels.curated).getByRole("row").filter({ hasText: title }).first().getByRole("spinbutton").first();
            await freshQuantity.waitFor({ timeout: 20_000 });
            assert.equal(await freshQuantity.inputValue(), curatedQuantity, "Fresh history preserves the curated quantity");
            assert.deepEqual(pageErrors, [], labels.locale);
            documentLibraryVerified = true;
            freshHistoryVerified = true;
            console.log(`${labels.locale}: offline document rename, duplicate, delete, undo, open and fresh history passed`);
          }
        }
        console.log(`${labels.locale}: static boot, ${touch ? "touch" : "keyboard"} curation, ${prototypeProof ? "" : "read-only viewing, "}3D preview and reload passed (first pool row in ${firstRowMilliseconds} ms, warm reload in ${warmReloadMilliseconds} ms)`);
        return { locale: labels.locale, firstRowMilliseconds, firstRowNavigation, curationMilliseconds, previewMilliseconds, previewRaster, previewOrbitDistance, previewKeyboardZoom, gridKeyboard, phoneTabs, warmReloadMilliseconds, offlineReloadMilliseconds, offlinePreviewRaster, offlinePreviewMilliseconds, offlineVerified: inventory.site, documentLibraryVerified, freshHistoryVerified, curationHistoryVerified, portableArchiveVerified };
      } catch (error) {
        signal?.throwIfAborted();
        throw await browserSceneFailure(page, `${labels.locale}: static browser check`, error, faults);
      } finally {
        await page.close();
      }
    };
    const verifyDetails = async labels => {
      const detailPage = await newPage(labels.locale), detailFaults = [];
      detailPage.on("pageerror", error => detailFaults.push(error.message));
      detailPage.context().on("response", response => { if (response.status() >= 400) detailFaults.push(`${response.status()} ${response.url()}`); });
      detailPage.on("requestfailed", request => {
        const error = request.failure()?.errorText;
        if (error !== "net::ERR_ABORTED") detailFaults.push(`${error} ${request.url()}`);
      });
      try {
        if (pointCloudOnly) {
          await detailPage.goto(`http://127.0.0.1:${server.address().port}/`, { waitUntil: "domcontentloaded" });
          const pointCloudPlacement = await exercisePlacement(detailPage, labels, signal, { pointCloud: true });
          assert.deepEqual(detailFaults, [], `${labels.locale}: Point cloud placement`);
          return { locale: labels.locale, pointCloudPlacement };
        }
        const stockDetails = await exerciseStockDetails(detailPage, `http://127.0.0.1:${server.address().port}/`, labels.locale);
        const sliderHistory = await exerciseSliderHistory(detailPage, labels.locale);
        const photoCaption = await exercisePhotoCaption(detailPage, labels, signal);
        const photoUpload = await exercisePhotoUpload(detailPage, labels, signal);
        const modelPlacement = await exercisePlacement(detailPage, labels, signal);
        const photoPreview = await exercisePhotoPreview(detailPage, labels, signal);
        const stockCsv = await exerciseStockCsv(detailPage, labels.locale, true);
        assert.deepEqual(detailFaults, [], `${labels.locale}: stock Details, CSV, placement and photo preview`);
        return { stockDetails, sliderHistory, stockCsv, modelPlacement, photoCaption, photoUpload, photoPreview };
      } catch (error) {
        signal?.throwIfAborted();
        throw await browserSceneFailure(detailPage, `${labels.locale}: desktop Details and transfer`, error, detailFaults);
      } finally { await detailPage.close(); }
    };
    const verifyDesktopDetails = inventory.site && !touch && !gpuUnavailable && !startupOnly && !catalogueOnly;
    const checks = recoveryOnly ? cases.map(labels => [labels.locale, `${labels.locale}: Document recovery and retry`, () => verifyRecovery(labels)]) : pointCloudOnly ? cases.map(labels => [labels.locale, `${labels.locale}: Point cloud placement`, () => verifyDetails(labels)]) : restockExampleOnly ? cases.map(labels => [labels.locale, `${labels.locale}: Restock and No example`, () => verifyRestockExample(labels)]) : roleOnly ? cases.map(labels => [labels.locale, `${labels.locale}: Viewer Copy and first Editor click`, () => verifyViewerCopyRole(labels)]) : cases.flatMap(labels => {
      const localeChecks = [[labels.locale, `${labels.locale}: Checking the sourcing journey`, () => verifyJourney(labels)]];
      if (verifyDesktopDetails) localeChecks.push([`${labels.locale}:details`, `${labels.locale}: Details and transfer`, () => verifyDetails(labels)]);
      return localeChecks;
    });
    if (inventory.site && !gpuUnavailable && !startupOnly && !roleOnly && !restockExampleOnly && !pointCloudOnly && !recoveryOnly) checks.push(["nestedRoute", "Checking the nested 404 entry", async () => {
      const page = await newPage(cases[0].locale);
      try {
        const faults = [];
        page.on("pageerror", error => faults.push(error.message));
        page.on("response", response => { if (response.status() >= 400 && response.request().resourceType() !== "document") faults.push(`${response.status()} ${response.url()}`); });
        page.on("requestfailed", request => { if (request.failure()?.errorText !== "net::ERR_ABORTED") faults.push(`${request.failure()?.errorText} ${request.url()}`); });
        const response = await page.goto(`http://127.0.0.1:${server.address().port}/missing/nested-route`, { waitUntil: "domcontentloaded" });
        assert.equal(response.status(), 404, "Missing route must serve 404 status");
        await page.getByRole("tabpanel", { name: cases[0].pool, exact: true }).locator("tbody tr").first().waitFor({ timeout: 60_000 });
        assert.deepEqual(faults, [], "404 entry shell boot");
        console.log("Native 404 entry booted the Sourcing shell at a missing nested path");
      } finally { await page.close(); }
    }]);
    const verified = await runReleaseBrowserChecks(checks, { signal, progress });
    return cases.flatMap(({ locale }) => verified[locale] ? [roleOnly || restockExampleOnly || pointCloudOnly || recoveryOnly ? verified[locale] : { ...verified[locale], ...verified[`${locale}:details`] }] : []);
  } catch (error) {
    signal?.throwIfAborted();
    throw error;
  } finally {
    signal?.removeEventListener("abort", cancel);
    try { await closeBrowser(); }
    catch (error) { if (!signal?.aborted) throw error; }
    finally { await new Promise(resolve => server.close(resolve)); }
  }
}

/** 🖥️ Collects all independent browser verdicts in order, unless cancelled. */
export async function runReleaseBrowserChecks(checks, { signal, progress } = {}) {
  const results = {};
  const failures = [];
  for (const [id, label, check] of checks) {
    signal?.throwIfAborted();
    progress?.(label);
    signal?.throwIfAborted();
    try {
      results[id] = await check();
    } catch (error) {
      signal?.throwIfAborted();
      failures.push(new Error(`${label}: ${error instanceof Error ? error.message : String(error)}`, { cause: error }));
    }
    signal?.throwIfAborted();
  }
  if (failures.length) throw new AggregateError(failures, "The release failed browser verification");
  return results;
}

/** 🧾️ Make a staging receipt only after the browser profiles pass on identical bytes. */
export async function verifyPages(directory, receiptPath, { signal, progress } = {}) {
  const phase = label => {
    signal?.throwIfAborted();
    progress?.(label);
    signal?.throwIfAborted();
  };
  phase("Checking release inventory");
  const before = await captureRelease(directory, { signal, requireNative: true });
  const catalogue = await verifyCatalogue(directory);
  const decoders = await verifyPreviewDecoders(directory);
  const rows = await catalogueRows();
  const profiles = await runReleaseBrowserChecks([
    ["desktop", "Checking desktop", () => smokePages(directory, undefined, { catalogue: rows, signal, progress })],
    ["mobile", "Checking phone", () => smokePages(directory, { width: 390, height: 844 }, { catalogue: rows, touch: true, signal, progress })],
    ["tablet", "Checking tablet", () => smokePages(directory, { width: 834, height: 1194 }, { touch: true, signal, progress })],
    ["viewerCopyRole", "Checking Viewer Copy and first Editor click", () => smokePages(directory, undefined, { roleOnly: true, signal, progress })],
    ["restockExample", "Checking Restock and No example", () => smokePages(directory, undefined, { restockExampleOnly: true, signal, progress })],
    ["gpuUnavailable", "Checking graphics fallback", () => smokePages(directory, undefined, { gpuUnavailable: true, signal, progress })],
  ], { signal, progress });
  phase("Checking that the verified release is unchanged");
  assert.deepEqual(await captureRelease(directory, { signal }), before, "The release changed during browser verification");
  const receipt = { ...before, browserVerified: true, catalogue, decoders, ...profiles };
  assertReleaseBrowserEvidence(receipt);
  await mkdir(dirname(receiptPath), { recursive: true });
  signal?.throwIfAborted();
  await writeFile(
    receiptPath,
    JSON.stringify(receipt, null, 2) + "\n",
    { flag: "wx" },
  );
}

if (import.meta.main) {
  const [directory, mode, receiptPath] = process.argv.slice(2);
  assert.ok(directory, "Pass the sourcing release output directory");
  if (mode === "--receipt") assert.ok(receiptPath, "Pass the path for the verified release receipt");
  const viewport = mode === "mobile" ? { width: 390, height: 844 } : undefined;
  const controller = new AbortController();
  const { signal } = controller;
  const cancel = () => controller.abort(new Error("Pages verification cancelled"));
  process.on("SIGINT", cancel);
  process.on("SIGTERM", cancel);
  try {
    if (mode === "--receipt") await verifyPages(directory, receiptPath, { signal, progress: message => console.log(message) });
    else if (mode === "--point-cloud-placement") {
      assert.ok(receiptPath, "Pass the output path for the point cloud evidence");
      const before = await captureRelease(directory, { signal });
      nativeSiteIdentityForStartup(await readReleaseInventory(directory), before);
      await verifyCatalogue(directory);
      const results = await smokePages(directory, undefined, { pointCloudOnly: true, signal, progress: message => console.log(message) });
      assert.deepEqual(await captureRelease(directory, { signal }), before, "The release changed during point cloud verification");
      signal.throwIfAborted();
      await writeFile(receiptPath, JSON.stringify({ release: before, results }, null, 2) + "\n", { flag: "wx" });
    }
    else if (mode === "--restock-example") {
      assert.ok(receiptPath, "Pass the output path for the restock/example evidence");
      const before = await captureRelease(directory, { signal });
      const results = await smokePages(directory, undefined, { restockExampleOnly: true, signal, progress: message => console.log(message) });
      assert.deepEqual(await captureRelease(directory, { signal }), before, "The release changed during restock/example verification");
      await writeFile(receiptPath, JSON.stringify({ release: before, results }, null, 2) + "\n", { flag: "wx" });
    }
    else if (mode === "--recovery-diagnostic") {
      assert.ok(receiptPath, "Pass the output path for the recovery diagnostic");
      const before = await captureRelease(directory, { signal, requireNative: true });
      const site = nativeSiteIdentityForStartup(await readReleaseInventory(directory), before);
      await verifyCatalogue(directory);
      const recovery = await smokePages(directory, undefined, { recoveryOnly: true, signal, progress: message => console.log(message) });
      assert.deepEqual(await captureRelease(directory, { signal, requireNative: true }), before, "The release changed during recovery diagnostics");
      signal.throwIfAborted();
      await writeFile(receiptPath, JSON.stringify({ site, release: before, recovery }, null, 2) + "\n", { flag: "wx" });
      console.log("Recovery diagnostic saved");
    }
    else if (mode === "--startup-diagnostic") {
      assert.ok(receiptPath, "Pass the output path for the startup diagnostic");
      const before = await captureRelease(directory, { signal });
      const site = nativeSiteIdentityForStartup(await readReleaseInventory(directory), before);
      await verifyCatalogue(directory);
      const startup = await smokePages(directory, undefined, { startupOnly: true, signal });
      assert.deepEqual(await captureRelease(directory, { signal }), before, "The release changed during startup diagnostics");
      signal.throwIfAborted();
      await writeFile(receiptPath, JSON.stringify({ site, startup }, null, 2) + "\n", { flag: "wx" });
      console.log("Startup timings saved");
    }
    else if (mode === "--catalogue-only") {
      await verifyCatalogue(directory, receiptPath);
      await smokePages(directory, viewport, { signal, catalogue: await catalogueRows(receiptPath), catalogueOnly: true });
    } else await smokePages(directory, viewport, { signal, touch: mode === "mobile", gpuUnavailable: mode === "--gpu-unavailable" });
  } catch (error) {
    console.error(error);
    process.exitCode = signal.aborted && error === signal.reason ? 130 : 1;
  } finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
}

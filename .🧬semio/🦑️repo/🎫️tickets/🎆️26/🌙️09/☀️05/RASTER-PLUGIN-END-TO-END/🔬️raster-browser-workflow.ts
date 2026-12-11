import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, rmdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Browser, type Download, type Locator, type Page } from "playwright";
import sharp from "sharp";
import { importPayloadChunks } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework-os";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";
import { dismissIntroduction, seatLocale, unfoldActionsRail, windowIds } from "@semio-tech/framework-os-dev/testing/program-matrix";

const address = process.argv[2];
assert(address, "Pass the managed Raster React address");
const composite = '[data-surface-id$=":raster-composite"]';

async function boot(page: Page) {
  const timeout = 180_000;
  const response = await page.goto(address, { waitUntil: "domcontentloaded" });
  assert(response?.ok(), "Raster preview did not return a successful response");
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "Raster shell reported a startup error");
  await dismissIntroduction(page);
  await seatLocale(page, "en");
  await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout });
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1") {
    await page.waitForFunction((selector) => {
      const assets = document.querySelector(selector)?.getAttribute("data-assets-json") ?? "{}";
      return Object.hasOwn(JSON.parse(assets), "semio-emblem");
    }, composite, { timeout });
    await page.getByText(/^Image rendering failed:/).first().waitFor({ state: "hidden", timeout });
  }
}

async function action(page: Page, verb: string) {
  if (verb === "undo" || verb === "redo") { const history=page.getByText("History",{exact:true}).filter({visible:true}).first(); if(!(await page.getByText(verb === "undo" ? "Undo" : "Redo",{exact:true}).filter({visible:true}).first().isVisible()) && await history.isVisible()) await history.click(); const label=page.getByText(verb === "undo" ? "Undo" : "Redo",{exact:true}).filter({visible:true}).first(); await label.waitFor({state:"visible",timeout:10000}); await label.click(); return; }
  const selector = `[id="action.${verb}"]:visible`;
  const row = page.locator(selector).first();
  const directLabel = verb === "importPng" ? "Import PNG" : verb === "exportPng" ? "Export PNG" : "";
  if (!(await row.isVisible()) && !(directLabel && await page.getByText(directLabel,{exact:true}).filter({visible:true}).first().isVisible())) {
    const command = page.getByRole("button", { name: "Command", exact: true });
    if (await command.isVisible()) await command.click();
    else await unfoldActionsRail(page);
  }
  if (!(await row.isVisible()) && !(directLabel && await page.getByText(directLabel,{exact:true}).filter({visible:true}).first().isVisible()) && (["importPng", "exportPng", IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID] as string[]).includes(verb)) {
    const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
    if (await transfer.isVisible()) await transfer.click();
  }
  if (verb === "importPng" || verb === "exportPng") { const label=verb === "importPng" ? page.getByText("Import PNG",{exact:true}).filter({visible:true}).last() : page.getByText("Downloads the visible image as PNG with transparency. Layers remain editable.",{exact:true}).filter({visible:true}).first(); await label.waitFor({state:"visible",timeout:10000}); await label.click(); return; }
  await row.waitFor({ state: "visible", timeout: 30_000 });
  const staged = (await row.textContent())?.trim().endsWith("…");
  let pressed = false;
  if (verb === "importPng") {
    await row.locator("button[data-slot=tree-label]").first().scrollIntoViewIfNeeded({ timeout: 4000 }).catch(() => undefined);
    const geometry = await row.evaluate((element) => {
      const details = (node: Element | null) => {
        if (!node) return null;
        const box = node.getBoundingClientRect(), style = getComputedStyle(node);
        return { id: node.id, slot: node.getAttribute("data-slot"), box: [box.x, box.y, box.width, box.height],
          clip: style.clipPath, hit: style.pointerEvents, scroll: [node.scrollTop, node.clientHeight, node.scrollHeight] };
      };
      const label = element.querySelector("button[data-slot=tree-label]");
      const bounds = (label ?? element).getBoundingClientRect();
      const y = bounds.y + bounds.height / 2;
      const hits = [0.16, 0.5, 0.85].map((share) => {
        const x = bounds.x + bounds.width * share, top = document.elementFromPoint(x, y);
        return { x, y, contained: Boolean(top && element.contains(top)), id: top?.closest("[id]")?.id,
          slot: top?.getAttribute("data-slot") };
      });
      return { row: details(element), label: details(label), pane: details(element.closest("[data-slot=window-action-pane]")),
        body: details(element.closest("[data-slot=window-engagement-body]")), chrome: details(element.closest(`[id$=".engagement"]`)), hits };
    });
    console.log("[DEBUG] Raster import command geometry", geometry);
    const hit = geometry.hits.find((candidate) => candidate.contained);
    if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1") assert(hit, "Visible Import PNG cannot be reached by the pointer");
    if (hit) {
      await page.mouse.click(hit.x, hit.y);
      pressed = true;
    }
  }
  if (!pressed) await pressActionRow(row);
  if (staged) {
    const stage = page.locator(`[data-slot="window-action-pane"] [id$=".action.${verb}.execute"]:visible`).first();
    await stage.waitFor({ state: "visible", timeout: 8_000 });
    await pressActionRow(stage);
  }
}

async function pressActionRow(row: Locator) {
  const label = row.locator("button[data-slot=tree-label]").first();
  if (await label.count()) await label.press("Enter", { timeout: 20_000 });
  else await row.click({ timeout: 20_000 });
}

async function readDownload(download: Download) {
  const chunks: Buffer[] = [];
  for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
  return Buffer.concat(chunks);
}

async function downloadAction(page: Page, verb: string) {
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), action(page, verb)]);
  return { name: download.suggestedFilename(), bytes: await readDownload(download) };
}

async function png(page: Page) {
  const { name, bytes } = await downloadAction(page, "exportPng");
  assert.match(name, /\.png$/i);
  console.log("[PNG] bytes",bytes.length,"sha256",createHash("sha256").update(bytes).digest("hex"));
  const decoded = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert(decoded.info.width > 0 && decoded.info.height > 0);
  return decoded;
}

async function waitForCanvasColor(surface: Locator, target: readonly [number, number, number]) {
  const canvas = surface.locator("canvas").first();
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    const screenshot = await canvas.screenshot({ animations: "disabled", scale: "css", timeout: 10_000 });
    const { data, info } = await sharp(screenshot).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    let matches = 0, x = 0, y = 0;
    for (let index = 0; index < data.length; index += 4) {
      if (!target.every((channel, offset) => Math.abs(data[index + offset]! - channel) <= 3)) continue;
      const pixel = index / 4;
      matches += 1;
      x += pixel % info.width + 0.5;
      y += Math.floor(pixel / info.width) + 0.5;
    }
    if (matches >= 16) return { x: x / matches / info.width, y: y / matches / info.height };
  }
  assert.fail(`The visible Raster canvas did not show RGB ${target.join(", ")}`);
}

async function importPng(page: Page) {
  const diagnostic = process.env.RASTER_WORKFLOW_DIAGNOSTIC_COMPRESSED === "1";
  const width = 32;
  const image = await sharp({
    create: { width, height: width, channels: 4, background: { r: 23, g: 120, b: 80, alpha: 1 } },
  }).png({ compressionLevel: diagnostic ? 9 : 0 }).toBuffer();
  const payload = `data:image/png;base64,${image.toString("base64")}`;
  if (diagnostic) {
    assert(payload.length < 65_536, "The compressed diagnostic must fit the previous command-wire limit");
    console.log("[DEBUG] Raster compressed diagnostic input", image.length);
  } else assert(importPayloadChunks(payload).length >= 1, "The file picker must produce an import payload");
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), action(page, "importPng")]);
  await chooser.setFiles({ name: "raster-workflow.png", mimeType: "image/png", buffer: image });
  await waitForImportedAsset(page, "", true);
  return image;
}

async function importedAsset(page: Page) {
  const layers = await page.locator(composite).first().getAttribute("data-layers-json");
  const key = (JSON.parse(layers ?? "[]") as Array<{ name: string; imageKey?: string }>).find((layer) => layer.name === "Imported Image")?.imageKey;
  assert(key, "The rendered imported layer has no image asset");
  return key;
}

async function waitForImportedAsset(page: Page, key: string, changed = false, surfaceSelector = composite) {
  const witness = await page.waitForFunction(({ selector, expected, changed }) => {
    const layers = document.querySelector(selector)?.getAttribute("data-layers-json");
    const imageKey = (JSON.parse(layers ?? "[]") as Array<{ name: string; imageKey?: string }>).find((layer) => layer.name === "Imported Image")?.imageKey;
    return imageKey && (changed ? imageKey !== expected : imageKey === expected) ? imageKey : false;
  }, { selector: surfaceSelector, expected: key, changed }, { timeout: process.env.RASTER_WORKFLOW_TRACE_TRANSPORT === "1" ? 120_000 : 60_000 });
  const imageKey = await witness.jsonValue();
  await witness.dispose();
  assert(imageKey, "The renderer did not publish the expected image asset");
  return imageKey;
}

async function artifactLayer(page: Page, name: string) {
  const row = page.getByRole("treeitem", { name, exact: true }).filter({ visible: true }).first();
  const panel = page.getByRole("tab", { name: "Artifact", exact: true })
    .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  if (!(await row.isVisible())) await panel.click();
  await row.waitFor({ state: "visible", timeout: 30_000 });
  return { row, panel };
}

async function stroke(page: Page, surface: Locator, point: { x: number; y: number }, previousAsset: string, surfaceSelector = composite) {
  const { row, panel } = await artifactLayer(page, "Imported Image");
  await row.click();
  await page.getByRole("treeitem", { name: "Imported Image", exact: true, selected: true }).first().waitFor({ state: "visible", timeout: 30_000 });
  await panel.click();
  const editor = surface.getByRole("application", { name: "Image editor" });
  await editor.focus();
  await page.keyboard.press("b");
  await surface.and(page.locator('[data-scene-utility="paintBrush"]')).waitFor({ state: "visible", timeout: 30_000 });
  const box = await surface.locator("canvas").first().boundingBox();
  assert(box, "Raster canvas is not visible");
  const x = box.x + box.width * point.x, y = box.y + box.height * point.y;
  assert(await editor.evaluate((element, point) => element.contains(document.elementFromPoint(point.x, point.y)), { x, y }), "The imported image is covered by another control");
  await page.mouse.move(x - 6, y);
  await page.mouse.down();
  await page.mouse.move(x + 6, y + 6, { steps: 6 });
  const releaseStarted = performance.now();
  await page.mouse.up();
  const [asset] = await Promise.all([
    waitForImportedAsset(page, previousAsset, true, surfaceSelector).then((key) => ({ key, milliseconds: performance.now() - releaseStarted })),
    surface.getByRole("status").filter({ hasText: /^Edit applied$/ }).waitFor({ timeout: 30_000 }),
  ]);
  console.log(`[STAGE] Stroke release to published image asset: ${Math.round(asset.milliseconds)} ms`);
  return asset.key;
}

const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const downloadsPath = await mkdtemp(join(generated, "raster-browser-"));
let browser: Browser | undefined;
const browserDiagnostics: string[] = [];
const transportDiagnostics: string[] = [];
const errors: string[] = [];
async function recordBrowserDiagnostics(page: Page) {
  page.on("response", (response) => {
    const url = new URL(response.url());
    const pathname = decodeURIComponent(url.pathname);
    if (pathname.includes("🔌️plugin-modules/🖨️raster/")) console.log("[NETWORK] Raster", response.status(), response.url());
    else if (process.env.RASTER_WORKFLOW_TRACE_GPU === "1" && /(?:surface[_-]rs|\.wasm$)/i.test(pathname)) {
      console.log("[NETWORK] Raster graphics", response.status(), pathname);
    }
  });
  const preview = new URL(address);
  await page.routeWebSocket((url) => url.host === preview.host && url.pathname === "/" && url.searchParams.has("token"), (socket) => {
    const upstream = socket.connectToServer();
    upstream.onMessage((message) => {
      if (typeof message === "string" && /"type"\s*:\s*"(?:update|full-reload|prune)"/.test(message)) return;
      socket.send(message);
    });
  });
  if (process.env.RASTER_WORKFLOW_TRACE_DRIVE === "1") {
    await page.route((url) => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts"), async (route) => {
      const response = await route.fetch();
      let body = await response.text();
      const replace = (old: string, next: string) => {
        assert(body.includes(old), `The running turn driver does not contain ${old}`);
        body = body.replace(old, next);
      };
      replace("await shardClient.startJob(actorId, job, kind, input);\n      runningJobs.add(key);", `await shardClient.startJob(actorId, job, kind, input);\n        runningJobs.add(key);
        console.warn("[DEBUG] Raster drive reserved start", job.toString(), kind);
        let rasterJobSteps = 0;`);
      replace("const outcome = await shardClient.stepJob(actorId, job, jobStepBudget);", `const outcome = await shardClient.stepJob(actorId, job, jobStepBudget);
        rasterJobSteps++;
        if (rasterJobSteps <= 4 || rasterJobSteps % 128 === 0 || outcome.status !== "running" || outcome.progress?.byteLength) {
          const detail = outcome.status === "running" ? outcome.progress : outcome.status === "failed" ? outcome.value : undefined;
          console.warn("[DEBUG] Raster drive reserved step", job.toString(), rasterJobSteps, outcome.status,
            detail ? new TextDecoder().decode(detail.subarray(0, 300)) : "");
        }`);
      replace("last = await shardClient.stepJob(actorId, job, jobStepBudget);\n            step += 1;", `last = await shardClient.stepJob(actorId, job, jobStepBudget);
            step += 1;
            if (step <= 4 || step % 128 === 0 || last.status !== "running" || last.progress?.byteLength) {
              const detail = last.status === "running" ? last.progress : last.status === "failed" ? last.value : undefined;
              console.warn("[DEBUG] Raster drive spawned step", job.toString(), kind, step, last.status,
                detail ? new TextDecoder().decode(detail.subarray(0, 300)) : "");
            }`);
      replace('for (const effect of routeHostEffects(instanceId, settled.effects, port, "job-completion"))', `
        console.warn("[DEBUG] Raster drive job completion", job.toString(), outcome.status, settled.effects.map(effect => effect.tag).join(","));
        for (const effect of routeHostEffects(instanceId, settled.effects, port, "job-completion"))`);
      replace("const previousIngress = terminal;", `const previousIngress = terminal;
        if (continuations < 4 || continuations % 128 === 0) {
          console.warn("[DEBUG] Raster drive ingress", inspected.actionId, continuations, terminal,
            typeof continued.status === "string" ? continued.status : continued.status?.tag,
            continued.effects.map(effect => effect.tag).join(","), continued.deferredEvents ?? 0);
        }`);
      await route.fulfill({ response, body });
    });
  }
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT === "1") {
    await page.route((url) => decodeURIComponent(url.pathname).includes("/🔌️PluginRuntime/📥️invocation-frames/"), async (route) => {
      const response = await route.fetch();
      const body = await response.text();
      const close = /closeInvoke\(\{\s*failed:\s*true\s*\}\);/;
      assert.match(body, close, "The live invocation failure trace could not be found");
      const diagnostic = `console.warn("[DEBUG] Raster invocation failed", String(actionId), error instanceof Error ? error.message : String(error));`;
      const done = /return response;/;
      assert.match(body, done, "The live invocation reply trace could not be found");
      const result = `if (actionId === "importPngFile" || actionId === "exportPng" || actionId === "setCompositeViewport") console.warn(
        "[DEBUG] Raster invocation reply", String(actionId), JSON.stringify({
          frames: frames.map(frame => Object.keys(frame)),
          mutations: response.mutations.length,
          output: response.output && typeof response.output === "object" ? Object.keys(response.output) : String(response.output),
          diagnostics: response.diagnostics.map(value => ({code: value?.code, message: value?.message, stage: value?.stage})),
        }));`;
      await route.fulfill({ response, body: body.replace(close, (failure) => failure + diagnostic).replace(done, (reply) => result + reply) });
    });
  }
  const record = (line: string) => {
    browserDiagnostics.push(line.slice(0, 500));
    if (browserDiagnostics.length > 30) browserDiagnostics.shift();
  };
  page.on("console", (message) => {
    if (message.type() === "error" || message.type() === "warning") {
      const line = message.text();
      record(line);
      if (/importPngFile|exportPng|file-open|segmented-download|typed command|command ingress|refused|invocation (failed|reply)|Raster drive/i.test(line)) {
        if (process.env.RASTER_WORKFLOW_TRACE_DRIVE === "1" && line.includes("Raster drive")) console.log(line);
        transportDiagnostics.push(line.slice(0, 700));
        if (transportDiagnostics.length > 18) transportDiagnostics.shift();
      }
    }
  });
  page.on("requestfailed", (request) => {
    record(`${new URL(request.url()).pathname}: ${request.failure()?.errorText ?? "failed"}`);
  });
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT === "1") await page.addInitScript(() => {
    document.addEventListener("click", (event) => {
      if (!(event.target instanceof Element)) return;
      const target = event.target.closest("button, input[type=file]");
      if (target) console.warn("[DEBUG] Raster click", target.closest("[id]")?.id, target.getAttribute("data-slot"), event.isTrusted);
    }, true);
    const click = HTMLInputElement.prototype.click;
    HTMLInputElement.prototype.click = function () {
      if (this.type === "file") console.warn("[DEBUG] Raster file input click", this.accept, navigator.userActivation.isActive);
      return click.call(this);
    };
  });
}
try {
  browser = await chromium.launch({ headless: true, downloadsPath, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
  const options = { viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true };
  const page = await (await browser.newContext(options)).newPage();
  page.on("pageerror", (error) => errors.push(error.message));
  await recordBrowserDiagnostics(page);
  await boot(page);
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1" && process.env.RASTER_WORKFLOW_PROBE_IMPORT !== "1") {
    const selectionFixture = new URL("../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🖱️selection/🔣️.json", import.meta.url);
    const {demoOpenLayerId} = JSON.parse(await readFile(selectionFixture, "utf8"));
    const layers = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as Array<{ id: string; name: string }>;
    const expected = layers.find(layer => layer.id === demoOpenLayerId);
    assert(expected, "The initial layer must exist in the rendered document");
    const { panel } = await artifactLayer(page, expected.name);
    await page.getByRole("treeitem", { name: expected.name, exact: true, selected: true }).first().waitFor({ state: "visible", timeout: 30_000 });
    await panel.click();
  }
  const canvasWitness = await page.locator(composite).first().evaluate((element) => {
    const assets = JSON.parse(element.getAttribute("data-assets-json") ?? "{}");
    const layers = JSON.parse(element.getAttribute("data-layers-json") ?? "[]");
    return { assetKeys: Object.keys(assets), layers: Array.isArray(layers)
      ? layers.map(({ name, imageKey }: { name: string; imageKey?: string }) => ({ name, imageKey }))
      : Object.keys(layers) };
  });
  console.log("[DEBUG] Raster initial compositor", canvasWitness);
  const example = page.getByRole("combobox", { name: "Example", exact: true });
  console.log("[STAGE] selecting No example");
  await example.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click({force:true});
  await page.waitForFunction(selector => ((layers) => layers.length === 1 && layers[0]?.name === "Background")(JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]")), composite, { timeout: 90_000 });
  console.log("[STAGE] empty example applied; importing PNG");
  const sourcePng = await importPng(page);
  const originalAsset = await importedAsset(page);
  await waitForImportedAsset(page, originalAsset, false, "[data-view-mode=\"navigator\"][data-layers-json]");
  const surface = page.locator(composite).first();
  const before = await png(page);
  console.log("[STAGE] PNG export downloaded");
  const source = await sharp(sourcePng).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(before.info.width, 512);assert.equal(before.info.height, 512);
  const expected = Buffer.alloc(before.info.width * before.info.height * 4);
  const left = Math.floor((before.info.width - source.info.width) / 2), top = Math.floor((before.info.height - source.info.height) / 2);
  for (let row = 0; row < source.info.height; row++) source.data.copy(expected, ((top + row) * before.info.width + left) * 4, row * source.info.width * 4, (row + 1) * source.info.width * 4);
  assert(before.data.equals(expected), "PNG export differs from the independently decoded centered import and transparent canvas");
  console.log("[STAGE] independent PNG pixel oracle passed");
  const importedPoint = { x: 0.5, y: 0.485 };
  const paintedAsset = await stroke(page, surface, importedPoint, originalAsset);
  const edited = await png(page);
  assert.deepEqual(edited.info, before.info);
  assert(!edited.data.equals(before.data), "The completed stroke did not change exported pixels");
  await action(page, "undo");
  await waitForImportedAsset(page, originalAsset);
  assert.deepEqual((await png(page)).data, before.data, "Undo did not restore the original pixels");
  await action(page, "redo");
  await waitForImportedAsset(page, paintedAsset);
  assert.deepEqual((await png(page)).data, edited.data, "Redo did not restore the edited pixels");

  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
  assert.match(archive.name, /\.semio-archive$/);
  assert(decodeDocumentArchiveBytes(archive.bytes));
  const fresh = await (await browser.newContext(options)).newPage();
  fresh.on("pageerror", (error) => errors.push(error.message));
  await recordBrowserDiagnostics(fresh);
  await boot(fresh);
  const originalWindows = await windowIds(fresh);
  const [chooser] = await Promise.all([fresh.waitForEvent("filechooser"), action(fresh, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);
  await chooser.setFiles({ name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
  await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({ timeout: 90_000, state: "attached" });
  const reopenedWindow = await fresh.waitForFunction((original) => [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id]')]
    .map((tab) => tab.getAttribute("data-window-id"))
    .find((id): id is string => id !== null && id.endsWith("::raster-composite") && !original.includes(id)), originalWindows, { timeout: 90_000 });
  const windowId = await reopenedWindow.jsonValue();
  await reopenedWindow.dispose();
  assert(windowId, "The archive import did not open a document window");
  const tab = fresh.locator(`[data-slot="mode-dock-tab"][data-window-id=${JSON.stringify(windowId)}]`).getByRole("tab");
  await tab.click();
  const panel = await tab.getAttribute("aria-controls");
  assert(panel, "The reopened window has no accessible editor panel");
  const reopenedSelector = `[id=${JSON.stringify(panel)}] ${composite}`;
  const reopenedSurface = fresh.locator(reopenedSelector);
  await reopenedSurface.waitFor({ state: "visible" });
  await waitForImportedAsset(fresh, paintedAsset, false, reopenedSelector);
  assert.deepEqual((await png(fresh)).data, edited.data, "Opening the editable archive did not restore the edited image");
  const reopenedPoint = { x: 0.5, y: 0.515 };
  await stroke(fresh, reopenedSurface, reopenedPoint, paintedAsset, reopenedSelector);
  assert(!(await png(fresh)).data.equals(edited.data), "Pixels in the reopened archive are not editable");
  for (const openedPage of [page, fresh]) assert.equal(await openedPage.getByText("WebGPU did not initialize", { exact: true }).count(), 0);
  assert.deepEqual(errors, []);
  console.log("[DEBUG] Raster browser verified PNG import, paint, undo, redo, editable archive reopen and PNG pixel equality");
} catch (error) {
  for (const page of browser?.contexts().flatMap((context) => context.pages()) ?? []) {
    const status = await page.locator("[data-semio-os-error], [role=status]:visible, [role=alert]:visible").allTextContents().catch(() => []);
    const notices = await page.locator("[data-notice-code]").evaluateAll((items) => items
      .map((item) => item.getAttribute("data-notice-code"))).catch(() => []);
    const inputs = await page.locator("input[type=file]").evaluateAll((items) => items.map((item) => ({
      id: item.id, accept: item.getAttribute("accept"),
    }))).catch(() => []);
    const invocations = await page.evaluate(() => (performance.getEntriesByType("measure") as PerformanceMeasure[])
      .filter((entry) => entry.name.startsWith("semio.hop.") && /^(importPng|exportPng)/.test(String(entry.detail?.actionId)))
      .slice(-18).map(({ name, duration, detail }) => ({ name, duration, action: detail?.actionId, effects: detail?.effects, failed: detail?.failed }))).catch(() => []);
    await page.screenshot({path:join(generated,"raster-mixed-failure.png"),fullPage:true}).catch(()=>undefined);
    console.error("[DEBUG] Raster semantic state", await page.locator(composite).evaluateAll(items=>items.map(item=>({layers:JSON.parse(item.getAttribute("data-layers-json") ?? "[]"),assetKeys:Object.keys(JSON.parse(item.getAttribute("data-assets-json") ?? "{}"))}))).catch(()=>[]), (await page.locator("body").innerText().catch(()=>"")).slice(0,12000));
    console.error("[DEBUG] Raster browser failure", { status: status.map((value) => value.trim().slice(0, 300)), notices, inputs, invocations, transportDiagnostics, errors, browserDiagnostics });
  }
  throw error;
} finally {
  try {
    await browser?.close();
  } finally {
    await rm(downloadsPath, { recursive: true, force: true });
    await rmdir(generated).catch((error: NodeJS.ErrnoException) => {
      if (!["ENOTEMPTY", "ENOENT", "EEXIST"].includes(error.code ?? "")) throw error;
    });
  }
}

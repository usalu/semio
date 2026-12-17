import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, rmdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Browser, type Download, type Locator, type Page } from "playwright";
import sharp from "sharp";
import { importPayloadChunks } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework-os";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";
import { dismissIntroduction, seatLocale, unfoldActionsRail } from "@semio-tech/framework-os-dev/testing/program-matrix";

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
  const row = page.locator(`[id="action.${verb}"]:visible`).first();
  const labels = new Map([
    ["importPng", "Import PNG"],
    ["exportPng", "Export PNG"],
    [IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, "Import Document…"],
    [EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, "Export Document"],
  ]);
  const label = labels.get(verb);
  const direct = label ? page.getByText(label, { exact: true }).and(page.locator(':is(button, [role="menuitem"]), :is(button, [role="menuitem"]) *')).filter({ visible: true }).last() : null;
  if (label && process.env.RASTER_DEBUG_ACTION_LOCATOR === "1") {
    const candidates = await page.getByText(label, { exact: true }).filter({ visible: true }).evaluateAll(nodes => nodes.map(node => {
      const chain = [];
      for (let at: Element | null = node; at && chain.length < 8; at = at.parentElement) {
        chain.push([at.tagName, at.id, at.getAttribute("role"), at.getAttribute("data-slot"), at.getAttribute("aria-label")]);
      }
      return chain;
    }));
    console.log("[ACTION]", verb, JSON.stringify(candidates));
  }
  const ready = async () => (await row.isVisible()) || (await direct?.isVisible()) === true;
  if (!(await ready())) {
    const command = page.getByRole("button", { name: "Command", exact: true });
    if (await command.isVisible()) {
      if (await command.getAttribute("aria-pressed") !== "true") await command.click();
    } else await unfoldActionsRail(page);
  }
  if (!(await ready()) && (["importPng", "exportPng", IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID] as string[]).includes(verb)) {
    const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
    if (await transfer.isVisible()) {
      const expanded = await transfer.evaluate(node => node.closest("[aria-expanded]")?.getAttribute("aria-expanded"));
      if (expanded !== "true") await transfer.click();
    }
    const group = page.getByText(verb.startsWith("import") ? "Import" : "Export", { exact: true }).filter({ visible: true }).first();
    if (!(await ready()) && (await group.isVisible())) await group.click();
  }
  if (direct && !(await row.isVisible())) {
    await direct.waitFor({ state: "visible", timeout: 15_000 });
    await direct.click();
    return;
  }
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
  const started = await page.evaluate(() => performance.now());
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), action(page, verb)]).catch(async error => {
    const matchingInvocations = await page.evaluate(({ started, verb }) => performance.getEntriesByName("semio.hop.invoke").filter(entry =>
      entry.startTime >= started && (entry as PerformanceMeasure).detail?.actionId === verb).map(entry => Math.round(entry.duration)), { started, verb });
    const candidateActions = await page.locator(`[id="action.${verb}"]:visible`).evaluateAll(rows => rows.map(row => ({
      role: row.getAttribute("role"), disabled: row.getAttribute("aria-disabled"), buttons: row.querySelectorAll("button").length,
    })));
    console.error("[DOWNLOAD] Action diagnostics", { verb, matchingInvocations, candidateActions });
    throw error;
  });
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
    if (matches >= 16) return { x: x / matches / info.width, y: y / matches / info.height, matches };
  }
  assert.fail(`The visible Raster canvas did not show RGB ${target.join(", ")}`);
}

async function importPng(page: Page) {
  const diagnostic = process.env.RASTER_WORKFLOW_DIAGNOSTIC_COMPRESSED === "1";
  const width = Number(process.env.RASTER_WORKFLOW_IMPORT_SIZE ?? 32);
  assert(Number.isInteger(width) && width > 0 && width <= 512, "Choose an import size within the test canvas");
  const pixels = Buffer.alloc(width * width * 4);
  for (let y = 0; y < width; y++) {
    for (let x = 0; x < width; x++) {
      const color = bucketRegions && x >= 4 ? (x >= 8 && x < 16 ? [230, 215, 200, 255] : [32, 120, 80, 255]) : [23, 120, 80, 255];
      pixels.set(color, (y * width + x) * 4);
    }
  }
  const image = await sharp(pixels, { raw: { width, height: width, channels: 4 } }).png({ compressionLevel: diagnostic ? 9 : 0 }).toBuffer();
  const payload = `data:image/png;base64,${image.toString("base64")}`;
  if (diagnostic) {
    assert(payload.length < 65_536, "The compressed diagnostic must fit the previous command-wire limit");
    console.log("[DEBUG] Raster compressed diagnostic input", image.length);
  } else assert(importPayloadChunks(payload).length >= 1, "The file picker must produce an import payload");
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), action(page, "importPng")]);
  const started = performance.now();
  await chooser.setFiles({ name: "raster-workflow.png", mimeType: "image/png", buffer: image });
  await waitForImportedAsset(page, "", true, composite, Number(process.env.RASTER_WORKFLOW_IMPORT_TIMEOUT ?? 60_000));
  console.log("[STAGE] PNG import published", { width, encodedBytes: image.length, elapsedMs: Math.round(performance.now() - started) });
  return image;
}

async function importedAsset(page: Page) {
  const layers = await page.locator(composite).first().getAttribute("data-layers-json");
  const findImage = (items: Array<{ name: string; imageKey?: string; children?: any[] }>): string | undefined => {
    for (const item of items) {
      if (item.name === "Imported Image") return item.imageKey;
      const nested = item.children && findImage(item.children);
      if (nested) return nested;
    }
  };
  const key = findImage(JSON.parse(layers ?? "[]"));
  assert(key, "The rendered imported layer has no image asset");
  return key;
}

async function waitForImportedAsset(page: Page, key: string, changed = false, surfaceSelector = composite, timeout = process.env.RASTER_WORKFLOW_TRACE_TRANSPORT === "1" ? 120_000 : 60_000) {
  const witness = await page.waitForFunction(({ selector, expected, changed }) => {
    const layers = document.querySelector(selector)?.getAttribute("data-layers-json");
    const findImage = (items: Array<{ name: string; imageKey?: string; children?: any[] }>): string | undefined => {
      for (const item of items) {
        if (item.name === "Imported Image") return item.imageKey;
        const nested = item.children && findImage(item.children);
        if (nested) return nested;
      }
    };
    const imageKey = findImage(JSON.parse(layers ?? "[]"));
    return imageKey && (changed ? imageKey !== expected : imageKey === expected) ? imageKey : false;
  }, { selector: surfaceSelector, expected: key, changed }, { timeout });
  const imageKey = await witness.jsonValue();
  await witness.dispose();
  assert(imageKey, "The renderer did not publish the expected image asset");
  return imageKey;
}

async function artifactLayer(page: Page, name: string) {
  const row = page.getByRole("treeitem").filter({ has: page.getByRole("button", { name: name === "Group" ? /^Group(?: Group)?$/ : name, exact: name !== "Group" }), visible: true }).first();
  const panel = page.getByRole("tab", { name: "Artifact", exact: true })
    .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  if (!(await row.isVisible())) await panel.click();
  await row.waitFor({ state: "visible", timeout: 30_000 });
  return { row, panel };
}

async function stroke(page: Page, surface: Locator, point: { x: number; y: number }, previousAsset: string, surfaceSelector = composite) {
  const { row, panel } = await artifactLayer(page, "Imported Image");
  await row.click();
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ state: "visible", timeout: 30_000 });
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

const bucketRegions = process.env.RASTER_CHECK_BUCKET_REGIONS === "1";
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const downloadsPath = await mkdtemp(join(generated, "raster-browser-"));
let browser: Browser | undefined;
const browserDiagnostics: string[] = [];
const transportDiagnostics: string[] = [];
const errors: string[] = [];
async function recordBrowserDiagnostics(page: Page) {
  const flattenTrace = process.env.RASTER_TRACE_FLATTEN === "1";
  if (flattenTrace) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  page.on("response", response => { const url=decodeURIComponent(response.url()); if(url.includes("🔌️plugin-modules/🖨️raster/")) console.log("[NETWORK] Raster",response.status(),url); });
  const preview = new URL(address);
  const guestPackage = process.env.RASTER_TEST_GUEST_PACKAGE;
  if (guestPackage) {
    await page.route(url => url.origin === preview.origin &&
      /\/semio_hub_raster_component(?:\.js|\.core\d*\.wasm)$/.test(url.pathname), async route => {
      const file = new URL(route.request().url()).pathname.split("/").at(-1)!;
      await route.fulfill({ path: join(guestPackage, file), contentType: file.endsWith(".js") ? "text/javascript" : "application/wasm" });
      console.log("[GUEST] Served native build output", file);
    });
  }

  if (process.env.RASTER_CHECK_WHEEL_ZOOM === "1") {
    await page.route((url) => decodeURIComponent(url.pathname).endsWith("/🖌️Paint2dHost/🟦️.tsx"), async (route) => {
      const headers = { ...route.request().headers() };
      delete headers["if-none-match"];
      delete headers["if-modified-since"];
      const response = await route.fetch({ headers });
      const original = await response.text();
      const needle = "session.wheelScreen(point.x, point.y, event.deltaY);";
      if (original.split(needle).length !== 2) {
        console.log("[WHEEL PROBE] unmatched module", route.request().url(), response.status(), original.slice(0, 160));
        await route.fulfill({ response });
        return;
      }
      const instrumented = original.replace(needle, `const rasterWheelBefore = session.cameraJson();
      session.wheelScreen(point.x, point.y, event.deltaY);
      globalThis.__rasterWheelProbe = { before: JSON.parse(rasterWheelBefore), after: JSON.parse(session.cameraJson()), point, size: containerSize(), deltaY: event.deltaY };`);
      await route.fulfill({ response, body: instrumented });
    });
  }

  const surfacePackage = process.env.RASTER_TEST_SURFACE_PACKAGE;
  if (surfacePackage) {
    const responses = new Map([
      ["framework_surface.js", "text/javascript"],
      ["framework_surface_bg.wasm", "application/wasm"],
    ]);
    await page.route(url => url.origin === preview.origin && responses.has(url.pathname.split("/").at(-1) ?? ""), async route => {
      const file = new URL(route.request().url()).pathname.split("/").at(-1)!;
      await route.fulfill({ path: join(surfacePackage, file), contentType: responses.get(file)! });
      console.log("[SURFACE] Served native build output", file);
    });
  }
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
      if (flattenTrace && /raster bake|flattenLayers|actual allocation marker occupied/i.test(line)) console.log("[FLATTEN]", line.slice(0, 1000));
      if (/importPngFile|exportPng|file-open|segmented-download|typed command|command ingress|refused|invocation (failed|reply)|Raster drive/i.test(line)) {
        if (process.env.RASTER_WORKFLOW_TRACE_DRIVE === "1" && line.includes("Raster drive")) console.log("[DRIVE MS]", Math.round(performance.now()), line);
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
  browser = await chromium.launch({ headless: process.env.RASTER_BROWSER_HEADED !== "1", downloadsPath, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
  const options = { viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true };
  const page = await (await browser.newContext(options)).newPage();
  page.on("pageerror", error => errors.push(error.message));
  await recordBrowserDiagnostics(page);
  await boot(page);
  const example = page.getByRole("combobox", { name: "Example", exact: true });
  await example.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click({ force: true });
  await page.waitForFunction(selector => { const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]"); return layers.length === 1 && layers[0]?.name === "Background"; }, composite, { timeout: 90000 });
  const first = await importPng(page);
  const before = await png(page);
  const source = await sharp(first).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const expected = Buffer.alloc(before.info.width * before.info.height * 4);
  const left = Math.floor((before.info.width - source.info.width) / 2), top = Math.floor((before.info.height - source.info.height) / 2);
  for (let y = 0; y < source.info.height; y++) source.data.copy(expected, ((top + y) * before.info.width + left) * 4, y * source.info.width * 4, (y + 1) * source.info.width * 4);
  assert.deepEqual(before.data, expected, "First imported image must match independent PNG decoding");
  const pixels = Buffer.alloc(32 * 32 * 4);
  for (let i = 0; i < pixels.length; i += 4) pixels.set([190, 40, 90, 255], i);
  const second = await sharp(pixels, { raw: { width: 32, height: 32, channels: 4 } }).png().toBuffer();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), action(page, "importPng")]);
  await chooser.setFiles({ name: "second.png", mimeType: "image/png", buffer: second });
  await page.waitForFunction(selector => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").filter((layer: {name: string}) => layer.name === "Imported Image").length === 2, composite, { timeout: 90000 });
  const layers = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as Array<{id:string; name:string}>;
  const [background, lower, upper] = layers;
  assert(background && lower && upper);
  const secondDecoded = await sharp(second).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const expectedSecond = Buffer.alloc(expected.length);
  for (let y = 0; y < secondDecoded.info.height; y++) secondDecoded.data.copy(expectedSecond, ((top + y) * before.info.width + left) * 4, y * secondDecoded.info.width * 4, (y + 1) * secondDecoded.info.width * 4);
  assert(!expectedSecond.equals(expected), "The overlapping layers must have different opaque colors");
  assert.deepEqual((await png(page)).data, expectedSecond, "Top layer must match the independently decoded second import");
  const ids = (order: string[]) => page.waitForFunction(({selector, order}) => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]");
    return JSON.stringify(layers.map((layer: {id:string}) => layer.id)) === JSON.stringify(order);
  }, {selector: composite, order}, {timeout:30000});
  const artifact = await artifactLayer(page, "Imported Image");
  const row = (id: string) => page.getByRole("treeitem").and(page.locator('[id=' + JSON.stringify('panel:framework.panel.artifact/' + id) + ']'));
  const from = row(lower.id), target = row(upper.id);
  const box = await target.boundingBox(); assert(box);
  await from.hover();
  const handle = from.locator('[data-slot="drag-handle"]').first();
  await handle.waitFor({state:"visible", timeout:15000});
  await handle.dragTo(target, {targetPosition:{x:box.width / 2, y:box.height - 2}});
  await ids([background.id, upper.id, lower.id]);
  await artifact.panel.click();
  assert.deepEqual((await png(page)).data, expected, "Reordering must reveal the independently decoded lower image");
  await action(page, "undo"); await ids([background.id, lower.id, upper.id]);
  assert.deepEqual((await png(page)).data, expectedSecond, "Reorder undo must restore exact upper image pixels");
  await action(page, "redo"); await ids([background.id, upper.id, lower.id]);
  assert.deepEqual((await png(page)).data, expected, "Reorder redo must restore exact lower image pixels");
  const reopenedArtifact = await artifactLayer(page, "Imported Image");
  await row(lower.id).getByRole("button", {name:"Imported Image", exact:true}).click();
  await row(lower.id).and(page.getByRole("treeitem", {selected:true})).waitFor({timeout:30000});
  await reopenedArtifact.panel.click();
  const inspection = page.getByRole("button", {name:"Inspection", exact:true}).filter({visible:true}).first();
  await inspection.click();
  await page.getByRole("button", {name:"Delete Layer", exact:true}).filter({visible:true}).first().press("Enter");
  await ids([background.id, upper.id]);
  await page.getByRole("button", {name:"Inspection", exact:true, pressed:true}).click();
  assert.deepEqual((await png(page)).data, expectedSecond, "Deleting the top layer must reveal the second import exactly");
  await action(page, "undo"); await ids([background.id, upper.id, lower.id]);
  assert.deepEqual((await png(page)).data, expected, "Delete undo must restore exact image pixels");
  await action(page, "redo"); await ids([background.id, upper.id]);
  assert.deepEqual((await png(page)).data, expectedSecond, "Delete redo must restore exact image pixels");
  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
  assert(decodeDocumentArchiveBytes(archive.bytes));
  await page.context().close();
  const fresh = await (await browser.newContext(options)).newPage();
  fresh.on("pageerror", error => errors.push(error.message));
  await recordBrowserDiagnostics(fresh); await boot(fresh);
  const [picker] = await Promise.all([fresh.waitForEvent("filechooser"), action(fresh, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);
  await picker.setFiles({name:archive.name, mimeType:"application/octet-stream", buffer:archive.bytes});
  await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({state:"attached", timeout:90000});
  await fresh.waitForFunction(({selector, ids}) => JSON.stringify(JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").map((layer: {id:string}) => layer.id)) === JSON.stringify(ids), {selector:composite, ids:[background.id, upper.id]}, {timeout:90000});
  assert.deepEqual((await png(fresh)).data, expectedSecond, "Archive reopen must retain layer deletion and exact pixels");
  assert.deepEqual(errors, []);
  console.log("[STAGE] Layer reorder, deletion, exact independent PNG oracles, undo/redo and archive reopen passed");
} finally {
  await browser?.close();
  await rm(downloadsPath, { recursive: true, force: true });
  await rmdir(generated).catch(() => undefined);
}

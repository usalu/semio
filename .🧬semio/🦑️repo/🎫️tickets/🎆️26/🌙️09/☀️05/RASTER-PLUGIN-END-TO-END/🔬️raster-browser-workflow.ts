import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, rmdir } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Browser, type Download, type Locator, type Page } from "playwright";
import sharp from "sharp";
import { importPayloadChunks } from "@semio-tech/framework";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework-os";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";
import { dismissIntroduction, seatLocale, unfoldActionsRail } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";

const address = process.argv[2];
assert(address, "Pass the managed Raster React address");
const fileChooserTimeout = Number(process.env.RASTER_FILE_CHOOSER_TIMEOUT_MS ?? 30_000);
const composite = '[data-surface-id$=":raster-composite"]';
const navigator = '[data-view-mode="navigator"][data-layers-json]';

async function boot(page: Page) {
  const timeout = 180_000;
  const response = await page.goto(address, { waitUntil: "commit", timeout: 15_000 });
  console.log("[STAGE] navigation committed");
  assert(response?.ok(), "Raster preview did not return a successful response");
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout, polling: 100 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "Raster shell reported a startup error");
  console.log("[STAGE] shell ready");
  const dump = async (label: string) => console.log("[STATE]", label, JSON.stringify(await page.evaluate(() => ({ windows: Array.from(document.querySelectorAll("[data-window-id], [id*='window']")).slice(0, 40).map(e => ({ id: e.id, window: e.getAttribute("data-window-id") })), surfaces: Array.from(document.querySelectorAll("[data-surface-id]")).map(e => e.getAttribute("data-surface-id")), text: document.body.innerText.slice(0, 6000) }))));
  await dump("shell-ready");
  await dismissIntroduction(page);
  console.log("[STAGE] introduction dismissed; waiting for Composite and Navigator");
  await dump("locale-seated");
  const surfaces = [composite, navigator];
  try {
    await Promise.all(surfaces.map(selector => page.locator(selector).first().locator("canvas").first().waitFor({ state: "visible", timeout: 30_000 })));
  }
  catch (error) { await dump("canvas-timeout").catch(() => undefined); throw error; }
  const englishExample = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).first();
  if (!await englishExample.isVisible()) {
    const result = await seatLocale(page, "en");
    console.log("[STAGE] English locale selection", result);
  }
  await englishExample.waitFor({ state: "visible", timeout: 30_000 });
  console.log("[STAGE] English Example control visible");
  assert.deepEqual(archiveLoadFailures, [], "Raster editor archive load must retain the original caller's work authority");
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1") {
    await page.waitForFunction((selectors) => selectors.every(selector => {
      const assets = document.querySelector(selector)?.getAttribute("data-assets-json") ?? "{}";
      return Object.hasOwn(JSON.parse(assets), "semio-emblem");
    }), surfaces, { timeout, polling: 100 });
    await page.getByText(/^Image rendering failed:/).first().waitFor({ state: "hidden", timeout });
  }
}

async function action(page: Page, verb: string) {
  if (verb === "undo" || verb === "redo") {
    const history = page.getByText("History", { exact: true }).filter({ visible: true }).first();
    const label = page.getByText(verb === "undo" ? "Undo" : "Redo", { exact: true }).filter({ visible: true }).first();
    if (!(await label.isVisible()) && await history.isVisible()) await pressLabel(history);
    await pressLabel(label);
    return;
  }
  const selector = `[id="action.${verb}"]:visible`;
  const row = page.locator(selector).first();
  const transferActions: Readonly<Record<string, string>> = {
    importPng: "Import PNG",
    exportPng: "Downloads the visible image as PNG with transparency. Layers remain editable.",
    [IMPORT_ARTIFACT_DOCUMENT_ACTION_ID]: "Import Document…",
    [EXPORT_ARTIFACT_DOCUMENT_ACTION_ID]: "Export Document",
  };
  const directLabel = transferActions[verb];
  if (directLabel) {
    const label = page.getByText(directLabel, { exact: true }).filter({ visible: true }).first();
    if (!(await label.isVisible())) {
      const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
      if (!(await transfer.isVisible())) {
        const command = page.getByRole("button", { name: "Command", exact: true });
        if (await command.getAttribute("aria-pressed") !== "true") await command.press("Enter");
        await transfer.or(label).first().waitFor({ state: "visible", timeout: 15_000 });
      }
      if (!(await label.isVisible())) await pressLabel(transfer);
    }
    await pressLabel(label);
    return;
  }
  if (!(await row.isVisible())) await unfoldActionsRail(page);
  await row.waitFor({ state: "visible", timeout: 30_000 });
  const staged = (await row.textContent())?.trim().endsWith("…");
  await pressActionRow(row);
  if (staged) {
    const stage = page.locator(`[data-slot="window-action-pane"] [id$=".action.${verb}.execute"]:visible`).first();
    await stage.waitFor({ state: "visible", timeout: 8_000 });
    await pressActionRow(stage);
  }
}

async function pressLabel(label: Locator) {
  await label.waitFor({ state: "visible", timeout: 10_000 });
  const control = label.locator("xpath=ancestor-or-self::*[self::button or @role='button' or @role='treeitem'][1]");
  await control.press("Enter", { timeout: 10_000 });
}

async function pressActionRow(row: Locator) {
  const label = row.locator("button[data-slot=tree-label]").first();
  if (await label.count()) await label.press("Enter", { timeout: 20_000 });
  else await row.press("Enter", { timeout: 20_000 });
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

async function verifyExampleWindows(page: Page) {
  const fixture = new URL("../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🖼️semio-emblem.png", import.meta.url);
  const decoded = await sharp(await readFile(fixture)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert(decoded.info.width > 0 && decoded.info.height > 0);
  const palette = (data: Uint8Array) => {
    const result = new Set<string>();
    for (let i = 0; i < data.length; i += 4) {
      const r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
      if (data[i + 3]! > 240 && Math.max(r, g, b) - Math.min(r, g, b) > 40) result.add([r, g, b].map(v => Math.floor(v / 64)).join(":"));
    }
    return result;
  };
  const expected = palette(decoded.data);
  assert(expected.size >= 2, "Example fixture has insufficient colored pixels");
  const check = async (role: string, kinds: readonly string[], layerName: string) => {
    for (const kind of kinds) {
      const selector = `[data-surface-role=${JSON.stringify(role)}][data-surface-window-kind-id=${JSON.stringify(kind)}] [data-layers-json]`;
      const host = page.locator(selector).filter({ visible: true }).first();
      await page.waitForFunction(({ selector, name }) => {
        return Array.from(document.querySelectorAll(selector)).some(element => {
          if (!element.getClientRects().length) return false;
          const layers = JSON.parse(element.getAttribute("data-layers-json") ?? "[]") as { name?: string; imageKey?: string }[];
          const assets = JSON.parse(element.getAttribute("data-assets-json") ?? "{}") as Record<string, { width: number; height: number }>;
          return layers.some(layer => {
            const asset = layer.imageKey ? assets[layer.imageKey] : undefined;
            return layer.name === name && asset && asset.width > 0 && asset.height > 0;
          });
        });
      }, { selector, name: layerName }, { timeout: 90_000 });
      const canvas = host.locator("canvas").first();
      await canvas.waitFor({ state: "visible", timeout: 30_000 });
      const deadline = Date.now() + 30_000;
      let matched = false;
      while (Date.now() < deadline) {
        const pixels = await sharp(await canvas.screenshot({ animations: "disabled", timeout: 10_000 })).ensureAlpha().raw().toBuffer();
        if ([...palette(pixels)].filter(color => expected.has(color)).length >= 2) { matched = true; break; }
        await page.waitForTimeout(250);
      }
      assert(matched, `${role} ${kind} did not render the example fixture`);
    }
  };
  const example = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true });
  const fixtures = new Map([["Demo", "Backdrop"], ["Emblem Study", "Emblem"]]);
  const options = page.getByRole("listbox").getByRole("option");
  for (const [label, layerName] of fixtures) {
    await example.click();
    await options.first().waitFor({ state: "visible", timeout: 15_000 });
    assert.deepEqual((await options.allTextContents()).map(text => text.trim()).sort(),
      ["No example", ...fixtures.keys()].sort(), "The example picker must expose the full Raster example registry");
    await page.getByRole("listbox").getByRole("option", { name: label, exact: true }).click();
    await check("editor", ["raster-composite", "raster-navigator"], layerName);
    await page.locator('[id="playground.navbar.roles.viewer"]').press("Enter");
    await check("viewer", ["framework.window.image", "raster-view-navigator"], layerName);
    await page.locator('[id="playground.navbar.roles.editor"]').press("Enter");
    await check("editor", ["raster-composite", "raster-navigator"], layerName);
    console.log("[STAGE] React example content verified in editor and viewer", label);
  }
  await example.click();
  await page.getByRole("listbox").getByRole("option", { name: "Demo", exact: true }).click();
  await check("editor", ["raster-composite", "raster-navigator"], "Backdrop");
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
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: fileChooserTimeout }), action(page, "importPng")]);
  await chooser.setFiles({ name: "raster-workflow.png", mimeType: "image/png", buffer: image });
  await waitForImportedAsset(page, "", true);
  return image;
}

async function importedAsset(page: Page) {
  const layers = await page.locator(composite).first().getAttribute("data-layers-json");
  const key = (JSON.parse(layers ?? "[]") as Array<{ imageKey?: string }>).find((layer) => layer.imageKey)?.imageKey;
  assert(key, "The rendered imported layer has no image asset");
  return key;
}

async function waitForImportedAsset(page: Page, key: string, changed = false, surfaceSelector = composite) {
  const witness = await page.waitForFunction(({ selector, expected, changed }) => {
    const layers = document.querySelector(selector)?.getAttribute("data-layers-json");
    return (JSON.parse(layers ?? "[]") as Array<{ imageKey?: string }>)
      .find(layer => layer.imageKey && (changed ? layer.imageKey !== expected : layer.imageKey === expected))?.imageKey ?? false;
  }, { selector: surfaceSelector, expected: key, changed }, { polling: 100, timeout: process.env.RASTER_WORKFLOW_TRACE_TRANSPORT === "1" ? 120_000 : 60_000 });
  const imageKey = await witness.jsonValue();
  await witness.dispose();
  assert(imageKey, "The renderer did not publish the expected image asset");
  return imageKey;
}

async function artifactLayer(page: Page, name: string) {
  const row = page.getByRole("treeitem").filter({ has: page.getByText(name, { exact: true }), visible: true }).first();
  const panel = page.getByRole("tab", { name: "Artifact", exact: true })
    .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  if (!(await row.isVisible())) await panel.press("Enter");
  await row.waitFor({ state: "visible", timeout: 30_000 });
  return { row, panel };
}

async function stroke(page: Page, surface: Locator, point: { x: number; y: number }, previousAsset: string, surfaceSelector = composite) {
  const layers = JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as Array<{ name: string; imageKey?: string }>;
  const name = layers.find(layer => layer.imageKey === previousAsset)?.name;
  assert(name, "The imported image must have an editable layer in the current document");
  const { row, panel } = await artifactLayer(page, name);
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ state: "visible", timeout: 30_000 });
  await panel.press("Enter");
  const editor = surface.getByRole("application", { name: "Image editor" });
  await editor.focus();
  if (await surface.getAttribute("data-scene-utility") !== "paintBrush") await page.keyboard.press("b");
  await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({ state: "visible", timeout: 30_000 });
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
    waitForImportedAsset(page, previousAsset, true, surfaceSelector).then((key) => {
      if (process.env.RASTER_WORKFLOW_TRACE_BRUSH === "1") console.log("[DIAG-BRUSH] Published asset", key);
      return { key, milliseconds: performance.now() - releaseStarted };
    }),
    surface.getByRole("status").filter({ hasText: /^Edit applied$/ }).waitFor({ timeout: 30_000 }),
  ]);
  console.log(`[STAGE] Stroke release to published image asset: ${Math.round(asset.milliseconds)} ms`);
  return asset.key;
}

const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const downloadsPath = await mkdtemp(join(generated, "raster-browser-"));
let browser: Browser | undefined;
const browserDiagnostics: string[] = [];
const transportDiagnostics: string[] = [];
const errors: string[] = [];
const archiveLoadFailures: string[] = [];
const layerTrace: Array<{action:string;args?:Record<string,unknown>}> = [];
async function recordBrowserDiagnostics(page: Page) {
  if(process.env.RASTER_TRACE_LAYER_TARGET === "1") {
    await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"),async route=>{
      const response=await route.fetch();let body=await response.text();
      const anchor="const undeclared = undeclaredInteractionFaultV1(targetSession.app, action.action, action.args);";
      assert(body.includes(anchor),"program dispatch trace anchor changed");
      body=body.replace(anchor,'console.warn("[LAYER TRACE] action", JSON.stringify({action:action.action,args:action.args,controllerId:action.controllerId,provenance:action.provenance,commandAddress:action.commandAddress})); '+anchor);
      await route.fulfill({response,body});
    });
    await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🖌️Paint2dHost/🟦️.tsx"),async route=>{
      const response=await route.fetch();let body=await response.text();
      const anchor="session.syncInteraction(scene.selectionJson, scene.hoveredId ?? null);";
      if(!body.includes(anchor)){console.log("[TRACE ANCHOR]",body.match(/.{0,80}syncInteraction.{0,180}/g)?.slice(0,4));await route.fulfill({response,body});return;}
      body=body.replace(anchor,'console.warn("[LAYER TRACE] scene", scene.selectionJson); '+anchor);
      await route.fulfill({response,body});
    });
  }
  await page.addInitScript(() => {
    const NativeWorker = globalThis.Worker;
    globalThis.Worker = class extends NativeWorker {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        let last = "";
        let lastTurn = "";
        this.addEventListener("message", event => {
          const data = event.data;
          if (data?.kind === "result" && data.ok === false) { console.warn("[DIAG-WORKER]", String(url), "failure", String(data.error ?? "").slice(0, 1000), JSON.stringify(data.fault ?? null).slice(0, 1000)); return; }
          if (data?.kind === "result" && data.timings?.status) {
            const surfaces = data.value?.uiPatches?.map((patch: { surface?: { surface?: string } }) => patch.surface?.surface);
            const label = JSON.stringify({ status: data.timings.status, surfaces, effects: data.value?.effects?.length, driveStopped: data.timings.driveStopped });
            if (label !== lastTurn) console.warn("[DIAG-TURN]", label);
            lastTurn = label;
          }
          if (data?.kind === "event" && /^documentArchive/.test(data.event?.kind ?? "")) console.warn("[DIAG-DOCUMENT]", data.event.kind, data.documentId);
          if (data?.kind === "artifact-bootstrap-failed") console.warn("[DIAG-DOCUMENT]", data.kind, data.code, data.message);
          if (data?.kind !== "heartbeat" && data?.kind !== "core-module") return;
          const phase = String(data.phase ?? "");
          const label = `${data.kind} ${phase}`;
          if (data.kind === "heartbeat" && label === last) return;
          last = label;
          console.warn("[DIAG-WORKER]", String(url), label);
        });
      }
    };
  });
  if (process.env.RASTER_WORKFLOW_TRACE_ARCHIVE === "1") {
    await page.addInitScript(() => {
      const observed = new Set(["patch.install", "patch.paint", "refresh.guest", "refresh.turn", "refresh.project", "refresh.apply", "surface.paint"]);
      new PerformanceObserver(entries => {
        for (const entry of entries.getEntries() as PerformanceMeasure[]) {
          if (entry.name.startsWith("semio.hop.") && observed.has(entry.name.slice("semio.hop.".length))) {
            console.warn("[DIAG-UI]", entry.name, Math.round(entry.duration), JSON.stringify(entry.detail));
          }
        }
      }).observe({ type: "measure", buffered: true });
    });
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🧾️app-channel/🧳️archive-transfer/🟦️.ts"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const progress = "progress?.(answer.status);";
      const finish = 'if (step.outcome.kind === "ready") return { completed };';
      assert(body.includes(progress) && body.includes(finish), "The live archive status trace anchors changed");
      await route.fulfill({ response, body: body
        .replace("let completed = 0;", 'let completed = 0; let lastArchiveTrace = "";')
        .replace(progress, `const trace = JSON.stringify([label, answer.status.state, String(answer.status.completed), String(answer.status.total)]);
          if (trace !== lastArchiveTrace) console.warn("[DIAG-ARCHIVE] status", trace);
          lastArchiveTrace = trace;
          ${progress}`)
        .replace(finish, 'if (step.outcome.kind === "ready") { console.warn("[DIAG-ARCHIVE] acknowledged", label, String(completed)); return { completed }; }') });
    });
  }
  if (process.env.RASTER_WORKFLOW_TRACE_BRUSH === "1") {
    await page.addInitScript(() => {
      for (const type of ["pointerdown", "pointerup", "pointercancel"]) {
        document.addEventListener(type, event => {
          const element = event.target as Element | null;
          const surface = element?.closest('[data-surface-id$=":raster-composite"]');
          if (!surface) return;
          setTimeout(() => console.warn("[DIAG-BRUSH]", type, JSON.stringify({
            utility: surface.getAttribute("data-scene-utility"),
            reader: surface.getAttribute("data-utility-reader"),
            readerSurface: surface.getAttribute("data-utility-context-surface"),
            gate: surface.getAttribute("data-utility-input"),
            status: Array.from(surface.querySelectorAll('[role="status"],[role="alert"]'), row => row.textContent),
            layers: surface.getAttribute("data-layers-json"),
            prevented: event.defaultPrevented,
          })), 0);
        }, true);
      }
    });
  }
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
      if(line.startsWith("[LAYER TRACE] action ")){try{layerTrace.push(JSON.parse(line.slice("[LAYER TRACE] action ".length)));}catch{}}
      console.log("[BROWSER]", line.slice(0, 1000));
      if (line.includes("shell.documentTransfer.load-failed")) archiveLoadFailures.push(line);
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
  const launch = () => chromium.launch({ headless: process.env.RASTER_BROWSER_HEADED !== "1", downloadsPath, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
  browser = await launch();
  const options = { viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true };
  const page = await (await browser.newContext(options)).newPage();
  page.on("pageerror", (error) => { errors.push(error.message); console.log("[PAGEERROR]", error.message); });
  await recordBrowserDiagnostics(page);
  await boot(page);
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1" && process.env.RASTER_WORKFLOW_PROBE_IMPORT !== "1") await verifyExampleWindows(page);
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1" && process.env.RASTER_WORKFLOW_PROBE_IMPORT !== "1") {
    const selectionFixture = new URL("../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🖱️selection/🔣️.json", import.meta.url);
    const {demoOpenLayerId} = JSON.parse(await readFile(selectionFixture, "utf8"));
    const layers = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as Array<{ id: string; name: string }>;
    const expected = layers.find(layer => layer.id === demoOpenLayerId);
    assert(expected, "The initial layer must exist in the rendered document");
    const { row, panel } = await artifactLayer(page, expected.name);
    await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ state: "visible", timeout: 30_000 });
    console.log("[STAGE] Demo layer selection verified", expected.id);
    await panel.press("Enter");
  }
  const canvasWitness = await page.locator(composite).first().evaluate((element) => {
    const assets = JSON.parse(element.getAttribute("data-assets-json") ?? "{}");
    const layers = JSON.parse(element.getAttribute("data-layers-json") ?? "[]");
    return { assetKeys: Object.keys(assets), layers: Array.isArray(layers)
      ? layers.map(({ name, imageKey }: { name: string; imageKey?: string }) => ({ name, imageKey }))
      : Object.keys(layers) };
  });
  console.log("[DEBUG] Raster initial compositor", canvasWitness);
  const example = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true });
  console.log("[STAGE] selecting No example");
  await example.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click({force:true});
  await page.waitForFunction(selector => ((layers) => layers.length === 1 && layers[0]?.name === "Background")(JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]")), composite, { polling: 100, timeout: 90_000 });
  console.log("[STAGE] empty example applied; importing PNG");
  const sourcePng = await importPng(page);
  const originalAsset = await importedAsset(page);
  await waitForImportedAsset(page, originalAsset, false, navigator);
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
  if (process.env.RASTER_CHECK_MASK_POINTER === "1") {
    const editor = surface.getByRole("application", {name:"Image editor"});
    const layer = await artifactLayer(page, "Imported Image");
    await layer.row.press("Enter");
    await layer.row.and(page.getByRole("treeitem", {selected:true})).waitFor({timeout:30000});
    await layer.panel.press("Enter");
    await editor.focus();
    await editor.press("m");
    await surface.and(page.locator('[data-scene-utility="selectMarquee"]:not([data-tool-transition])')).waitFor({timeout:30000});
    await editor.press("ControlOrMeta+a");
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:90000});
    await page.waitForFunction(selector=>{const c=document.querySelector<HTMLCanvasElement>(selector+' canvas[aria-hidden="true"]');const d=c?.getContext("2d")?.getImageData(0,0,c.width,c.height).data;if(!d)return false;for(let i=0;i<d.length;i+=4)if(d[i+3]!>=180&&d[i]!>245&&d[i+1]!>245&&d[i+2]!>245)return true;return false;},composite,{timeout:30000});
    console.log("[MASK CONTROL] select-all contour published");
    const inspection=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();
    if(await inspection.getAttribute("aria-pressed")!=="true")await inspection.click();
    const createMask=page.getByText("Mask From Selection",{exact:true}).filter({visible:true}).first();
    console.log("[MASK CONTROL]",await createMask.evaluate(e=>({outer:e.outerHTML,parent:e.parentElement?.outerHTML.slice(0,2000)})));
    await pressLabel(createMask);
    console.log("[MASK CONTROL] activated");
    const maskKey=async()=>surface.evaluate(element=>JSON.parse(element.getAttribute("data-layers-json")??"[]").find((item:{name:string})=>item.name==="Imported Image")?.mask?.imageKey as string|undefined);
    const waitMask=async(previous:string|null)=>{await page.waitForFunction(({selector,previous})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((item:{name:string;mask?:{imageKey?:string}})=>item.name==="Imported Image"&&item.mask?.imageKey&&item.mask.imageKey!==previous),{selector:composite,previous},{timeout:90000});return (await maskKey())!;};
    const initial=await waitMask(null);
    if(await inspection.getAttribute("aria-pressed")==="true")await inspection.click();
    assert((await png(page)).data.equals(before.data),"An opaque selection mask must preserve exported pixels");
    await editor.focus();await editor.press("ControlOrMeta+d");
    await editor.press("b");
    await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({timeout:30000});
    const rail=page.getByRole("button",{name:"Tool",exact:true}).filter({visible:true}).first();
    if(await rail.getAttribute("aria-pressed")!=="true")await rail.click();
    const target=page.getByRole("combobox",{name:"Edit target",exact:true}).filter({visible:true}).first();
    await target.click();await page.getByRole("option",{name:"Mask",exact:true}).click();
    await target.and(page.locator('[data-published-value="mask"]')).waitFor({timeout:30000});
    const value=page.getByRole("slider",{name:"Mask value",exact:true}).filter({visible:true}).first();
    await value.press("Home");await value.and(page.locator('[aria-valuenow="0"]')).waitFor({timeout:30000});
    await rail.click();await editor.focus();await editor.press("i");
    await surface.and(page.locator('[data-scene-utility="sampleColor"]:not([data-tool-transition])')).waitFor({timeout:30000});
    const box=await surface.locator("canvas").first().boundingBox();assert(box);
    const click=()=>page.mouse.click(box.x+box.width*0.5,box.y+box.height*0.485);
    await click();await editor.press("b");
    await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({timeout:30000});
    if(await rail.getAttribute("aria-pressed")!=="true")await rail.click();
    await value.and(page.locator('[aria-valuenow="255"]')).waitFor({timeout:30000});
    await value.press("Home");await value.and(page.locator('[aria-valuenow="0"]')).waitFor({timeout:30000});
    await rail.click();await editor.focus();await editor.press("w");
    await surface.and(page.locator('[data-scene-utility="selectWand"]:not([data-tool-transition])')).waitFor({timeout:30000});
    await click();
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:90000});
    await editor.press("g");
    await surface.and(page.locator('[data-scene-utility="paintBucket"]:not([data-tool-transition])')).waitFor({timeout:30000});
    await click();
    const filled=await waitMask(initial);
    assert((await png(page)).data.equals(Buffer.alloc(before.data.length)),"Mask Bucket must hide the whole selected image");
    await action(page,"undo");
    await page.waitForFunction(({selector,initial})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((item:{name:string;mask?:{imageKey?:string}})=>item.name==="Imported Image"&&item.mask?.imageKey===initial),{selector:composite,initial},{timeout:90000});
    assert((await png(page)).data.equals(before.data),"Undo Mask Bucket must restore exact source pixels");
    await action(page,"redo");await waitMask(initial);
    assert((await png(page)).data.equals(Buffer.alloc(before.data.length)),"Redo Mask Bucket must hide the image again");
    console.log("[MASK POINTER] Sample Color 255, Wand, Bucket, exact pixels, Undo and Redo passed",{initial,filled});
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
  if(process.env.RASTER_CHECK_INVERT_FILTER === "1") {
    const importedLayerId=JSON.parse(await surface.getAttribute("data-layers-json")??"[]").find((item:{name:string})=>item.name==="Imported Image")?.id as string;assert(importedLayerId);
    if(process.env.RASTER_TRACE_LAYER_TARGET==="1")await page.evaluate(()=>{(globalThis as any).__rasterInspectorPending=false;new MutationObserver(()=>{if([...document.querySelectorAll('[role="status"]')].some(e=>e.textContent?.includes("Updating selection")))(globalThis as any).__rasterInspectorPending=true;}).observe(document.body,{subtree:true,childList:true,attributes:true,characterData:true});});
    const layer=await artifactLayer(page,"Imported Image");await layer.row.press("Enter");
    await layer.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});await layer.panel.press("Enter");
    const inspection=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();
    if(await inspection.getAttribute("aria-pressed")!=="true")await inspection.click();
    const inspectorName=page.getByRole("textbox",{name:"Name",exact:true}).filter({visible:true}).first();
    await inspectorName.waitFor({timeout:30000});if(process.env.RASTER_TRACE_LAYER_TARGET!=="1")await page.waitForFunction((e:HTMLInputElement)=>e.value==="Imported Image",await inspectorName.elementHandle(),{timeout:30000});
    const initialInspector=await inspectorName.inputValue();console.log("[FILTER] selected Inspector name",initialInspector);
    const invert=page.getByText("Invert Pixels",{exact:true}).filter({visible:true}).first();await pressLabel(invert);
    if(process.env.RASTER_TRACE_LAYER_TARGET==="1") {
      if(initialInspector!=="Imported Image"){
        const immediate=JSON.parse(await surface.getAttribute("data-layers-json")??"[]") as Array<{name:string;imageKey?:string|null}>;
        assert.equal(immediate.find(item=>item.name==="Background")?.imageKey??null,null,"Stale Inspector action changed the Background");
        assert.equal(immediate.find(item=>item.name==="Imported Image")?.imageKey,originalAsset,"Stale Inspector action changed the selected image");
        assert(!layerTrace.some(item=>item.action==="applyFilter"),"A stale Inspector action reached the command route");
        console.log("[FILTER] stale target left both layers unchanged; pending observed",await page.evaluate(()=>(globalThis as any).__rasterInspectorPending));
      }
      await page.waitForFunction((e:HTMLInputElement)=>e.value==="Imported Image",await inspectorName.elementHandle(),{timeout:30000});
      if(!layerTrace.some(item=>item.action==="applyFilter")) {console.log("[FILTER] stale Inspector action was blocked; retrying after refreshed target");await pressLabel(invert);}
    }
    const changed=await waitForImportedAsset(page,originalAsset,true);
    if(await inspection.getAttribute("aria-pressed")==="true")await inspection.click();
    const expectedInvert=Buffer.from(before.data);
    for(let y=0;y<source.info.height;y++)for(let x=0;x<source.info.width;x++){const i=((top+y)*before.info.width+left+x)*4;for(let c=0;c<3;c++)expectedInvert[i+c]=255-expectedInvert[i+c]!;}
    assert((await png(page)).data.equals(expectedInvert),"Invert must match the independent full-frame pixel oracle");
    await action(page,"undo");await waitForImportedAsset(page,originalAsset);assert((await png(page)).data.equals(before.data),"Undo Invert must restore exact source pixels");
    await action(page,"redo");await waitForImportedAsset(page,changed);assert((await png(page)).data.equals(expectedInvert),"Redo Invert must restore exact inverted pixels");
    if(process.env.RASTER_TRACE_LAYER_TARGET==="1"){const actions=layerTrace.filter(item=>item.action==="applyFilter");assert(actions.length>0&&actions.every(item=>item.args?.layerId===importedLayerId),"Inspector dispatched a stale layer target");console.log("[FILTER] exact action targets",JSON.stringify(actions));}
    console.log("[FILTER] Invert exact pixels, Undo and Redo passed");await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
  const importedPoint = { x: 0.5, y: 0.485 };
  if (process.env.RASTER_CHECK_POINTER_TOOLS === "1") {
    const editor = surface.getByRole("application", { name: "Image editor" });
    const selected = await artifactLayer(page, "Imported Image");
    await selected.row.press("Enter");
    await selected.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30_000 });
    await selected.panel.press("Enter");
    await editor.focus();
    await editor.press("i");
    await surface.and(page.locator('[data-scene-utility="sampleColor"]:not([data-tool-transition])')).waitFor({ timeout: 30_000 });
    const box = await surface.locator("canvas").first().boundingBox();
    assert(box, "Raster canvas is not visible");
    await page.mouse.click(box.x + box.width * importedPoint.x, box.y + box.height * importedPoint.y);
    await editor.press("b");
    await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({ timeout: 30_000 });
    const tool = page.getByRole("button", { name: "Tool", exact: true }).filter({ visible: true }).first();
    if (await tool.getAttribute("aria-pressed") !== "true") await tool.click();
    const foreground = page.getByRole("combobox", { name: "Foreground", exact: true }).filter({ visible: true }).first();
    await foreground.and(page.locator('[data-published-value="#177850"]')).waitFor({ timeout: 30_000 });
    await foreground.click();
    await page.getByRole("option", { name: "#2878dc", exact: true }).click();
    await foreground.and(page.locator('[data-published-value="#2878dc"]')).waitFor({ timeout: 30_000 });
    await tool.click();
    assert((await png(page)).data.equals(before.data), "Sampling must not alter exported pixels");
    console.log("[POINTER TOOLS] Sample Color published the independently known source color #177850");
  }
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

  if (process.env.RASTER_CHECK_POINTER_TOOLS === "1") {
    const editor = surface.getByRole("application", { name: "Image editor" });
    await editor.focus();
    await editor.press("e");
    await surface.and(page.locator('[data-scene-utility="paintEraser"]:not([data-tool-transition])')).waitFor({ timeout: 30_000 });
    const tool = page.getByRole("button", { name: "Tool", exact: true }).filter({ visible: true }).first();
    if (await tool.getAttribute("aria-pressed") !== "true") await tool.click();
    const size = page.getByRole("slider", { name: "Size", exact: true }).filter({ visible: true }).first();
    const maximum = await size.getAttribute("aria-valuemax");
    assert(maximum && Number(maximum) / 2 > Math.hypot(source.info.width / 2, source.info.height / 2));
    await size.press("End");
    await size.and(page.locator('[aria-valuenow="' + maximum + '"]')).waitFor({ timeout: 30_000 });
    const hardness = page.getByRole("slider", { name: "Hardness", exact: true }).filter({ visible: true }).first();
    await hardness.press("End");
    await hardness.and(page.locator('[aria-valuenow="1"]')).waitFor({ timeout: 30_000 });
    await tool.click();
    const box = await surface.locator("canvas").first().boundingBox();
    assert(box, "Raster canvas is not visible");
    await page.mouse.click(box.x + box.width * importedPoint.x, box.y + box.height * importedPoint.y);
    const erasedAsset = await waitForImportedAsset(page, paintedAsset, true);
    assert((await png(page)).data.equals(Buffer.alloc(before.data.length)), "Pointer Eraser must clear the exact imported layer");
    await action(page, "undo");
    await waitForImportedAsset(page, paintedAsset);
    assert((await png(page)).data.equals(edited.data), "Undo Eraser must restore the exact edited pixels");
    await action(page, "redo");
    await waitForImportedAsset(page, erasedAsset);
    assert((await png(page)).data.equals(Buffer.alloc(before.data.length)), "Redo Eraser must restore the exact cleared pixels");
    await action(page, "undo");
    await waitForImportedAsset(page, paintedAsset);
    assert((await png(page)).data.equals(edited.data), "Undo must restore the image before archive export");
    console.log("[POINTER TOOLS] exact Eraser, undo and redo passed");
  }

  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
  assert.match(archive.name, /\.semio-archive$/);
  assert(decodeDocumentArchiveBytes(archive.bytes));
  assert.equal(await page.getByText("WebGPU did not initialize", { exact: true }).count(), 0);
  await browser.close();
  browser = await launch();
  const fresh = await (await browser.newContext(options)).newPage();
  fresh.on("pageerror", (error) => errors.push(error.message));
  await recordBrowserDiagnostics(fresh);
  await boot(fresh);
  const editorWindow = '[data-surface-window-kind-id="raster-composite"][data-surface-session-instance-id]';
  const originalInstance = await fresh.locator(editorWindow).first().getAttribute("data-surface-session-instance-id");
  assert(originalInstance, "The fresh Demo window must belong to a real Editor instance");
  const [chooser] = await Promise.all([fresh.waitForEvent("filechooser", { timeout: fileChooserTimeout }), action(fresh, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);
  await chooser.setFiles({ name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
  const reopenedSelector = `${editorWindow}:not([data-surface-session-instance-id=${JSON.stringify(originalInstance)}]) ${composite}`;
  const reopenedSurface = fresh.locator(reopenedSelector);
  const discardDemo = fresh.getByRole("alertdialog", { name: "Unsaved changes", exact: true })
    .getByRole("button", { name: "Close and discard", exact: true });
  await reopenedSurface.or(discardDemo).first().waitFor({ state: "visible", timeout: 150_000 });
  if (await discardDemo.isVisible()) await discardDemo.press("Enter");
  await reopenedSurface.waitFor({ state: "visible", timeout: 90_000 });
  await waitForImportedAsset(fresh, paintedAsset, false, reopenedSelector);
  assert.deepEqual((await png(fresh)).data, edited.data, "Opening the editable archive did not restore the edited image");
  const reopenedPoint = { x: 0.5, y: 0.515 };
  await stroke(fresh, reopenedSurface, reopenedPoint, paintedAsset, reopenedSelector);
  assert(!(await png(fresh)).data.equals(edited.data), "Pixels in the reopened archive are not editable");
  assert.equal(await fresh.getByText("WebGPU did not initialize", { exact: true }).count(), 0);
  assert.deepEqual(errors, []);
  console.log("[DEBUG] Raster browser verified PNG import, paint, undo, redo, editable archive reopen and PNG pixel equality");
} catch (error) {
  console.error("[FAILURE]", error);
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
    console.error("[DEBUG] Raster semantic state", JSON.stringify(await page.locator(composite).evaluateAll(items=>items.map(item=>({layers:JSON.parse(item.getAttribute("data-layers-json") ?? "[]"),assetKeys:Object.keys(JSON.parse(item.getAttribute("data-assets-json") ?? "{}"))}))).catch(()=>[])), (await page.locator("body").innerText().catch(()=>"")).slice(0,12000));
    console.error("[DEBUG] Raster browser failure", { status: status.map((value) => value.trim().slice(0, 300)), notices, inputs, invocations, transportDiagnostics, errors, browserDiagnostics });
    await page.screenshot({path:join(generated,"raster-mixed-failure.png"),fullPage:true,timeout:4_000}).catch(()=>undefined);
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

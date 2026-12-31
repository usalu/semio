import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import expectations from "./bim-browser-expectations.json" with { type: "json" };
import scheduleRows from "./bim-schedule-rows.json" with { type: "json" };
import { houseFormatMode, viewerOnlyMode, wasmTierOptionsV1 } from "./bim-smoke-mode.mjs";
import { checkViewerAfterExportV1, openBcfExportV1, openPdfExportV1 } from "./bim-export-navigation.mjs";
import { guestConsoleModeV1, guestConsolePrefixV1 } from "./bim-console-sample.mjs";
import { waitForGbxmlResultV1, watchGbxmlActorTerminalV1 } from "./bim-gbxml-guard.mjs";
import { staticAutosaveDocumentV1, staticDocumentKeysV1 } from "./bim-static-archive-probe.mjs";
import { browserReceiptUrlV1 } from "./bim-site-route.mjs";
import { browserCoreNamesV1, browserResourcePathsV1, requireBrowserResourcesV1 } from "./bim-browser-routes.mjs";
import { loadDocumentArchiveDecoderV1 } from "./bim-archive-source.mjs";

const viewerOnly = viewerOnlyMode(process.env);
const workspace = process.cwd();
const decodeDocumentArchiveBytes = await loadDocumentArchiveDecoderV1(process.env.BIM_SOURCE_ROOT ?? workspace);
const load = (path: string) => import(pathToFileURL(resolve(process.env.BIM_SOURCE_ROOT ?? workspace, path)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(workspace);
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const home = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:6302";
const example = process.env.BIM_SMOKE_EXAMPLE ?? "house";
assert.ok(example === "house" || example === "demo" || example === "office", "BIM_SMOKE_EXAMPLE must be house, demo or office");
const expected = expectations[example];
const houseFormat = houseFormatMode(process.env, example);
const editDemo = process.env.BIM_SMOKE_EDIT_DEMO === "1";
const archiveDemo = process.env.BIM_SMOKE_ARCHIVE === "1";
assert.ok(!editDemo || example === "demo", "The mutation smoke uses Demo House");
assert.ok(!archiveDemo || editDemo, "The archive smoke requires the Demo House mutation");
const expectedExport = editDemo ? expectations.demoEdited : expected;
const componentSha256 = process.env.BIM_SMOKE_COMPONENT_SHA256;
const guestConsoleSample = guestConsoleModeV1(process.env, example, houseFormat, viewerOnly);
const receiptUrl = browserReceiptUrlV1(home, process.env.BIM_MODULE_ROUTE);
const browserPaths = browserResourcePathsV1(process.env.BIM_MODULE_ROUTE);
const output = process.env.BIM_SMOKE_OUTPUT_DIR ?? join(import.meta.dirname, "🗑️generated");
await mkdir(output, { recursive: true });
const browser = await launchBrowserV1(wasmTierOptionsV1(browserLaunchOptionsV1(), process.env, example, houseFormat, viewerOnly));
const errors: string[] = [];
const responses = new Map<string, number>();
const trace = process.env.BIM_SMOKE_TRACE === "1";
const actorTrace = process.env.BIM_SMOKE_ACTOR_RING === "1";
const replay = process.env.BIM_SMOKE_REPLAY === "1" || (actorTrace && process.env.BIM_SMOKE_REPLAY !== "0");
const replayLines: string[] = [];
let replayBytes = 0, replayOverflow = false;
let replayPublication: { receipt: unknown; bridgeSha256: string } | undefined;
const refreshTrial = process.env.BIM_SMOKE_REFRESH_TRIAL;
const traceLines: string[] = [];
const actorLines: string[] = [];
let lastActorSample = 0;
let exampleSelectionProbe: { readonly events: readonly unknown[]; readonly overflow: boolean } | undefined;
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 }, acceptDownloads: true, locale: "en-US" });
  let verifyScenePagingTrial: (() => void) | undefined;
  if (process.env.BIM_SMOKE_SCENE_PAGING_TRIAL === "1") {
    assert.ok(process.env.BIM_SOURCE_ROOT && componentSha256, "The scene paging trial requires a pinned source root and component");
    const { installScenePagingTrialV1 } = await import("./bim-scene-paging-trial.mjs");
    verifyScenePagingTrial = await installScenePagingTrialV1(page, home, process.env.BIM_SOURCE_ROOT);
  }
  let verifyFolderWriteTrial: (() => void) | undefined;
  if (process.env.BIM_SMOKE_FOLDER_WRITE_TRIAL === "1") {
    assert.ok(process.env.BIM_SOURCE_ROOT && componentSha256, "The folder write trial requires a pinned source root and component");
    const { installFolderWriteTrialV1 } = await import("./bim-folder-write-trial.mjs");
    verifyFolderWriteTrial = await installFolderWriteTrialV1(page, home, process.env.BIM_SOURCE_ROOT);
  }
  if (process.env.BIM_SMOKE_EXAMPLE_PROBE === "1") {
    const { installExampleSelectionProbe } = await import("./bim-example-selection-probe.mjs");
    exampleSelectionProbe = await installExampleSelectionProbe(page);
  }
  if (refreshTrial === "drain-first") {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const site = "settleYieldsToQueuedCommandV1(ingressOwed, commandIngressQueuedV1(actorId))";
      assert.equal(body.split(site).length, 2, "The served settle does not match the refresh trial");
      const instrumented = body.replace(site, `((() => {
        const queued = commandIngressQueuedV1(actorId);
        if (queued > 0) console.debug("[BIM refresh trial]", queued, outstanding(), owed());
        return !outstanding() && ${site};
      })())`);
      await route.fulfill({ response, body: instrumented });
    });
  }
  if (refreshTrial === "carry") {
    const source = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts").text();
    const start = "function createRefreshUi(";
    const end = "export function createExtensionCompletionCapture(";
    const live = source.slice(source.indexOf(start), source.lastIndexOf("/**", source.indexOf(end)));
    assert.ok(live.includes("exhausted surface refresh handoffs"), "The live source must contain the refresh repair");
    const implementation = new Bun.Transpiler({ loader: "ts" }).transformSync(live);
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🧩️module-loader/🟦️.ts"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const begin = body.indexOf(start);
      const finish = body.indexOf(end);
      assert.ok(begin >= 0 && finish > begin, "The served phase does not match the refresh trial");
      const imports = body.slice(0, begin).replace("import { settlePluginTurn }", "import { settlePluginTurn, effectsRequestOperationProgressV1, PLUGIN_UI_CONTINUATION_LIMIT }")
        .replace("retainedSurfaceId, shellFrameBytes }", "retainedSurfaceId, shellFrameBytes, wirePatchSurfaceId }");
      assert.ok(imports.includes("wirePatchSurfaceId") && imports.includes("effectsRequestOperationProgressV1"), "The refresh trial imports were not bound");
      await route.fulfill({ response, body: imports + implementation + "\n" + body.slice(finish) });
    });
  }
  const guestDiagnostics = process.env.BIM_SMOKE_GUEST_DIAGNOSTICS;
  assert.ok(guestDiagnostics === undefined || guestDiagnostics === "0" || guestDiagnostics === "1", "Invalid BIM_SMOKE_GUEST_DIAGNOSTICS");
  if (guestDiagnostics !== undefined || trace) {
    await page.addInitScript(value => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", value), guestDiagnostics ?? "1");
  }
  if (trace || replay || guestConsoleSample) {
    const hook = replay ? await import("./bim-replay-hook.mjs") : undefined;
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🟨️shard-worker.js"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const prefix = `
Error.stackTraceLimit = 64;
const traceBimFault = console.error.bind(console);
console.error = (...args) => {
  if (args.some(value => String(value).includes("native decode continuation"))) {
    console.debug("[BIM decode stack]", new Error("native decode fault reporter").stack);
  }
  traceBimFault(...args);
};
`;
      await route.fulfill({ response, body: (guestConsoleSample ? guestConsolePrefixV1(guestConsoleSample) : "") + (trace ? prefix : "") + (hook ? hook.instrumentBimReplayWorker(body) : body) });
    });
  }
  if (example === "house" || example === "office") {
    await page.addInitScript(() => {
      const sample = (progress: HTMLProgressElement) => {
        const key = progress.closest("[data-ui-surface-shell]")?.getAttribute("data-ui-node-key");
        if (!key || !(key.endsWith("world3d/world") || key === "bim.edit.section2d/section") || progress.value <= 0 || !progress.hasAttribute("max")) return;
        const name = `bim-scene-resource:${key}`;
        performance.clearMarks(name);
        performance.mark(name, { detail: { received: progress.value, total: progress.max } });
      };
      new MutationObserver(records => {
        for (const record of records) {
          if (record.target instanceof HTMLProgressElement) sample(record.target);
          for (const node of record.addedNodes) {
            if (node instanceof HTMLProgressElement) sample(node);
            else if (node instanceof Element) node.querySelectorAll("progress").forEach(sample);
          }
        }
      }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["value", "max"] });
    });
  }
  page.on("pageerror", error => errors.push(`page: ${error.message}`));
  page.on("console", message => {
    const body = message.text();
    if (guestConsoleSample && body.startsWith("[BIM guest console]")) console.log(body);
    if (replay && body.startsWith("[BIM replay] ")) {
      const line = body.slice(13);
      if (replayBytes + line.length <= 16 * 1024 * 1024 && replayLines.length < 11000) { replayLines.push(line); replayBytes += line.length; }
      else replayOverflow = true;
    }
    const now = performance.now();
    if (message.type() === "error") {
      errors.push(`console: ${body}`);
      if (trace) traceLines.push(`${Math.round(now)}ms browser console error: ${body.slice(0, 1000)}`);
    }
    if (trace && /original-turn\.semantic|\[BIM decode stack\]|\[BIM refresh trial\]/u.test(body)) {
      traceLines.push(`${Math.round(now)}ms ${body}`);
    }
    if (actorTrace && now - lastActorSample >= 5000 && body.includes("[TRACE] reactor more-work streak") && body.includes("sources=")) {
      lastActorSample = now;
      const sample = `${Math.round(now)}ms ${body.slice(0, 3600)}`;
      actorLines.push(sample);
      if (actorLines.length > 64) actorLines.shift();
      console.log(sample);
    }
  });
  page.on("response", response => {
    const url = decodeURIComponent(response.url());
    responses.set(decodeURIComponent(new URL(response.url()).pathname), response.status());
    const key = archiveWriteKey(response.request());
    if (key !== undefined && trace) traceLines.push(`${Math.round(performance.now())}ms local archive PUT response ${response.status()}: ${key}`);
    if (response.status() >= 400) errors.push(`HTTP ${response.status()}: ${url}`);
  });
  const pendingArchiveWrites = new Map<string, number>();
  const importedDocuments = new Map<string, string>();
  let trackImport = false;
  const archiveWriteKey = (request: { method(): string; url(): string }) => {
    if (!archiveDemo || request.method() !== "PUT") return undefined;
    const url = new URL(request.url());
    const id = url.searchParams.get("documentId");
    return url.origin === new URL(home).origin && url.pathname === "/semio-backbone"
      && url.searchParams.get("uri")?.startsWith("folder://") && id ? id : undefined;
  };
  const finishArchiveWrite = (request: { method(): string; url(): string }) => {
    const key = archiveWriteKey(request);
    if (key === undefined) return;
    const remaining = (pendingArchiveWrites.get(key) ?? 0) - 1;
    if (remaining > 0) pendingArchiveWrites.set(key, remaining);
    else pendingArchiveWrites.delete(key);
  };
  page.on("request", request => {
    const key = archiveWriteKey(request);
    if (trackImport && request.url().includes("/semio-backbone?")) {
      const url = new URL(request.url());
      const id = url.searchParams.get("documentId");
      if (id && url.searchParams.get("uri")?.replaceAll("\\", "/").includes("/os/autosave/")) importedDocuments.set(id, request.url());
    }
    if (key !== undefined) {
      pendingArchiveWrites.set(key, (pendingArchiveWrites.get(key) ?? 0) + 1);
      if (trace) traceLines.push(`${Math.round(performance.now())}ms local archive PUT started: ${key}`);
    }
  });
  page.on("requestfinished", request => {
    finishArchiveWrite(request);
    const key = archiveWriteKey(request);
    if (key !== undefined && trace) traceLines.push(`${Math.round(performance.now())}ms local archive PUT finished: ${key}`);
  });
  page.on("requestfailed", request => {
    finishArchiveWrite(request);
    const failure = request.failure()?.errorText;
    errors.push(`request: ${request.url()}: ${failure}`);
    if (trace) traceLines.push(`${Math.round(performance.now())}ms browser request failed: ${request.method()} ${new URL(request.url()).pathname} ${failure}`);
  });
  if (componentSha256 || replay) {
    const response = await page.request.get(receiptUrl);
    assert.equal(response.status(), 200);
    const receipt = await response.json();
    if (componentSha256) assert.equal(receipt.wasmSha256, componentSha256);
    if (replay) {
      const bridge = await page.request.get(new URL(browserPaths.bridge, home).href);
      assert.equal(bridge.status(), 200);
      replayPublication = { receipt, bridgeSha256: createHash("sha256").update(await bridge.body()).digest("hex") };
    }
  }
  const drawingCanvases = async (windowIds: readonly string[]) => {
    await Promise.all(windowIds.map(async id => {
      const selector = `[data-surface-id^="window:"][data-surface-id$='"${id}"]']`;
      const canvas = page.locator(selector).first().locator("canvas").first().waitFor({ timeout: 180000 });
      if (id.endsWith("-world")) {
        const [geometry] = await Promise.all([page.waitForFunction(({ selector, worldMesh }) => {
          const element = document.querySelector(selector);
          if (!element?.querySelector("canvas")) return false;
          const meshes = element.getAttribute("data-meshes-json") ?? "";
          const instances = element.getAttribute("data-instances-json") || "[]";
          const sceneInstances = JSON.parse(instances) as { meshId?: string }[];
          return sceneInstances.some(instance => instance.meshId === worldMesh) && /"indices"\s*:\s*\[\s*\d/u.test(meshes)
            ? meshes.length
            : false;
        }, { selector, worldMesh: expected.worldMesh }, { polling: 500, timeout: 180000 }).catch(error => {
          throw new Error(`${id} did not render indexed ${expected.name} mesh ${expected.worldMesh}`, { cause: error });
        }), canvas]);
        console.log(`BIM World received ${await geometry.jsonValue()} characters of mesh data in ${id}`);
        await geometry.dispose();
      } else {
        await canvas;
      }
      console.log(`BIM canvas mounted in ${id}`);
    }));
  };
  const checkResourceProgress = async (role: "edit" | "view") => {
    if (example !== "house") return;
    const progress = await page.evaluate(key => {
      const mark = performance.getEntriesByName(key, "mark").at(-1) as PerformanceMark | undefined;
      return mark?.detail as { received: number; total: number } | undefined;
    }, `bim-scene-resource:bim.${role}.world3d/world`);
    assert.ok(progress && progress.received > 0 && progress.received <= progress.total, `Family House ${role} did not report scene page progress`);
    console.log(`Family House ${role} transferred at least ${progress.received} of ${progress.total} scene bytes before mounting`);
  };
  const finishLocalArchiveWrites = async () => {
    const deadline = performance.now() + 15000;
    while (pendingArchiveWrites.size > 0) {
      const remaining = deadline - performance.now();
      assert.ok(remaining > 0, "Local archive writes have not settled before navigation");
      await page.waitForEvent("requestfinished", { predicate: request => archiveWriteKey(request) !== undefined, timeout: remaining });
    }
  };
  const checkViewer = async () => {
    await finishLocalArchiveWrites();
    const response = await page.goto(`${home}/?example=${example}&role=viewer`, { waitUntil: "domcontentloaded", timeout: 120000 });
    assert.equal(response?.status(), 200);
    assert.equal(new URL(page.url()).searchParams.get("example"), example);
    await page.locator('button[data-app-id="s.bim.model@1/*#viewer"][data-role="viewer"][aria-pressed="true"]').waitFor({ timeout: 180000 });
    await drawingCanvases(["bim-view-world", "bim-view-plan"]);
    await checkResourceProgress("view");
    if (componentSha256) {
      const receipt = await page.request.get(receiptUrl);
      assert.equal(receipt.status(), 200);
      assert.equal((await receipt.json()).wasmSha256, componentSha256);
    }
    assert.deepEqual(errors, [], errors.join("\n"));
    verifyScenePagingTrial?.();
    verifyFolderWriteTrial?.();
  };
  if (viewerOnly) {
    const actorFault = page.waitForEvent("console", {
      predicate: message => message.type() === "error" && message.text().includes("original-turn.semantic"),
      timeout: 0,
    });
    await Promise.race([checkViewer(), actorFault.then(message => { throw new Error(message.text()); })]);
    console.log(`BIM viewer-only geometry passed: ${expected.name}`);
  } else {
  const result = await page.goto(`${home}/?example=${example}`, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert.equal(result?.status(), 200);
  assert.equal(new URL(page.url()).searchParams.get("example"), example);
  const editor = page.locator('button[data-app-id="s.bim.model@1/*#editor"][data-role="editor"][aria-pressed="true"]');
  await editor.waitFor({ timeout: 180000 });
  await Promise.all([
    drawingCanvases(["bim-edit-world", "bim-edit-plan", "bim-edit-section"]),
    page.locator(`[data-surface-id^="window:"][data-surface-id$='"bim-edit-schedule"]']`).first().waitFor({ timeout: 180000 }),
  ]);
  await checkResourceProgress("edit");
  if (example === "office") {
    const progress = await page.evaluate(() => (performance.getEntriesByName("bim-scene-resource:bim.edit.section2d/section", "mark").at(-1) as PerformanceMark | undefined)?.detail as { received: number; total: number } | undefined);
    assert.ok(progress && progress.received > 0 && progress.received <= progress.total && progress.total > 128 * 1024, "Office Section did not transfer paged linework before mounting");
    console.log(`Office Section transferred at least ${progress.received} of ${progress.total} scene bytes before mounting`);
  }
  if (example === "house" || example === "office") {
    const expectedRow = scheduleRows[example];
    const schedule = page.locator(`[data-surface-id^="window:"][data-surface-id$='"bim-edit-schedule"]']`).first();
    const listRow = schedule.locator(`[data-row-id=${JSON.stringify(expectedRow.scheduleId)}]`);
    await listRow.waitFor({ timeout: 180000 });
    assert.ok((await listRow.innerText()).includes(expectedRow.scheduleName), `Missing authored schedule ${expectedRow.scheduleName}`);
    await listRow.getByRole("button", { name: /^(Show|Anzeigen)$/ }).click({ timeout: 30000 });
    const item = schedule.locator(`[data-row-id=${JSON.stringify(expectedRow.rowId)}]`);
    const name = item.getByRole("textbox", { name: "Name", exact: true });
    await name.waitFor({ timeout: 180000 });
    assert.equal(await name.inputValue(), expectedRow.rowName, `Schedule item ${expectedRow.rowId} did not render its authored name`);
    console.log(`BIM ${example} schedule rendered ${expectedRow.rowId}: ${expectedRow.rowName}`);
  }
  console.log(`BIM editor rendered ${expected.name} with World, Plan, Section and Schedule`);
  if (process.env.BIM_SMOKE_VERIFY_CAMERA === "1") {
    assert.ok(trace && editDemo, "Camera verification requires traced Demo editing");
    await page.waitForFunction(() => performance.getEntriesByName("semio.hop.invoke", "measure").some(entry => {
      const detail = (entry as PerformanceMeasure).detail;
      return detail?.actionId === "setCamera" && detail.failed !== true;
    }), undefined, { timeout: 30000 });
    const camera = await page.evaluate(() => performance.getEntriesByName("semio.hop.invoke", "measure").map(entry => (entry as PerformanceMeasure).detail).filter(detail => detail?.actionId === "setCamera"));
    assert.ok(camera.every(detail => detail.failed !== true), "A setCamera invocation failed before the Demo edit");
    console.log(`BIM camera invocations passed: ${camera.length}`);
  }

  const projectNameControl = async () => {
    const projectName = page.locator('input[data-ui-node-key="bim-properties.name.input"]');
    if (!(await projectName.isVisible())) {
      const properties = page.getByText("Properties", { exact: true });
      if (!(await properties.isVisible())) {
        await page.getByText("Inspection", { exact: true }).click({ timeout: 20000 });
      }
      if (!(await projectName.isVisible())) {
        await projectName.waitFor({ timeout: 2000 }).catch(() => undefined);
        if (!(await projectName.isVisible())) await properties.click({ timeout: 20000 });
      }
    }
    await projectName.waitFor({ timeout: 20000 });
    return projectName;
  };
  if (editDemo) {
    const projectName = await projectNameControl();
    assert.equal(await projectName.inputValue(), expected.name);
    await projectName.fill(expectedExport.name);
    await projectName.blur();
    await page.waitForFunction((name: string) => {
      const control = document.querySelector<HTMLInputElement>('input[data-ui-node-key="bim-properties.name.input"]');
      return control?.value === name && control.dataset.draftDirty !== "true";
    }, expectedExport.name, { timeout: 30000 });
  }
  if (archiveDemo) {
    const { clickCommandRow, unfoldActionsRail } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts");
    const transfer = async (verb: string) => {
      await unfoldActionsRail(page);
      const action = page.locator(`[data-slot="window-action-pane"] [id="action.${verb}"]:visible`).first();
      if (await action.isVisible()) {
        await action.click({ timeout: 20000 });
      } else {
        assert.notEqual(await clickCommandRow(page, verb), "absent", `Missing ${verb} command for BIM editor`);
      }
    };
    const [archive] = await Promise.all([
      page.waitForEvent("download", { timeout: 150000 }),
      transfer("exportArtifactDocument"),
    ]);
    assert.match(archive.suggestedFilename(), /\.semio-archive$/u);
    const archivePath = join(output, "demo-edited.semio-archive");
    await archive.saveAs(archivePath);
    if (trace) traceLines.push(`${Math.round(performance.now())}ms saved edited archive before fresh session navigation`);
    await finishLocalArchiveWrites();
    await page.evaluate(() => localStorage.clear());
    const reloaded = await page.goto(`${home}/?example=demo`, { waitUntil: "domcontentloaded", timeout: 120000 });
    assert.equal(reloaded?.status(), 200);
    await editor.waitFor({ timeout: 180000 });
    await drawingCanvases(["bim-edit-world", "bim-edit-plan", "bim-edit-section"]);
    assert.equal(await (await projectNameControl()).inputValue(), expected.name, "The fresh document must start from the bundled example");
    const { STATIC_SITE_DATABASE } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts");
    const previousStaticKeys = new Set(await page.evaluate(staticDocumentKeysV1, STATIC_SITE_DATABASE));
    if (trace) traceLines.push(`${Math.round(performance.now())}ms opening edited archive in fresh session`);
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser", { timeout: 60000 }),
      transfer("importArtifactDocument"),
    ]);
    trackImport = true;
    await chooser.setFiles(archivePath);
    await page.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({ timeout: 150000 });
    const projectNameBecomes = async (name: string) => {
      await projectNameControl();
      await page.waitForFunction((expectedName: string) => document.querySelector<HTMLInputElement>('input[data-ui-node-key="bim-properties.name.input"]')?.value === expectedName, name, { timeout: 60000 });
    };
    await projectNameBecomes(expectedExport.name);
    if (trace) traceLines.push(`${Math.round(performance.now())}ms archive import notice shown`);
    const parentPackDigest = (bytes: Uint8Array) =>
      createHash("sha256").update(decodeDocumentArchiveBytes(bytes).parent_pack).digest("hex");
    const { openPortableArchiveBlobV1 } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts");
    const portable = await openPortableArchiveBlobV1(Bun.file(archivePath), { signal: AbortSignal.timeout(60_000) });
    const targetPack = parentPackDigest(portable.archive);
    const deadline = performance.now() + 60_000;
    let stored = false;
    while (!stored && performance.now() < deadline) {
      const currentKeys = await page.evaluate(staticDocumentKeysV1, STATIC_SITE_DATABASE);
      for (const key of currentKeys) {
        if (previousStaticKeys.has(key)) continue;
        const document = staticAutosaveDocumentV1(home, key);
        if (document) importedDocuments.set(...document);
      }
      const attached = await page.evaluate((ids: string[]) => {
        const records = Object.values(localStorage);
        return ids.filter(id => records.some(value => value.includes("attachLocalFolder") && value.includes(id)));
      }, [...importedDocuments.keys()]);
      for (const id of attached) {
        const bytes = await page.evaluate(async (url: string) => {
          const response = await fetch(url, { cache: "no-store", signal: AbortSignal.timeout(15_000) });
          return response.status === 200 ? [...new Uint8Array(await response.arrayBuffer())] : null;
        }, importedDocuments.get(id)!);
        if (bytes && parentPackDigest(Uint8Array.from(bytes)) === targetPack) {
          stored = true;
          break;
        }
      }
      if (!stored) await Bun.sleep(200);
    }
    await finishLocalArchiveWrites();
    trackImport = false;
    assert.ok(stored, "The imported document is not stored in the program’s autosave folder");
    assert.equal(await page.locator('[data-notice-code="sync.attach.failed"]').count(), 0, "The import reported a failed attach");
    const restored = await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 });
    assert.equal(restored?.status(), 200);
    await editor.waitFor({ timeout: 180000 });
    await drawingCanvases(["bim-edit-world", "bim-edit-plan", "bim-edit-section"]);
    await projectNameBecomes(expectedExport.name);
    console.log("BIM imported document was stored locally and restored after a reload");
    console.log("BIM editor imported the edited archive into a fresh example session");
  }
  if (!houseFormat || ["ifc", "glb", "gbxml", "svg"].includes(houseFormat)) {
  const ifc4 = page.getByRole("checkbox", { name: "IFC4 (STEP)", exact: true }).first();
  if (!(await ifc4.isVisible())) {
    const exports = page.getByRole("button", { name: "Export", exact: true }).first();
    if (!(await exports.isVisible())) {
      if (trace) traceLines.push(`${Math.round(performance.now())}ms unfolding World window options`);
      await page.locator('button[id="framework.window.bimEditWorld.measures.unfold"]').click({ timeout: 20000 });
    }
    if (trace) traceLines.push(`${Math.round(performance.now())}ms opening Export group`);
    await exports.click({ timeout: 20000 });
  }
  await ifc4.waitFor({ timeout: 30000 });
  if (!houseFormat || houseFormat === "ifc") {
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 150000 }),
    ifc4.click({ timeout: 20000 }),
  ]);
  assert.equal(download.suggestedFilename(), expectedExport.file);
  const path = join(output, expectedExport.file);
  await download.saveAs(path);
  const step = await readFile(path, "utf8");
  assert.match(step, /^ISO-10303-21;/u);
  assert.match(step, /FILE_SCHEMA\s*\(\(\s*'IFC4'\s*\)\)/u);
  assert.equal([...step.matchAll(/=\s*IFCWALL(?:STANDARDCASE)?\s*\(/gu)].length, expectedExport.walls);
  assert.equal([...step.matchAll(/=\s*IFCSLAB\s*\(/gu)].length, expectedExport.slabs);
  assert.equal([...step.matchAll(/=\s*IFCSLAB\([^;]+\.FLOOR\.\s*\);/gu)].length, expectedExport.floors);
  console.log(`BIM editor downloaded ${expectedExport.file}`);
  }
  if (process.env.BIM_SMOKE_WORLD_FORMATS === "1" || ["glb", "gbxml", "svg"].includes(houseFormat ?? "")) {
    assert.equal(example, "house", "World format checks require House");
    for (const [label, filename] of [["glTF binary (3D)", "Family-House.glb"], ["gbXML (energy analysis)", "Family-House.gbxml"], ["SVG sheet (views)", "Family-House.svg"]] as const) {
      if (houseFormat && !filename.toLowerCase().endsWith("." + houseFormat)) continue;
      const toggle = page.getByRole("checkbox", { name: label, exact: true }).first();
      await toggle.waitFor({ timeout: 30000 });
      console.log(`BIM editor starting export ${filename}`);
      let stopGbxmlGuard: ((() => Promise<void>) & { stopped: Promise<string> }) | undefined;
      if (filename.endsWith(".gbxml") && process.env.BIM_SMOKE_GBXML_GUARD === "1") {
        assert.ok(componentSha256, "The gbXML guard requires a pinned component");
        const { readHostWardenStateV1 } = await load("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");
        const { startGbxmlGuardV1 } = await import("./bim-gbxml-guard.mjs");
        let readProcessRows, footprint;
        if (process.env.BIM_SMOKE_GBXML_PROCESS === "1") {
          ({ readHostProcessRowsV1: readProcessRows } = await load("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧺️unmanaged/🟦️.ts"));
          const { systemDarwinFootprintPortV1 } = await load("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts");
          footprint = systemDarwinFootprintPortV1()?.footprint;
        }
        const browserGrowthBytes = guestConsoleSample === "slots" || guestConsoleSample === "observe" ? 384 * 1_048_576 : undefined;
        assert.ok(browserGrowthBytes === undefined || (readProcessRows && footprint), "Diagnostics require the dedicated macOS browser footprint guard");
        stopGbxmlGuard = await startGbxmlGuardV1({ browser, page, readState: readHostWardenStateV1, logPath: join(output, `gbxml-guard-${Date.now()}.jsonl`), readProcessRows, footprint, browserGrowthBytes });
      }
      const actor = filename.endsWith(".gbxml") ? watchGbxmlActorTerminalV1(page) : undefined;
      let extra;
      const downloadTimeout = filename.endsWith(".gbxml") ? 600_000 : 150_000;
      try { [extra] = await waitForGbxmlResultV1(Promise.all([page.waitForEvent("download", { timeout: downloadTimeout }), toggle.click({ timeout: 20000 })]), stopGbxmlGuard?.stopped, actor?.failed); }
      finally { actor?.dispose(); await stopGbxmlGuard?.(); }
      assert.equal(extra.suggestedFilename(), filename);
      await extra.saveAs(join(output, filename));
      console.log(`BIM editor downloaded ${filename}`);
    }
  }
  }
  if (process.env.BIM_SMOKE_HOUSE_SHEETS_BCF === "1" || houseFormat === "bcf" || houseFormat === "pdf") {
    assert.equal(example, "house", "Sheet and BCF checks require House");
    assert.ok(!viewerOnly && !editDemo, "Sheet and BCF checks require the unedited editor");
    if (!houseFormat || houseFormat === "bcf") {
    await openBcfExportV1(page);
    const bcf = page.getByRole("treeitem", { name: "Export BCF", exact: true }).first();
    await bcf.waitFor({ timeout: 30000 });
    const [bcfDownload] = await Promise.all([page.waitForEvent("download", { timeout: 150000 }), bcf.click({ timeout: 20000 })]);
    assert.equal(bcfDownload.suggestedFilename(), "Family-House.bcfzip");
    await bcfDownload.saveAs(join(output, "Family-House.bcfzip"));
    }
    if (!houseFormat || houseFormat === "pdf") {
    const { clickCommandRow } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts");
    const [pdfDownload] = await Promise.all([page.waitForEvent("download", { timeout: 150000 }), openPdfExportV1(page, clickCommandRow)]);
    assert.equal(pdfDownload.suggestedFilename(), "Family-House-sheets.pdf");
    await pdfDownload.saveAs(join(output, "Family-House-sheets.pdf"));
    }
    console.log("BIM editor downloaded selected House exports; independent validation is required");
  }
  const transpileResponse = await page.request.get(new URL("🧾️transpile.json", new URL(browserPaths.module, home)).href);
  assert.equal(transpileResponse.status(), 200, "The BIM transpile receipt must be served from the same package");
  const coreNames = browserCoreNamesV1(await transpileResponse.json(), componentSha256);
  let corePaths = coreNames.map(name => browserPaths.module + name);
  if (process.env.BIM_STATIC_CORES === "1") {
    const { readStaticCoreManifestV1, selectStaticCoreV1, staticCoreNetworkPathsV1 } = await import("./bim-static-core.mjs");
    const module = new URL(browserPaths.module, home);
    const site = await readStaticCoreManifestV1(module, { compact: process.env.BIM_COMPACT_SITE === "1" });
    corePaths = (await Promise.all(coreNames.map(async name => staticCoreNetworkPathsV1(await selectStaticCoreV1(module, name, site))))).flat();
  }
  requireBrowserResourcesV1(responses, browserPaths, corePaths);
  const descriptorRoute = browserPaths.module + "🛂️.descriptor.semio";
  const descriptor = await page.request.get(new URL(descriptorRoute, home).href);
  assert.equal(descriptor.status(), 200, "The BIM descriptor must be served from the same package");
  if (checkViewerAfterExportV1(houseFormat)) await checkViewer();
  else { assert.deepEqual(errors, [], errors.join("\n")); verifyScenePagingTrial?.(); verifyFolderWriteTrial?.(); }
  console.log(`BIM editor and ${houseFormat ?? "IFC"} export passed${houseFormat ? "" : "; viewer passed"}`);
  }
} catch (error) {
  const page = browser.contexts()[0]?.pages()[0];
  const body = await page?.locator("body").innerText({ timeout: 2000 }).catch(() => undefined);
  const surfaces = await page?.locator("[data-surface-id]").evaluateAll(nodes => nodes.map(node => ({ surface: node.getAttribute("data-surface-id"), window: node.closest('[data-slot="window"]')?.id }))).catch(() => undefined);
  const options = await page?.locator('button[id="framework.window.bimEditWorld.measures.unfold"]').evaluateAll(nodes => nodes.map(node => ({ html: node.outerHTML.slice(0, 1000), bounds: node.getBoundingClientRect().toJSON() }))).catch(() => undefined);
  const progress = await page?.evaluate(() => performance.getEntriesByType("mark").filter(mark => mark.name.startsWith("bim-scene-resource:")).map(mark => ({ key: mark.name, ...(mark as PerformanceMark).detail }))).catch(() => undefined);
  const recentTurns = trace ? await page?.evaluate(() => performance.getEntriesByType("measure").filter(entry => /semio\.hop\.(refresh\.turn|worker\.turn|patch\.install|invoke)$/.test(entry.name)).slice(-160).map(entry => ({
    name: entry.name, start: entry.startTime, duration: entry.duration, detail: (entry as PerformanceMeasure).detail,
  }))).catch(() => undefined) : undefined;
  await writeFile(join(output, `bim-smoke-${viewerOnly ? `${example}-viewer-only` : archiveDemo ? "demo-archive" : editDemo ? "demo-edited" : example}${trace ? "-trace" : ""}${refreshTrial ? `-${refreshTrial}` : ""}${actorTrace ? "-actor" : ""}-failure.json`), JSON.stringify({ error: String(error), errors, body, surfaces, options, progress, traceLines, actorLines, recentTurns, responses: [...responses] }, null, 2));
  console.error("Browser errors:", errors.join("\n") || "none");
  throw error;
} finally {
  if (trace) {
    await writeFile(join(output, `bim-${example}${viewerOnly ? "-viewer-only" : archiveDemo ? "-archive" : editDemo ? "-edited" : ""}-trace.json`), JSON.stringify({ traceLines, errors, responses: [...responses] }, null, 2));
  }
  if (replay) {
    await browser.contexts()[0]?.pages()[0]?.waitForTimeout(3200).catch(() => undefined);
    if (replayOverflow) replayLines.push(JSON.stringify({ kind: "host-overflow" }));
    let publicationStable = false;
    try {
      const page = browser.contexts()[0]?.pages()[0];
      if (page && replayPublication) {
        const receipt = await page.request.get(receiptUrl);
        const bridge = await page.request.get(new URL(browserPaths.bridge, home).href);
        publicationStable = receipt.ok() && bridge.ok() && JSON.stringify(await receipt.json()) === JSON.stringify(replayPublication.receipt) && createHash("sha256").update(await bridge.body()).digest("hex") === replayPublication.bridgeSha256;
      }
    } catch { publicationStable = false; }
    replayLines.push(JSON.stringify({ kind: "capture-end", version: 1, example, publication: replayPublication, publicationStable, overflow: replayOverflow, records: replayLines.length }));
    await writeFile(join(output, `bim-${example}${viewerOnly ? "-viewer-only" : ""}-replay.jsonl`), replayLines.join("\n") + "\n");
  }
  if (process.env.BIM_SMOKE_GBXML_GUARD === "1") {
    let closeTimer: ReturnType<typeof setTimeout> | undefined;
    await Promise.race([browser.close(), new Promise<void>(resolve => { closeTimer = setTimeout(resolve, 3000); })]).finally(() => clearTimeout(closeTimer));
  } else await browser.close();
  if (exampleSelectionProbe) {
    await writeFile(join(output, `bim-${example}${viewerOnly ? "-viewer-only" : ""}-selection.json`), JSON.stringify(exampleSelectionProbe, null, 2));
  }
}

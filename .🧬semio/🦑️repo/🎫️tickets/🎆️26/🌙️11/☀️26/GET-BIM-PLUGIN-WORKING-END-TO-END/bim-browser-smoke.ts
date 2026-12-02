import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import expectations from "./bim-browser-expectations.json" with { type: "json" };

const workspace = process.cwd();
const load = (path: string) => import(pathToFileURL(resolve(workspace, path)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(workspace);
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const home = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:6302";
const example = process.env.BIM_SMOKE_EXAMPLE ?? "house";
assert.ok(example === "house" || example === "demo" || example === "office", "BIM_SMOKE_EXAMPLE must be house, demo or office");
const expected = expectations[example];
const editDemo = process.env.BIM_SMOKE_EDIT_DEMO === "1";
const archiveDemo = process.env.BIM_SMOKE_ARCHIVE === "1";
assert.ok(!editDemo || example === "demo", "The mutation smoke uses Demo House");
assert.ok(!archiveDemo || editDemo, "The archive smoke requires the Demo House mutation");
const expectedExport = editDemo ? expectations.demoEdited : expected;
const componentSha256 = process.env.BIM_SMOKE_COMPONENT_SHA256;
const receiptUrl = new URL("/🔌️plugin-modules/🏬️bim/🧾️receipt.json", home).href;
const output = join(import.meta.dirname, "🗑️generated");
await mkdir(output, { recursive: true });
const browser = await launchBrowserV1(browserLaunchOptionsV1());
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
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 }, acceptDownloads: true, locale: "en-US" });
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
  if (trace || replay) {
    if (trace) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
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
      await route.fulfill({ response, body: (trace ? prefix : "") + (hook ? hook.instrumentBimReplayWorker(body) : body) });
    });
  }
  if (example === "house") {
    await page.addInitScript(() => {
      const sample = (progress: HTMLProgressElement) => {
        const key = progress.closest("[data-ui-surface-shell]")?.getAttribute("data-ui-node-key");
        if (!key?.endsWith("world3d/world") || progress.value <= 0 || !progress.hasAttribute("max")) return;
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
    if (replay && body.startsWith("[BIM replay] ")) {
      const line = body.slice(13);
      if (replayBytes + line.length <= 16 * 1024 * 1024 && replayLines.length < 11000) { replayLines.push(line); replayBytes += line.length; }
      else replayOverflow = true;
    }
    const now = performance.now();
    if (message.type() === "error") errors.push(`console: ${body}`);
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
    if (response.status() >= 400) errors.push(`HTTP ${response.status()}: ${url}`);
  });
  page.on("requestfailed", request => errors.push(`request: ${request.url()}: ${request.failure()?.errorText}`));
  if (componentSha256 || replay) {
    const response = await page.request.get(receiptUrl);
    assert.equal(response.status(), 200);
    const receipt = await response.json();
    if (componentSha256) assert.equal(receipt.wasmSha256, componentSha256);
    if (replay) {
      const bridge = await page.request.get(new URL("/🔌️plugin-modules/🏬️bim/🌉️bridge.js", home).href);
      assert.equal(bridge.status(), 200);
      replayPublication = { receipt, bridgeSha256: createHash("sha256").update(await bridge.body()).digest("hex") };
    }
  }
  const result = await page.goto(`${home}/?example=${example}`, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert.equal(result?.status(), 200);
  const editor = page.locator('button[data-app-id="s.bim.model@1/*#editor"][data-role="editor"][aria-pressed="true"]');
  await editor.waitFor({ timeout: 180000 });
  const drawingCanvases = async (windowIds: readonly string[]) => {
    await Promise.all(windowIds.map(async id => {
      const world = id.endsWith("-world");
      const surface = page.locator(`[data-surface-id="window:${id}"]${world ? "[data-meshes-json]" : ""}`).first();
      await surface.locator("canvas").first().waitFor({ timeout: 180000 });
      if (world) {
        const geometry = await surface.evaluate(element => {
          const meshes = element.getAttribute("data-meshes-json") ?? "";
          const instances = element.getAttribute("data-instances-json") ?? "";
          return {
            meshes: meshes.length,
            indexed: /"indices"\s*:\s*\[\s*\d/u.test(meshes),
            instances: /^\s*\[\s*\{/u.test(instances),
          };
        });
        assert.ok(geometry.indexed && geometry.instances, `${id} did not receive indexed meshes and instances`);
        console.log(`BIM World received ${geometry.meshes} characters of mesh data in ${id}`);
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
  await Promise.all([
    drawingCanvases(["bim-edit-world", "bim-edit-plan", "bim-edit-section"]),
    page.locator('[data-surface-id="window:bim-edit-schedule"]').first().waitFor({ timeout: 180000 }),
    page.getByText(expected.name, { exact: true }).first().waitFor({ timeout: 180000 }),
  ]);
  await checkResourceProgress("edit");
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
    const reloaded = await page.goto(`${home}/?example=demo`, { waitUntil: "domcontentloaded", timeout: 120000 });
    assert.equal(reloaded?.status(), 200);
    await editor.waitFor({ timeout: 180000 });
    assert.equal(await (await projectNameControl()).inputValue(), expected.name, "The fresh document must start from the bundled example");
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser", { timeout: 60000 }),
      transfer("importArtifactDocument"),
    ]);
    await chooser.setFiles(archivePath);
    await page.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({ timeout: 150000 });
    assert.equal(await (await projectNameControl()).inputValue(), expectedExport.name, "The imported document must contain the archived edit");
    console.log("BIM editor imported the edited archive into a fresh example session");
  }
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
  const manifestSuffix = "/🏬️bim/🔣️.json";
  for (const suffix of [
    manifestSuffix,
    "/🏬️bim/🌉️bridge.js",
    "/🏬️bim/semio_hub_bim_component.core.wasm",
    "/🏬️bim/semio_hub_bim_component.core2.wasm",
    "/🏬️bim/semio_hub_bim_component.core3.wasm",
    "/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js",
  ]) {
    const match = [...responses].find(([url]) => url.endsWith(suffix));
    assert.ok(match, `Missing browser response for ${suffix}`);
    assert.equal(match[1], 200, `Failed browser response for ${suffix}`);
  }
  const manifestRoute = [...responses.keys()].find(route => route.endsWith(manifestSuffix))!;
  const descriptorRoute = manifestRoute.replace(/🔣️\.json$/u, "🛂️.descriptor.semio");
  const descriptor = await page.request.get(new URL(descriptorRoute, home).href);
  assert.equal(descriptor.status(), 200, "The BIM descriptor must be served from the same package");
  const viewerResponse = await page.goto(`${home}/?example=${example}&role=viewer`, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert.equal(viewerResponse?.status(), 200);
  await page.locator('button[data-app-id="s.bim.model@1/*#viewer"][data-role="viewer"][aria-pressed="true"]').waitFor({ timeout: 180000 });
  await Promise.all([
    page.getByText(expected.name, { exact: true }).first().waitFor({ timeout: 180000 }),
    drawingCanvases(["bim-view-world", "bim-view-plan"]),
  ]);
  await checkResourceProgress("view");
  if (componentSha256) {
    const response = await page.request.get(receiptUrl);
    assert.equal(response.status(), 200);
    assert.equal((await response.json()).wasmSha256, componentSha256);
  }
  assert.deepEqual(errors, [], errors.join("\n"));
  console.log(`BIM editor, IFC export and viewer passed: ${path}`);
} catch (error) {
  const page = browser.contexts()[0]?.pages()[0];
  const body = await page?.locator("body").innerText({ timeout: 2000 }).catch(() => undefined);
  const surfaces = await page?.locator("[data-surface-id]").evaluateAll(nodes => nodes.map(node => ({ surface: node.getAttribute("data-surface-id"), window: node.closest('[data-slot="window"]')?.id }))).catch(() => undefined);
  const options = await page?.locator('button[id="framework.window.bimEditWorld.measures.unfold"]').evaluateAll(nodes => nodes.map(node => ({ html: node.outerHTML.slice(0, 1000), bounds: node.getBoundingClientRect().toJSON() }))).catch(() => undefined);
  const progress = await page?.evaluate(() => performance.getEntriesByType("mark").filter(mark => mark.name.startsWith("bim-scene-resource:")).map(mark => ({ key: mark.name, ...(mark as PerformanceMark).detail }))).catch(() => undefined);
  const recentTurns = trace ? await page?.evaluate(() => performance.getEntriesByType("measure").filter(entry => /semio\.hop\.(refresh\.turn|worker\.turn|patch\.install|invoke)$/.test(entry.name)).slice(-160).map(entry => ({
    name: entry.name, start: entry.startTime, duration: entry.duration, detail: (entry as PerformanceMeasure).detail,
  }))).catch(() => undefined) : undefined;
  await writeFile(join(output, `bim-smoke-${archiveDemo ? "demo-archive" : editDemo ? "demo-edited" : example}${trace ? "-trace" : ""}${refreshTrial ? `-${refreshTrial}` : ""}${actorTrace ? "-actor" : ""}-failure.json`), JSON.stringify({ error: String(error), errors, body, surfaces, options, progress, traceLines, actorLines, recentTurns, responses: [...responses] }, null, 2));
  console.error("Browser errors:", errors.join("\n") || "none");
  throw error;
} finally {
  if (replay) {
    await browser.contexts()[0]?.pages()[0]?.waitForTimeout(3200).catch(() => undefined);
    if (replayOverflow) replayLines.push(JSON.stringify({ kind: "host-overflow" }));
    let publicationStable = false;
    try {
      const page = browser.contexts()[0]?.pages()[0];
      if (page && replayPublication) {
        const receipt = await page.request.get(new URL("/🔌️plugin-modules/🏬️bim/🧾️receipt.json", home).href);
        const bridge = await page.request.get(new URL("/🔌️plugin-modules/🏬️bim/🌉️bridge.js", home).href);
        publicationStable = receipt.ok() && bridge.ok() && JSON.stringify(await receipt.json()) === JSON.stringify(replayPublication.receipt) && createHash("sha256").update(await bridge.body()).digest("hex") === replayPublication.bridgeSha256;
      }
    } catch { publicationStable = false; }
    replayLines.push(JSON.stringify({ kind: "capture-end", version: 1, example, publication: replayPublication, publicationStable, overflow: replayOverflow, records: replayLines.length }));
    await writeFile(join(output, `bim-${example}-replay.jsonl`), replayLines.join("\n") + "\n");
  }
  await browser.close();
}

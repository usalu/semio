import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, out } from "./journey-kit";
import { curatedCountAcceptance } from "./wgpu-curated-acceptance.ts";
import { filterAcceptance } from "./wgpu-filter-acceptance.ts";
import { archiveExportAcceptance } from "./wgpu-archive-export-acceptance.ts";
import { archiveImportAcceptance } from "./wgpu-archive-import-acceptance.ts";
import { viewerAcceptance } from "./wgpu-viewer-acceptance.ts";
import { restockAcceptance } from "./wgpu-restock-acceptance.ts";
import { artifactExpectations, verifyArtifactObservations } from "./wgpu-artifact-observation.ts";
import { managedServiceRootV1, openManagedWgpuV1 } from "./wgpu-managed-boundary.ts";

import { lassoWitness } from "./wgpu-lasso-oracle";

type Rect = readonly [number, number, number, number];
type ChromeHit = { controlId: string; windowId?: string; rect: Rect };
type Surface = { surfaceId: string; paneId?: string; rect: Rect; liveCamera: { position: number[]; target: number[]; up: number[]; fov: number; projection: { mode: { kind: string } }; viewport: number[] } | null; meshes: { id: string; bboxMin: number[] | null; bboxMax: number[] | null }[]; instances: { interactionId: string; meshId: string; position?: number[]; rotation?: number[]; scale?: number[] }[]; selected: string[] };
type Chrome = { hits: ChromeHit[]; actions: { seq: number; action: string; controllerId: string; args?: string }[] };
type Accessibility = { windows: { windowId: string; nodes: { key: string; nodeId: number; keyboardGrid?: boolean; focused?: boolean }[] }[] };
const pidText = process.env.SOURCING_WGPU_PID, profile = process.env.SOURCING_WGPU_PROFILE, rendererSourceDigest = process.env.SOURCING_WGPU_RENDERER_SOURCE_DIGEST;
assert.ok(pidText && /^[1-9][0-9]*$/u.test(pidText), "Set SOURCING_WGPU_PID to the independently held launcher PID");
assert.ok(profile === "prototype" || profile === "release", "Set SOURCING_WGPU_PROFILE to the held launcher profile");
assert.ok(rendererSourceDigest && /^[a-f0-9]{64}$/u.test(rendererSourceDigest), "Set SOURCING_WGPU_RENDERER_SOURCE_DIGEST to the held launcher digest");
const managed = await openManagedWgpuV1({ root: managedServiceRootV1(process.cwd(), profile), pid: Number(pidText), profile, rendererSourceDigest, requestedUrl: process.env.SOURCING_WGPU_URL });
const initial = await managed.check();
const serve = new URL("?plugin=sourcing", initial.url).href;
const optionalArtifacts = JSON.parse(process.env.SOURCING_WGPU_ARTIFACTS ?? "[]") as { url: string; sha256: string }[];
assert.ok(Array.isArray(optionalArtifacts), "Optional artifact list must be an array");
const extraArtifacts = optionalArtifacts.length ? artifactExpectations(serve, optionalArtifacts) : [];
const locales = process.argv.slice(2).length ? process.argv.slice(2) : ["en", "de"];
assert.ok(locales.every(l => l === "en" || l === "de"));
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true, args: process.env.PLAY_E2E_GPU === "swiftshader" ? ["--in-process-gpu", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] : ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
const results: unknown[] = [];
try {
  for (const language of locales as ("en" | "de")[]) {
    const boundaryBefore = await managed.check();
    const rendererArtifacts = boundaryBefore.artifacts;
    const context = await browser.newContext({ locale: language === "de" ? "de-DE" : "en-US", viewport: { width: 1800, height: 1100 } });
    const page = await context.newPage();
    const faults: string[] = [];
    const observedRenderer: { url: string; sha256: string }[] = [];
    const observedExtra: { url: string; sha256: string }[] = [];
    const pending: Promise<void>[] = [];
    page.on("response", response => {
      const renderer = rendererArtifacts.some(artifact => artifact.url === response.url());
      const extra = extraArtifacts.some(artifact => artifact.url === response.url());
      if (!renderer && !extra) return;
      pending.push((async () => {
        assert.ok(response.ok(), `Browser artifact fetch failed: ${response.url()}`);
        const row = { url: response.url(), sha256: createHash("sha256").update(await response.body()).digest("hex") };
        if (renderer) observedRenderer.push(row);
        if (extra) observedExtra.push(row);
      })().catch(error => { faults.push(`Artifact observation: ${String(error)}`); }));
    });
    page.on("pageerror", e => faults.push(e.message));
    page.on("console", m => { if (m.type() === "error") faults.push(m.text()); });
    const receipt: Record<string, unknown> = { language, serve, renderer: boundaryBefore, extraArtifacts, faults };
    try {
      const verifyArtifacts = async () => {
        for (const artifact of [...rendererArtifacts, ...extraArtifacts]) {
          const response = await page.request.get(artifact.url, { maxRedirects: 0, timeout: 10_000 });
          assert.ok(response.ok(), `Artifact fetch failed: ${artifact.url}`);
          assert.equal(createHash("sha256").update(await response.body()).digest("hex"), artifact.sha256.toLowerCase(), `Artifact digest mismatch: ${artifact.url}`);
        }
      };
      await page.goto(serve, { waitUntil: "domcontentloaded" });
      await verifyArtifacts();
      await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 240_000 });
      assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "WGPU host reported a boot error");
      await page.locator("#semio-wgpu-canvas").waitFor();
      await page.waitForFunction(() => typeof (window as any).semioWgpuIntrospection?.dumpMeshStats === "function", null, { timeout: 120_000 });
      const dump = async <T>(name: string): Promise<T> => page.evaluate(async n => JSON.parse(await (window as any).semioWgpuIntrospection[n]()), name);
      const mesh = () => dump<{ surfaces: Surface[] }>("dumpMeshStats");
      const chrome = () => dump<Chrome>("dumpChrome");
      const grid = async () => (await mesh()).surfaces.find(s => /sourcing-grid/i.test(`${s.surfaceId} ${s.paneId ?? ""}`));
      await page.waitForFunction(async () => { const d = JSON.parse(await (window as any).semioWgpuIntrospection.dumpMeshStats()); return d.surfaces.some((s: any) => /sourcing-grid/i.test(`${s.surfaceId} ${s.paneId ?? ""}`)); }, null, { timeout: 120_000 });
      const distinct = (s?: Surface) => [...new Set((s?.instances ?? []).map(i => i.interactionId).filter(Boolean))];
      receipt.filters = await filterAcceptance(page, language);
      receipt.curatedCounts = await curatedCountAcceptance(page);
      const exported = await archiveExportAcceptance(page);
      receipt.archiveExport = exported.evidence;
      await page.waitForFunction(async () => { const d = JSON.parse(await (window as any).semioWgpuIntrospection.dumpMeshStats()); const s = d.surfaces.find((x: any) => /sourcing-grid/i.test(`${x.surfaceId} ${x.paneId ?? ""}`)); return new Set((s?.instances ?? []).map((i: any) => i.interactionId).filter(Boolean)).size >= 2; }, null, { timeout: 30_000 });
      await page.locator("#semio-wgpu-canvas").focus();
      const accessibility = () => dump<Accessibility>("dumpAccessibility");
      const gridTargets = (tree: Accessibility) => tree.windows.flatMap(window => window.nodes.filter(node => node.keyboardGrid === true).map(node => ({ windowId: window.windowId, node })));
      let targets = gridTargets(await accessibility());
      assert.equal(targets.length, 1, "Expected one opted-in grid in the published accessibility projection");
      const gridTarget = targets[0]!;
      let focused = false;
      for (let i = 0; i < 250; i++) {
        await page.keyboard.press("Tab");
        targets = gridTargets(await accessibility());
        focused = targets.some(target => target.windowId === gridTarget.windowId && target.node.key === gridTarget.node.key && target.node.focused === true);
        if (focused) break;
      }
      assert.ok(focused, "The opted-in Grid did not acquire retained keyboard focus");
      receipt.focus = { windowId: gridTarget.windowId, key: gridTarget.node.key };
      const before = await grid();
      const cursor = (await chrome()).actions.at(-1)?.seq ?? 0;
      await page.keyboard.press("Home"); await page.keyboard.press("Enter");
      await page.waitForFunction(async (seq: number) => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).actions.some((a: any) => a.seq > seq && a.action === "interactionSelect"), cursor, { timeout: 20_000 });
      const expectedFirst = distinct(before)[0];
      assert.ok(expectedFirst, "Grid has no selectable first target");
      await page.waitForFunction(async (expected: string) => { const d = JSON.parse(await (window as any).semioWgpuIntrospection.dumpMeshStats()); const s = d.surfaces.find((x: any) => /sourcing-grid/i.test(`${x.surfaceId} ${x.paneId ?? ""}`)); return s?.selected.includes(expected); }, expectedFirst, { timeout: 20_000 });
      const first = await grid();
      assert.ok(first?.selected.length, "First key activation did not change published Grid selection");
      const hint = language === "de" ? "Pfeiltasten zum Navigieren, Eingabe oder Leertaste zum Auswählen" : "Use arrow keys to navigate, Enter or Space to select";
      const selectedWord = language === "de" ? "ausgewählt" : "selected";
      const announcement = page.locator(`[data-semio-wgpu-accessibility] [data-node-key$="::grid-keyboard-status"][role="status"][aria-live="polite"][aria-label$=" — ${selectedWord} — ${hint}"]`).filter({ hasText: ` — ${selectedWord} — ${hint}` });
      await announcement.waitFor({ state: "attached", timeout: 20_000 });
      const liveStatus = await announcement.evaluate(node => ({ label: node.getAttribute("aria-label"), text: node.textContent }));
      assert.ok(liveStatus.text && liveStatus.text === liveStatus.label, "The polite Grid region must contain the selected target announcement");
      receipt.keyboardAnnouncement = liveStatus.text;
      const firstMeshes = await mesh();
      const secondCursor = (await chrome()).actions.at(-1)?.seq ?? 0;
      await page.keyboard.press("End"); await page.keyboard.press("Space");
      await page.waitForFunction(async (seq: number) => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).actions.some((a: any) => a.seq > seq && a.action === "interactionSelect"), secondCursor, { timeout: 20_000 });
      const expectedLast = distinct(first).at(-1);
      assert.ok(expectedLast && expectedLast !== expectedFirst, "Grid has no distinct last target");
      await page.waitForFunction(async (expected: string) => { const d = JSON.parse(await (window as any).semioWgpuIntrospection.dumpMeshStats()); const s = d.surfaces.find((x: any) => /sourcing-grid/i.test(`${x.surfaceId} ${x.paneId ?? ""}`)); return s?.selected.includes(expected); }, expectedLast, { timeout: 20_000 });
      const secondMeshes = await mesh();
      const preview = (d: { surfaces: Surface[] }) => d.surfaces.find(s => /sourcing-preview/i.test(`${s.surfaceId} ${s.paneId ?? ""}`));
      assert.ok(preview(firstMeshes) && preview(secondMeshes), "Preview scene not observable");
      assert.notDeepEqual(preview(firstMeshes)?.instances, preview(secondMeshes)?.instances, "Preview did not follow changed Grid selection");
      receipt.keyboard = { first: expectedFirst, last: expectedLast };
      const selectedGrid = secondMeshes.surfaces.find(s => /sourcing-grid/i.test(`${s.surfaceId} ${s.paneId ?? ""}`));
      const selectedPreview = preview(secondMeshes);
      assert.ok(selectedGrid && selectedPreview && selectedGrid.selected.includes(expectedLast), "Selected Grid and Preview must be published before resize");
      const selectedIds = [...new Set(selectedGrid.selected)].sort();
      const canvasBefore = await page.locator("#semio-wgpu-canvas").boundingBox();
      assert.ok(canvasBefore && canvasBefore.width > 0 && canvasBefore.height > 0, "Canvas has no pre-resize bounds");
      await page.setViewportSize({ width: 1440, height: 900 });
      const resized = await page.waitForFunction(async ({ gridId, previewId, selected, gridRect, previewRect, canvasWidth, canvasHeight, previewInstances }) => {
        const canvas = document.querySelector("#semio-wgpu-canvas")?.getBoundingClientRect();
        if (!canvas || canvas.width <= 0 || canvas.height <= 0 || (canvas.width === canvasWidth && canvas.height === canvasHeight)) return false;
        const data = JSON.parse(await (window as any).semioWgpuIntrospection.dumpMeshStats()) as { surfaces: Surface[] };
        const grid = data.surfaces.find(s => s.surfaceId === gridId);
        const preview = data.surfaces.find(s => s.surfaceId === previewId);
        const valid = (s?: Surface) => !!s && s.rect[2] > 0 && s.rect[3] > 0 && !!s.liveCamera && s.liveCamera.viewport.length >= 2 && s.liveCamera.viewport.every(Number.isFinite);
        if (!valid(grid) || !valid(preview) || JSON.stringify(grid!.rect) === JSON.stringify(gridRect) || JSON.stringify(preview!.rect) === JSON.stringify(previewRect)) return false;
        const actual = [...new Set(grid!.selected)].sort();
        if (JSON.stringify(actual) !== JSON.stringify(selected) || JSON.stringify(preview!.instances) !== JSON.stringify(previewInstances)) return false;
        return { canvas: { x: canvas.x, y: canvas.y, width: canvas.width, height: canvas.height }, grid, preview };
      }, { gridId: selectedGrid.surfaceId, previewId: selectedPreview.surfaceId, selected: selectedIds, gridRect: selectedGrid.rect, previewRect: selectedPreview.rect, canvasWidth: canvasBefore.width, canvasHeight: canvasBefore.height, previewInstances: selectedPreview.instances }, { timeout: 30_000 });
      const resizedScenes = await resized.jsonValue();
      await resized.dispose();
      receipt.resize = { viewport: { width: 1440, height: 900 }, before: { canvas: canvasBefore, grid: selectedGrid, preview: selectedPreview }, after: resizedScenes, selected: selectedIds };
      const lassoControl = "framework.utility.toggle.selectLasso";
      const pressHit = async (hit: ChromeHit) => {
        const [x, y, width, height] = hit.rect;
        assert.ok(width > 0 && height > 0, `Empty hit rectangle for ${hit.controlId}`);
        await page.mouse.click(x + width / 2, y + height / 2);
      };
      const available = await chrome();
      if (!available.hits.some(hit => hit.controlId === lassoControl)) {
        const unfold = available.hits.find(hit => hit.controlId.endsWith(".utilityBar.unfold") && (hit.windowId === gridTarget.windowId || hit.controlId === `framework.window.${gridTarget.windowId}.utilityBar.unfold`));
        assert.ok(unfold, "Grid Utilities did not publish its unfold control");
        await pressHit(unfold);
        await page.waitForFunction(async id => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()).hits.some((hit: ChromeHit) => hit.controlId === id), lassoControl, { timeout: 15_000 });
      }
      const lassoHits = (await chrome()).hits.filter(hit => hit.controlId === lassoControl);
      assert.equal(lassoHits.length, 1, "Expected one Lasso Select utility control");
      await pressHit(lassoHits[0]!);
      const nativeGrid = await grid();
      assert.ok(nativeGrid, "Grid lost its published World3d rectangle");
      const witness = lassoWitness(nativeGrid);
      const { points, ids: expectedLassoIds } = witness;
      const [origin, ...vertices] = points;
      assert.ok(origin);
      const lassoCursor = (await chrome()).actions.at(-1)?.seq ?? 0;
      await page.mouse.move(origin.x, origin.y);
      await page.mouse.down();
      for (const point of vertices) await page.mouse.move(point.x, point.y, { steps: 6 });
      await page.mouse.up();
      const dispatched = await page.waitForFunction(async seq => {
        const ledger = JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()) as Chrome;
        return ledger.actions.find(action => action.seq > seq && action.action === "interactionSelect" && action.args && JSON.parse(action.args).method === "lasso");
      }, lassoCursor, { timeout: 20_000 });
      const lassoAction = await dispatched.jsonValue();
      await dispatched.dispose();
      assert.ok(lassoAction?.args);
      const lassoArguments = JSON.parse(lassoAction.args);
      assert.equal(lassoArguments.merge, "replace");
      const actualLassoIds = [...new Set<string>((JSON.parse(lassoArguments.targets) as { id: string }[]).map(target => target.id))].sort();
      assert.deepEqual(actualLassoIds, [...expectedLassoIds].sort(), "Lasso action must match independently projected mesh bounds");
      await page.waitForFunction(expected => {
        return (window as any).semioWgpuIntrospection.dumpMeshStats().then((raw: string) => {
          const data = JSON.parse(raw) as { surfaces: Surface[] };
          const selected = data.surfaces.find(item => /sourcing-grid/i.test(`${item.surfaceId} ${item.paneId ?? ""}`))?.selected ?? [];
          return selected.length === expected.length && expected.every(id => selected.includes(id));
        });
      }, expectedLassoIds, { timeout: 20_000 });
      receipt.lasso = { selected: expectedLassoIds, bounds: witness.bounds, points, camera: nativeGrid.liveCamera, action: lassoAction };
      const afterLasso = await grid();
      await page.setViewportSize({ width: 1800, height: 1100 });
      receipt.archiveImport = await archiveImportAcceptance(page, exported);
      receipt.viewer = await viewerAcceptance(page, language);
      receipt.restock = await restockAcceptance(browser, serve, language, faults);
      await verifyArtifacts();
      await Promise.all(pending);
      verifyArtifactObservations(rendererArtifacts, observedRenderer);
      if (extraArtifacts.length) verifyArtifactObservations(extraArtifacts, observedExtra);
      receipt.rendererAfter = await managed.check();
      assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "WGPU host reported an error after startup");
      assert.deepEqual(faults, [], "Browser reported errors");
      receipt.observedRenderer = observedRenderer;
      receipt.observedExtra = observedExtra;
      Object.assign(receipt, { pass: true, before, first, after: afterLasso, actions: (await chrome()).actions.filter(a => a.seq > cursor), previewBefore: preview(firstMeshes), previewAfter: preview(secondMeshes) });
    } catch (error) { Object.assign(receipt, { pass: false, error: String(error) }); }
    await page.screenshot({ path: join(out, `wgpu-grid-keyboard-${language}.png`) }).catch(() => undefined);
    results.push(receipt);
    await context.close();
  }
} finally { await browser.close(); await writeFile(join(out, "wgpu-grid-keyboard-smoke.json"), JSON.stringify(results, null, 2)); }
assert.ok(results.every((r: any) => r.pass), "WGPU Sourcing acceptance failed. See the generated receipt.");

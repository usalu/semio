import { strict as assert } from "node:assert";
import type { Locator, Page } from "playwright";
import { captureWorkpiecePaint, transientPreviewPixels } from "./pages-placement-paint.ts";

export async function verifyWorkpiece(page: Page, windowKind: string): Promise<Locator> {
  const mesh = page.locator('[data-surface-window-kind-id="'+windowKind+'"]:visible [data-meshes-json]').first();
  await mesh.waitFor({ timeout: 30_000 });
  await mesh.locator("canvas").first().waitFor({ timeout: 30_000 });
  await page.waitForFunction(kind => {
    const surfaces = document.querySelectorAll<HTMLElement>('[data-surface-window-kind-id="'+kind+'"] [data-meshes-json]');
    return Array.from(surfaces).some(surface => {
      if (!surface.getClientRects().length) return false;
      const meshes = JSON.parse(surface.dataset.meshesJson ?? "[]");
      return meshes.some((row: { data?: { positions?: number[]; indices?: number[] } }) =>
        (row.data?.positions?.length ?? 0) > 0 && (row.data?.indices?.length ?? 0) > 0);
    });
  }, windowKind, { timeout: 30_000 });
  return mesh;
}

async function selectDrillSize(page: Page): Promise<Locator> {
  const toolbar = (name: string) => page.getByRole("tab", { name, exact: true })
    .or(page.getByRole("button", { name, exact: true })).filter({ visible: true }).first();
  const drill = page.getByRole("treeitem", { name: "Drill Dowel Hole", exact: true }).filter({ visible: true }).first();
  if (!(await drill.isVisible())) await toolbar("Artifact").click();
  await drill.getByRole("button", { name: "Drill Dowel Hole", exact: true }).click({ timeout: 30_000 });
  await page.getByRole("treeitem", { name: "Drill Dowel Hole", exact: true, selected: true }).waitFor();
  const drillSize = page.getByRole("spinbutton", { name: /^(Radius|Diameter \(mm\))$/u }).filter({ visible: true });
  if (!await drillSize.waitFor({ timeout: 1_000 }).then(() => true, () => false)) {
    const inspection = toolbar("Inspection");
    const isOpen = await inspection.evaluate(node =>
      node.getAttribute("aria-pressed") === "true" || node.getAttribute("aria-selected") === "true" ||
      node.getAttribute("aria-expanded") === "true" || node.getAttribute("data-state") === "open");
    if (!isOpen) await inspection.click();
  }
  return drillSize;
}

/** 🛟 Commits a drill edit and captures the document that owns its mesh. */
export async function keepDrillEditForWorkshopRetry(page: Page): Promise<{ assertIdentity(): Promise<void>; assertEdit(): Promise<void> }> {
  const parent = page.locator('[data-surface-window-kind-id="process-workpiece"]:visible').first();
  const mesh = await verifyWorkpiece(page, "process-workpiece");
  const original = await mesh.getAttribute("data-meshes-json");
  const instance = await parent.getAttribute("data-surface-session-instance-id");
  assert.ok(instance && original, "No active Process document or workpiece to check");
  const drillSize = await selectDrillSize(page);
  const number = Number(await drillSize.inputValue());
  const updated = number * 1.25;
  assert.ok(Number.isFinite(updated) && updated !== number, "Expected editable nonzero drill size");
  await drillSize.fill(String(updated));
  await drillSize.press("Tab");
  await page.waitForFunction(({ instance, original }) => {
    const surfaces = document.querySelectorAll<HTMLElement>('[data-surface-window-kind-id="process-workpiece"]');
    return Array.from(surfaces).some(surface => {
      if (!surface.getClientRects().length || surface.dataset.surfaceSessionInstanceId !== instance) return false;
      const mesh = surface.querySelector("[data-meshes-json]")?.getAttribute("data-meshes-json");
      return mesh != null && mesh !== original;
    });
  }, { instance, original }, { timeout: 30_000 });
  const timeOrigin = await page.evaluate(() => performance.timeOrigin);
  const assertIdentity = async () => {
    assert.equal(await page.evaluate(() => performance.timeOrigin), timeOrigin, "Workshop retry reloaded the page");
    assert.equal(await parent.getAttribute("data-surface-session-instance-id"), instance, "Workshop retry replaced the open document");
  };
  return {
    assertIdentity,
    async assertEdit() {
      await assertIdentity();
      const size = await selectDrillSize(page);
      assert.ok(Math.abs(Number(await size.inputValue()) - updated) < 1e-8, "Workshop retry discarded the committed drill edit");
    },
  };
}

export async function verifyDrillSizeEdit(page: Page, verifyArchive = false): Promise<void> {
  const drillSize = await selectDrillSize(page);
  const mesh = await verifyWorkpiece(page, "process-workpiece");
  const original = await mesh.getAttribute("data-meshes-json");
  const value = await drillSize.inputValue();
  const updated = Number(value) * 1.25;
  if (!Number.isFinite(updated) || updated === Number(value)) throw Error("Expected editable nonzero drill size");
  const waitForMesh = (same: boolean) => page.waitForFunction(({ original, same }) => {
    const surfaces = document.querySelectorAll<HTMLElement>('[data-surface-window-kind-id="process-workpiece"] [data-meshes-json]');
    const current = Array.from(surfaces).find(surface => surface.getClientRects().length)?.getAttribute("data-meshes-json");
    return current != null && (current === original) === same;
  }, { original, same }, { timeout: 30_000 });
  await drillSize.fill(String(updated));
  await drillSize.press("Tab");
  await waitForMesh(false);
  await drillSize.fill(value);
  await drillSize.press("Tab");
  await waitForMesh(true);
  if (verifyArchive) {
    await drillSize.fill(String(updated));
    await drillSize.press("Tab");
    await waitForMesh(false);
    await verifyArchiveRoundTrip(page, updated);
  }
}

async function verifyArchiveRoundTrip(page: Page, expectedSize: number): Promise<void> {
  const surface = page.locator('[data-surface-window-kind-id="process-workpiece"]:visible').first();
  const prior = await surface.getAttribute("data-surface-session-instance-id");
  assert.ok(prior && Number.isSafeInteger(Number(prior)), "No active Editor document to export");
  const openCommand = async (label: string, command: string) => {
    await page.keyboard.press("Escape");
    await page.evaluate(() => {
      if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
      document.body.focus();
    });
    await page.keyboard.press("ControlOrMeta+p");
    await page.locator('[role="dialog"] [data-slot="command-input"]').first().fill(label);
    await page.locator('[data-command-item-id$="'+command+'"]').first().click();
  };
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 30_000 }),
    openCommand("Export Document", "editor.exportArtifactDocument"),
  ]);
  const bytes = await Bun.file(await download.path()).bytes();
  assert.ok(bytes.length > 0, "Editor exported an empty archive");
  const chooseImport = () => Promise.all([
    page.waitForEvent("filechooser", { timeout: 30_000 }),
    openCommand("Import Document", "editor.importArtifactDocument"),
  ]).then(([chooser]) => chooser);
  await (await chooseImport()).setFiles([]);
  assert.equal(await surface.getAttribute("data-surface-session-instance-id"), prior);
  const importStarted = await page.evaluate(() => performance.now());
  await (await chooseImport()).setFiles({
    name: download.suggestedFilename(), mimeType: "application/octet-stream", buffer: Buffer.from(bytes),
  });
  await page.waitForFunction(previous => Array.from(document.querySelectorAll<HTMLElement>(
    '[data-surface-window-kind-id="process-workpiece"][data-surface-session-instance-id]',
  )).some(node => node.getClientRects().length && node.dataset.surfaceSessionInstanceId !== previous), prior, { timeout: 60_000 });
  await verifyWorkpiece(page, "process-workpiece");
  const size = await selectDrillSize(page);
  assert.ok(Math.abs(Number(await size.inputValue()) - expectedSize) < 1e-8, "Restored drill size differs from the exported state");
  await page.waitForFunction(({ pluginId, instance, started }) =>
    (performance.getEntriesByName("semio.instance.lifecycle.retired", "mark") as PerformanceMark[]).some(mark =>
      mark.startTime >= started && mark.detail?.pluginId === pluginId && mark.detail?.instanceId === Number(instance)),
  { pluginId: "process", instance: prior, started: importStarted }, { timeout: 30_000 });
}

/** 🔍️ Exercises the parameter and assessment preview for the demo's installed saw. */
export async function verifyWorkshopInspection(page: Page): Promise<void> {
  const selector = '[role="treeitem"][id$="/machine:saw"]';
  await page.locator(selector).locator('[data-slot="tree-label"]').click({ timeout: 30_000 });
  await page.locator(selector + '[aria-selected="true"]').waitFor({ timeout: 30_000 });
  await page.getByText("ID: saw", { exact: true }).waitFor({ timeout: 30_000 });
  await page.getByText("Cut", { exact: true }).click();
  const kerf = page.getByRole("spinbutton", { name: "Kerf (mm)", exact: true });
  await kerf.waitFor();
  assert.equal(Number(await kerf.inputValue()), 50);
  assert.equal(await kerf.getAttribute("aria-valuemin"), "1");
  assert.equal(await kerf.getAttribute("aria-valuemax"), "500");
  const toolPreview = async (value: number, phase: string) => {
    try {
      await page.getByText(`Tool: ${value} × 500 × 500 mm`, { exact: true }).waitFor();
    } catch (error) {
      const current = await kerf.getAttribute("aria-valuenow", { timeout: 1_000 }).catch(() => null);
      throw new Error(`The ${phase} kerf preview did not reach ${value} mm (spinbutton: ${current})`, { cause: error });
    }
  };
  await toolPreview(50, "initial");
  await page.getByText("Rules: OK", { exact: true }).waitFor();
  await page.getByText("Duration: ≈ 4 s", { exact: true }).waitFor();
  await kerf.fill("60");
  await kerf.press("Enter");
  await toolPreview(60, "edited");
  await page.getByText("Rules: OK", { exact: true }).waitFor();
  await kerf.fill("50");
  await kerf.press("Tab");
  await toolPreview(50, "restored");
}

/** 🪚️ Exercises the editor's renderer-bound cut preview without committing a placement. */
export async function verifySawPlacementPreview(page: Page): Promise<number> {
  const mesh = await verifyWorkpiece(page, "process-workpiece");
  const canvas = mesh.locator("canvas").first();
  const bounds = await canvas.boundingBox();
  assert.ok(bounds && bounds.width >= 360 && bounds.height >= 360, "Workpiece preview has no visible canvas");
  const center = { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 };
  const clip = { x: Math.floor(center.x - 180), y: Math.floor(center.y - 180), width: 360, height: 360 };
  await page.mouse.move(center.x, center.y);
  const before = await captureWorkpiecePaint(page, clip);
  const toolbar = (name: string) => page.getByRole("tab", { name, exact: true })
    .or(page.getByRole("button", { name, exact: true })).filter({ visible: true }).first();
  const catalogue = toolbar("Catalogue");
  if (!(await catalogue.isVisible())) await toolbar("Artifact").click();
  const saw = page.getByRole("treeitem", { name: "Generic Saw — Cut", exact: true });
  if (!(await saw.isVisible())) await catalogue.click();
  const stockCatalogue = page.locator('[id$="/process3d-play-catalogue.stock"]');
  const stockBox = page.locator('[id$="/process3d-catalogue.stock-box"]');
  if (!(await stockBox.isVisible())) await stockCatalogue.getByText("Stock", { exact: true }).click();
  await stockBox.waitFor({ state: "visible" });
  await saw.hover();
  await saw.getByRole("button", { name: "Place capability", exact: true }).click();
  const active = page.getByText("Generic Saw · Cut", { exact: false }).first();
  await active.waitFor();
  const surface = '[data-window-instance-id="process-workpiece"][data-engagement-preview-json]';
  await page.mouse.move(center.x, center.y);
  await page.waitForFunction(selector => {
    const host = document.querySelector<HTMLElement>(selector);
    if (!host) return false;
    const items = JSON.parse(host.dataset.engagementPreviewJson ?? "[]") as {
      kind: string; role: string; state: string; from?: number[]; to?: number[];
    }[];
    const point = (coordinates?: number[]) => coordinates?.length === 3 && coordinates.every(Number.isFinite);
    return items.length > 0 && items.every(item =>
      item.kind === "segment" && item.role === "cut" && item.state === "ok" && point(item.from) && point(item.to));
  }, surface, { timeout: 15_000 });
  const preview = await captureWorkpiecePaint(page, clip);
  const sawId = await saw.getAttribute("id");
  assert.ok(sawId, "Catalogue cut row has no identity");
  await canvas.focus();
  await page.keyboard.press("Escape");
  const ghost = page.locator(surface);
  await page.waitForFunction(({ selector, sawId }) =>
    !document.querySelector(selector) || !document.getElementById(sawId)?.getClientRects().length,
  { selector: surface, sawId }, { timeout: 10_000 });
  if (await ghost.count()) {
    await canvas.focus();
    await page.keyboard.press("Escape");
  }
  await ghost.waitFor({ state: "detached", timeout: 15_000 });
  await active.waitFor({ state: "hidden" });
  const after = await captureWorkpiecePaint(page, clip);
  const pixels = await transientPreviewPixels(page, [before, preview, after]);
  assert.ok(pixels >= 16, `Workpiece placement changed only ${pixels} pixels during preview`);
  return pixels;
}


/** 🪚️ Commits a cut, verifies its undo and redo against the full mesh payload, then restores the document. */
export async function verifySawCutHistory(page: Page): Promise<void> {
  const mesh = await verifyWorkpiece(page, "process-workpiece");
  const canvas = mesh.locator("canvas").first();
  const baseline = await mesh.getAttribute("data-meshes-json");
  assert.ok(baseline, "Workpiece has no baseline mesh payload");
  const toolbar = (name: string) => page.getByRole("tab", { name, exact: true })
    .or(page.getByRole("button", { name, exact: true })).filter({ visible: true }).first();
  const catalogue = toolbar("Catalogue");
  if (!(await catalogue.isVisible())) await toolbar("Artifact").click();
  const saw = page.getByRole("treeitem", { name: "Generic Saw — Cut", exact: true });
  if (!(await saw.isVisible())) await catalogue.click();
  await saw.hover();
  await saw.getByRole("button", { name: "Place capability", exact: true }).click();
  await page.getByText("Generic Saw · Cut", { exact: false }).first().waitFor();
  const bounds = await canvas.boundingBox();
  assert.ok(bounds && bounds.width >= 360 && bounds.height >= 360, "Workpiece has no visible placement canvas");
  await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
  const waitForMesh = async (expected: string, equal: boolean) => page.waitForFunction(({ expected, equal }) => {
    const surface = Array.from(document.querySelectorAll<HTMLElement>('[data-surface-window-kind-id="process-workpiece"] [data-meshes-json]')).find(node => node.getClientRects().length);
    const value = surface?.getAttribute("data-meshes-json");
    return value != null && (value === expected) === equal;
  }, { expected, equal }, { timeout: 30_000 });
  await waitForMesh(baseline, false);
  const cut = await mesh.getAttribute("data-meshes-json");
  assert.ok(cut && cut !== baseline, "Cut did not change the mesh payload");
  await canvas.focus();
  await page.keyboard.press("ControlOrMeta+z");
  await waitForMesh(baseline, true);
  await canvas.focus();
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await waitForMesh(cut, true);
  await canvas.focus();
  await page.keyboard.press("ControlOrMeta+z");
  await waitForMesh(baseline, true);
}

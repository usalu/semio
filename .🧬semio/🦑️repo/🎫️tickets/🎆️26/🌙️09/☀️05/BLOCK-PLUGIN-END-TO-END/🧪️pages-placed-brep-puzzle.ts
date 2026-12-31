import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { chromium, type Locator, type Page } from "playwright";
import { placedBrepHandoffFixture } from "./🧪️placed-brep-handoff-fixture.ts";
import { savedDocumentReceipt } from "./🧪️browser-saved-document.ts";

const routes = [
  { app: "puzzle3d", window: "puzzle3d-main", env: "SEMIO_STORED_MESH_PUZZLE3D" },
  { app: "puzzle5d", window: "puzzle5d-3d", board: "puzzle5d-2d", env: "SEMIO_STORED_MESH_PUZZLE5D" },
] as const;

async function action(page: Page, world: Locator, query: string, verb: string): Promise<Locator> {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await palette.getByRole("combobox").fill(query);
  const control = palette.locator(`[data-command-item-id="${verb}"], [data-command-item-id$=".${verb}"]`).first();
  await control.waitFor({ timeout: 15_000 });
  return control;
}

async function mount(page: Page, url: URL, selector: string): Promise<Locator> {
  assert.ok((await page.goto(url.href))?.ok());
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch], [data-semio-browser-document-opening]").first()
    .waitFor({ state: "hidden", timeout: 45_000 });
  const world = page.locator(selector).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  return world;
}

async function importPlaced(page: Page, world: Locator, buffer: Buffer, name: string): Promise<void> {
  const button = await action(page, world, "Import", "openImportSnapshot");
  const choose = page.waitForEvent("filechooser", { timeout: 25_000 });
  void choose.catch(() => undefined);
  const retry = page.getByRole("button", { name: "Try again", exact: true });
  const retryVisible = retry.waitFor({ timeout: 8_000 }).then(() => true, () => false);
  await button.click();
  if (await Promise.race([choose.then(() => false), retryVisible])) await retry.click();
  await (await choose).setFiles({ buffer, name, mimeType: "model/gltf-binary" });
}

async function exactPlacement(page: Page, selector: string, board: string | null, address: string, baseline: string[], identifier?: string): Promise<string> {
  const handle = await page.waitForFunction(({ selector, board, address, baseline, identifier }) => {
    const node = document.querySelector(selector);
    const meshes: { id: string; url: string }[] = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]");
    const instances: { id: string; meshId: string; provisional?: boolean }[] = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]");
    const mesh = meshes.find(entry => entry.url === address);
    const placed = mesh && instances.filter(entry => entry.meshId === mesh.id && !entry.provisional &&
      !baseline.includes(entry.id) && (!identifier || entry.id === identifier));
    const placement = placed?.length === 1 ? placed[0] : undefined;
    if (!placement) return false;
    if (board !== null) {
      const positions = JSON.parse(document.querySelector(board)?.getAttribute("data-board-positions-json") ?? "{}");
      if (!Object.hasOwn(positions, placement.id)) return false;
    }
    return placement.id;
  }, { selector, board, address, baseline, identifier }, { timeout: 30_000 });
  const id = await handle.jsonValue();
  assert.ok(typeof id === "string" && id.length > 0);
  return id;
}

async function meshReady(world: Locator): Promise<void> {
  const pending = world.locator('[data-slot="world-mesh-loading"][data-pending-meshes="0"]');
  await world.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await pending.waitFor({ state: "attached", timeout: 30_000 });
  assert.equal(await world.locator('[data-slot="world-mesh-failed"]').getAttribute("data-failed-meshes"), "0");
  assert.equal(await world.locator('[data-slot="world-mesh-cancelled"]').getAttribute("data-cancelled-meshes"), "0");
}

async function library(page: Page, world: Locator): Promise<Locator> {
  await (await action(page, world, "Documents", "documents.show")).click();
  const panel = page.locator("[data-semio-document-library]");
  await panel.waitFor({ timeout: 30_000 });
  return panel;
}

if (process.argv[2] === "--fixture-only") {
  const bytes = await placedBrepHandoffFixture();
  console.log(JSON.stringify({ meshBytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") }));
  process.exit(0);
}
const block = new URL(process.argv[2] ?? "");
assert.equal(block.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const { mountedBlockBrepGlb } = await import("./🧪️mounted-block-brep-glb.ts");
  const fixtures = [];
  for (const producer of ["block3d", "block5d"] as const) {
    const file = await mountedBlockBrepGlb(browser, block, producer);
    fixtures.push({ ...file, producer, source: "data:model/gltf-binary;base64," + file.bytes.toString("base64") });
  }
  assert.notEqual(fixtures[0]!.source, fixtures[1]!.source);
  for (const route of routes) {
    const url = new URL(process.env[route.env] ?? "");
    assert.equal(url.hostname, "127.0.0.1");
    assert.notEqual(url.origin, block.origin);
    url.searchParams.set("plugin", route.app);
    const selector = `[data-slot="window"][id="${route.window}"] [data-instances-json]`;
    const board = "board" in route ? '[data-slot="window"][id="' + route.board + '"] [data-board-positions-json]' : null;
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
    try {
      const errors: string[] = [];
      const page = await context.newPage();
      page.on("pageerror", error => errors.push(error.message));
      const world = await mount(page, url, selector);
      if (board) await page.locator(board).waitFor({ timeout: 45_000 });
      let saved = await savedDocumentReceipt(page, []);
      const baseline = await world.evaluate(view =>
        JSON.parse(view.getAttribute("data-instances-json") ?? "[]").map((row: { id: string }) => row.id) as string[]);
      const placements = [];
      for (const { bytes, source, name, producer } of fixtures) {
        await importPlaced(page, world, bytes, name);
        const id = await exactPlacement(page, selector, board, source, baseline);
        placements.push({ id, source, name, producer, bytes: bytes.length });
        saved = await savedDocumentReceipt(page, [], saved);
        await meshReady(world);
      }
      assert.equal(new Set(placements.map(part => part.id)).size, fixtures.length);

      const documents = await library(page, world);
      await documents.locator('[data-semio-action="create"]').click({ timeout: 15_000 });
      await documents.waitFor({ state: "hidden", timeout: 30_000 });
      await page.waitForFunction(id => localStorage.getItem("semio-local-documents:last") !== id,
        saved.id, { timeout: 30_000 });
      const blank = await savedDocumentReceipt(page, []);
      assert.notEqual(blank.id, saved.id);
      await page.close();

      const fresh = await context.newPage();
      fresh.on("pageerror", error => errors.push(error.message));
      const restored = await mount(fresh, url, selector);
      assert.equal((await savedDocumentReceipt(fresh, [])).id, blank.id);
      const panel = await library(fresh, restored);
      await context.setOffline(true);
      await fresh.waitForFunction(() => !navigator.onLine);
      const row = panel.locator('[data-semio-document-id=' + JSON.stringify(saved.id) + ']');
      await row.locator('[data-semio-action="open"]').click({ timeout: 15_000 });
      await panel.waitFor({ state: "hidden", timeout: 30_000 });
      await fresh.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
      for (const { id, source } of placements) {
        assert.equal(await exactPlacement(fresh, selector, board, source, baseline, id), id);
      }
      const reopened = await savedDocumentReceipt(fresh, []);
      assert.equal(reopened.id, saved.id);
      assert.ok(reopened.revision >= saved.revision);
      await meshReady(restored);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ puzzle: route.app, document: saved.id, revision: reopened.revision, offline: true,
        placements: placements.map(({ id, name, producer, bytes }) => ({ id, name, producer, exactMeshBytes: bytes })) }));
    } finally { await context.close(); }
  }
} finally { await browser.close(); }

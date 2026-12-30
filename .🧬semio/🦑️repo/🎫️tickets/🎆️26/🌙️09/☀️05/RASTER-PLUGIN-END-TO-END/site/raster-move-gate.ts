import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-move.fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
type Layer = { id: string; name: string; imageKey?: string };
const composite = "[data-surface-id$=\":raster-composite\"]";
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

async function image(layer: typeof fixture.lower): Promise<Buffer> {
  const [width, height] = layer.size;
  return sharp({ create: { width: width!, height: height!, channels: 4, background: { r: layer.rgba[0]!, g: layer.rgba[1]!, b: layer.rgba[2]!, alpha: 1 } } }).png().toBuffer();
}

/** 🎨️ Independently composites the two opaque centered fixtures with Sharp. */
export async function moveOracle(dx: number): Promise<Buffer> {
  const [width, height] = fixture.canvas;
  const overlay = await Promise.all([fixture.lower, fixture.upper].map(async (layer, index) => {
    const [w, h] = layer.size;
    return { input: await image(layer), left: (width! - w!) / 2 + (index ? dx : 0), top: (height! - h!) / 2 };
  }));
  return sharp({ create: { width: width!, height: height!, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite(overlay).raw().toBuffer();
}

/** 🎯️ The packed Move command moves the chosen top layer only, and Undo restores all pixels. */
export async function verifyRasterMove(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const stack = async (): Promise<Layer[]> => JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]");
  const keys = async () => (await stack()).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const importLayer = async (layer: typeof fixture.lower): Promise<Layer> => {
    const before = await keys(), bytes = await image(layer);
    const delivered = await page.evaluate(async ({ base64, name }) => {
      const picked = await (window as any).__h.pick("Import Image");
      if (picked !== "ok") return picked;
      const data = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
      return (window as any).__h.give(new Blob([data], { type: "image/png" }), name);
    }, { base64: bytes.toString("base64"), name: layer.name });
    assert.equal(delivered, `fed ${layer.name} ${bytes.length}`);
    await gate.waitForImport(page, before);
    const added = (await stack()).filter(item => item.imageKey && !before.includes(item.imageKey));
    assert.equal(added.length, 1, "Each import must create exactly one layer");
    return added[0]!;
  };
  const lower = await importLayer(fixture.lower), upper = await importLayer(fixture.upper);
  assert.notEqual(lower.id, upper.id, "The two visible layers have distinct identities");
  const [width, height] = fixture.canvas;
  const before = await gate.exportPixels(page);
  assert.deepEqual([before.info.width, before.info.height, before.info.channels], [width, height, 4]);
  assert.ok(before.data.equals(await moveOracle(0)), "The source layers must match the independent exact composite");
  const artifact = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  const rows = page.locator(`[role="treeitem"][id$=${JSON.stringify(upper.id)}]`).filter({ visible: true });
  if (!(await rows.first().isVisible())) await artifact.press("Enter");
  await rows.first().waitFor({ timeout });
  assert.equal(await rows.count(), 1, "The upper layer has one tree row with its exact identity");
  await rows.first().press("Enter");
  await rows.first().and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  await editor.focus(); await page.keyboard.press("q");
  await surface.and(page.locator("[data-scene-utility=transformMove]:not([data-tool-transition])")).waitFor({ timeout });
  const move = surface.getByRole("application", { name: "Move", exact: true });
  await move.focus();
  const history = page.locator("[data-history-json]").filter({ visible: true }).first();
  const initial = JSON.parse(await history.getAttribute("data-history-json") ?? "null") as { cursor: number };
  assert.ok(Number.isSafeInteger(initial?.cursor), "The history cursor must be observable");
  const trace = await page.evaluateHandle(() => {
    const events: { trusted: boolean; target: boolean; key: string }[] = [];
    const record = (event: KeyboardEvent) => { if (event.key === "ArrowRight") events.push({ trusted: event.isTrusted, target: event.target instanceof Element && !!event.target.closest("[data-paint2d-transform=transformMove]"), key: event.key }); };
    document.addEventListener("keydown", record, true);
    return { events, stop: () => document.removeEventListener("keydown", record, true) };
  });
  const waitCursor = async (cursor: number) => {
    const handle = await page.waitForFunction(value => { const node = [...document.querySelectorAll("[data-history-json]")].find(element => element.getClientRects().length > 0); return JSON.parse(node?.getAttribute("data-history-json") ?? "null")?.cursor === value; }, cursor, { timeout, polling: 250 });
    await handle.dispose();
  };
  try {
    await page.keyboard.press("ArrowRight");
    assert.ok((await trace.evaluate(value => value.events)).some(event => event.trusted && event.target), "A trusted ArrowRight must reach Move");
    await waitCursor(initial.cursor + 1);
    const moved = await gate.exportPixels(page);
    assert.deepEqual(moved.info, before.info);
    assert.ok(moved.data.equals(await moveOracle(fixture.delta[0]!)), "The upper layer must move one pixel while the lower stays in place");
    const ids = (await stack()).map(layer => layer.id);
    assert.ok(ids.includes(lower.id) && ids.includes(upper.id), "Both layer identities must survive the move");
    await move.focus(); await page.keyboard.press("ControlOrMeta+z"); await waitCursor(initial.cursor);
    const undone = await gate.exportPixels(page);
    assert.deepEqual(undone.info, before.info);
    assert.ok(undone.data.equals(before.data), "Undo must restore every source pixel");
  } finally { await trace.evaluate(value => value.stop()).catch(() => {}); await trace.dispose(); }
  console.log("Passed packed Move nudge and exact layer-preserving Undo");
}

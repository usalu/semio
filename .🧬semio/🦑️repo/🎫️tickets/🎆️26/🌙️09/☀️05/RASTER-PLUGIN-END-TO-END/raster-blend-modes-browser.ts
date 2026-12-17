import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import type { Locator, Page } from "playwright";
import sharp from "sharp";

type RasterPng = { data: Buffer; info: { width: number; height: number } };
type Layer = { id: string; imageKey?: string; blendMode?: string };
type Action = (page: Page, id: string) => Promise<unknown>;
type Export = (page: Page) => Promise<RasterPng>;

export async function verifyRasterBlendModes(page: Page, surface: Locator, original: RasterPng, source: RasterPng, action: Action, png: Export) {
  const fixture = JSON.parse(await readFile(new URL("./raster-blend-modes.fixture.json", import.meta.url), "utf8")) as {
    upper: [number, number, number, number];
    modes: Record<string, [string, string]>;
  };
  const lower = Array.from(source.data.subarray(0, 4));
  for (let i = 0; i < source.data.length; i += 4) assert.deepEqual(Array.from(source.data.subarray(i, i + 4)), lower);
  const stack = (): Promise<Layer[]> => surface.evaluate(element => JSON.parse(element.getAttribute("data-layers-json") ?? "[]"));
  const old = await stack();
  const raw = { width: source.info.width, height: source.info.height, channels: 4 as const };
  const pixels = Buffer.alloc(raw.width * raw.height * 4);
  for (let i = 0; i < pixels.length; i += 4) pixels.set(fixture.upper, i);
  const upperPng = await sharp(pixels, { raw }).png().toBuffer();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), action(page, "importPng")]);
  await chooser.setFiles({ name: "raster-blend-upper.png", mimeType: "image/png", buffer: upperPng });
  await page.waitForFunction(({ prior }) => Array.from(document.querySelectorAll('[data-view-mode="composite"][data-layers-json]')).some(element =>
    JSON.parse(element.getAttribute("data-layers-json") ?? "[]").some((layer: Layer) => !prior.includes(layer.id) && layer.imageKey)),
    { prior: old.map(layer => layer.id) }, { timeout: 60_000 });
  const upper = (await stack()).find(item => !old.some(layer => layer.id === item.id));
  assert(upper?.imageKey, "The upper chooser import must publish its own nonempty layer.");
  const exported = await png(page);
  const expectedFor = (value: readonly number[]) => {
    const expected = Buffer.from(original.data);
    for (let i = 0; i < expected.length; i += 4) if (expected[i + 3] === 255) expected.set(value, i);
    return expected;
  };
  assert.deepEqual(exported.data, expectedFor(fixture.upper), "Normal must show exactly the distinct upper color everywhere it overlaps.");
  const artifact = page.getByRole("tab", { name: "Artifact", exact: true })
    .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  const row = page.getByRole("treeitem").and(page.locator("[id=" + JSON.stringify("panel:framework.panel.artifact/" + upper.id) + "]"));
  if (!(await row.isVisible())) await artifact.click();
  await row.click();
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ state: "visible", timeout: 15_000 });
  await artifact.click();

  const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
  const setInspection = async (open: boolean) => {
    if ((await inspection.getAttribute("aria-pressed") === "true") !== open) await inspection.click();
  };
  const waitMode = (mode: string) => surface.evaluate(async (element, { id, mode }) => {
    const until = performance.now() + 30_000;
    while (performance.now() < until) {
      const current = JSON.parse(element.getAttribute("data-layers-json") ?? "[]").find((layer: Layer) => layer.id === id);
      if (current?.blendMode === mode) return;
      await new Promise(resolve => setTimeout(resolve, 125));
    }
    throw Error("Upper layer mode did not settle: " + mode);
  }, { id: upper.id, mode });
  const failures: string[] = [];
  const results = new Map<string, Buffer>([["normal", exported.data]]);
  for (const [mode, [canvasMode, label]] of Object.entries(fixture.modes)) {
    if (mode === "normal") continue;
    const rgba = await page.evaluate(({ lower, upper, canvasMode }) => {
      const [back, top] = Array.from({ length: 2 }, () => {
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = 1;
        return canvas.getContext("2d", { willReadFrequently: true })!;
      });
      back.putImageData(new ImageData(Uint8ClampedArray.from(lower), 1, 1), 0, 0);
      top.putImageData(new ImageData(Uint8ClampedArray.from(upper), 1, 1), 0, 0);
      back.globalCompositeOperation = canvasMode as GlobalCompositeOperation;
      if (back.globalCompositeOperation !== canvasMode) throw Error("Independent canvas does not implement " + canvasMode);
      back.drawImage(top.canvas, 0, 0);
      return Array.from(back.getImageData(0, 0, 1, 1).data);
    }, { lower, upper: fixture.upper, canvasMode });
    await setInspection(true);
    const input = page.locator('[id$=".blendMode.input"]:visible').first();
    if (await input.evaluate(node => node.tagName === "SELECT")) await input.selectOption(mode);
    else {
      await input.click();
      await page.getByRole("option", { name: new RegExp("^" + label + "$", "i") }).click();
    }
    await waitMode(mode);
    await setInspection(false);
    const result = await png(page);
    const expected = expectedFor(rgba);
    let differing = 0;
    let maximumDelta = 0;
    let sample: number[] = [];
    assert.equal(result.data.length, expected.length);
    for (let i = 0; i < expected.length; i++) {
      const delta = Math.abs(expected[i]! - result.data[i]!);
      maximumDelta = Math.max(maximumDelta, delta);
      const tolerance = i % 4 === 3 || expected[i - i % 4 + 3] === 0 ? 0 : 2;
      if (delta > tolerance) {
        if (sample.length === 0) {
          const pixel = i - i % 4;
          sample = [...result.data.subarray(pixel, pixel + 4), ...expected.subarray(pixel, pixel + 4)];
        }
        differing++;
      }
    }
    console.log("[BLEND]", mode, { rgba, differing, maximumDelta, sample });
    results.set(mode, result.data);
    if (differing) failures.push(mode);
  }
  await action(page, "undo");
  await waitMode("color");
  assert.deepEqual((await png(page)).data, results.get("color"), "Undo must restore the exact previous color composite.");
  await action(page, "redo");
  await waitMode("luminosity");
  assert.deepEqual((await png(page)).data, results.get("luminosity"), "Redo must restore the exact luminosity composite.");
  assert.deepEqual(failures, [], "Modes outside independent Canvas quantization tolerance.");
}

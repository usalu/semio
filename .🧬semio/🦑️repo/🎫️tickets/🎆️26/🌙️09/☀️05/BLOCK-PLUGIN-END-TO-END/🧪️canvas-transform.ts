import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";

type CanvasTransformWitness = { x: number; y: number; zoom: number };

export async function watchCanvasTransform(page: Page, surfaceId: string): Promise<void> {
  await page.addInitScript(({ surfaceId }) => {
    const source = CanvasRenderingContext2D.prototype;
    const clear = source.clearRect;
    const scale = source.scale;
    const frame = new WeakSet<CanvasRenderingContext2D>();
    const transforms = new WeakMap<HTMLCanvasElement, CanvasTransformWitness>();
    Object.defineProperty(globalThis, "semioTestCanvasTransforms", { value: transforms });
    source.clearRect = function (x, y, width, height) {
      if (x === 0 && y === 0 && width === this.canvas.width && height === this.canvas.height && this.canvas.closest("[data-surface-id]")?.getAttribute("data-surface-id") === surfaceId) frame.add(this);
      return clear.call(this, x, y, width, height);
    };
    source.scale = function (x, y) {
      scale.call(this, x, y);
      if (!frame.delete(this)) return;
      const transform = this.getTransform();
      const bounds = this.canvas.getBoundingClientRect();
      if (bounds.width <= 0 || bounds.height <= 0) return;
      const deviceRatio = this.canvas.width / bounds.width;
      const zoom = transform.a / deviceRatio;
      transforms.set(this.canvas, { x: (bounds.width / 2 - transform.e / deviceRatio) / zoom, y: (bounds.height / 2 - transform.f / deviceRatio) / zoom, zoom });
    };
  }, { surfaceId });
}

export async function readCanvasTransform(page: Page, surfaceId: string): Promise<CanvasTransformWitness | null> {
  return page.evaluate(({ surfaceId }) => {
    const values = (globalThis as typeof globalThis & { semioTestCanvasTransforms?: WeakMap<HTMLCanvasElement, CanvasTransformWitness> }).semioTestCanvasTransforms;
    const host = Array.from(document.querySelectorAll("[data-surface-id]")).find(element => element.getAttribute("data-surface-id") === surfaceId && element.getBoundingClientRect().width > 0);
    const canvas = host?.querySelector("canvas");
    return canvas ? values?.get(canvas) ?? null : null;
  }, { surfaceId });
}

export async function panVisibleCanvas(page: Page, canvas: Locator, dx: number, dy: number, steps: number) {
  const bounds = await canvas.boundingBox();
  assert.ok(bounds && bounds.width > 0 && bounds.height > 0);
  const target = await canvas.evaluate((element, { bounds, dx, dy }) => {
    const fractions = [0.35, 0.45, 0.55, 0.25, 0.65, 0.12, 0.75];
    const sample = [];
    for (const fx of fractions) for (const fy of fractions) {
      const x = bounds.x + bounds.width * fx, y = bounds.y + bounds.height * fy;
      const at = document.elementFromPoint(x, y), end = document.elementFromPoint(x + dx, y + dy);
      if (at === element && end === element) return { start: { x, y }, sample };
      if (sample.length < 8) sample.push({ x, y, top: at && [at.tagName, at.getAttribute("class"), Array.from(at.attributes, attr => attr.name)] });
    }
    return { start: null, sample };
  }, { bounds, dx: dx, dy: dy });
  const start = target.start;
  assert.ok(start, JSON.stringify(target.sample));
  for (let drag = 0; drag < steps; drag += 1) {
    await page.mouse.move(start.x, start.y);
    await page.mouse.down({ button: "middle" });
    await page.mouse.move(start.x + dx, start.y + dy, { steps: 12 });
    await page.mouse.up({ button: "middle" });
  }
  return bounds;
}

/** 🔬️ Renders the golden SVG (Skia) and PDF (PDF.js) exports of the drawing kernel and reads the pixels the fixture promises. */
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "../🧫️fixtures/scene-style.json" with { type: "json" };
import schema from "../🧫️fixtures/scene-style.schema.json" with { type: "json" };

const require = createRequire(import.meta.url);
const canvas = require("@napi-rs/canvas");
for (const name of ["DOMMatrix", "ImageData", "Path2D"]) {
  if (!(name in globalThis)) Object.defineProperty(globalThis, name, { value: canvas[name], configurable: true });
}
const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");
pdfjs.GlobalWorkerOptions.workerSrc = pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.worker.mjs")).href;

type Probe = { at: number[]; rgba: number[] };

/** 📦️ The `viewBox` of an exported SVG as `[x, y, width, height]`. */
const viewBox = (svg: string) => svg.match(/viewBox="([^"]+)"/)![1]!.split(" ").map(Number) as [number, number, number, number];

function mismatches(context: { getImageData(x: number, y: number, width: number, height: number): { data: ArrayLike<number> } }, origin: number[], probes: Probe[]): string[] {
  return probes.flatMap(({ at, rgba }) => {
    const pixel = Array.from(context.getImageData(Math.floor(at[0]! - origin[0]!), Math.floor(at[1]! - origin[1]!), 1, 1).data);
    const close = rgba[3] === 0 ? pixel[3]! <= fixture.tolerance : rgba.every((value, channel) => Math.abs(value - pixel[channel]!) <= fixture.tolerance);
    return close ? [] : [`at ${at.join(",")} expected ${rgba.join(",")} got ${pixel.join(",")}`];
  });
}

test("the scene style fixture matches its schema", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(fixture) ? [] : validate.errors).toEqual([]);
});

for (const row of fixture.cases) {
  test(`SVG export paints ${row.name}`, async () => {
    const [x, y, width, height] = viewBox(row.svg);
    const context = canvas.createCanvas(width, height).getContext("2d");
    context.drawImage(await canvas.loadImage(Buffer.from(row.svg)), 0, 0);
    expect(mismatches(context, [x, y], row.probes)).toEqual([]);
  });

  test(`PDF export paints ${row.name}`, async () => {
    const [x, y, width, height] = viewBox(row.svg);
    const task = pdfjs.getDocument({ data: new TextEncoder().encode(row.pdf), standardFontDataUrl: require.resolve("pdfjs-dist/package.json").replace("package.json", "standard_fonts/") });
    try {
      const page = await (await task.promise).getPage(1);
      expect(page.view).toEqual([0, 0, width, height]);
      const target = canvas.createCanvas(width, height);
      const context = target.getContext("2d");
      await page.render({ canvas: target, canvasContext: context, viewport: page.getViewport({ scale: 1 }), background: "rgba(0,0,0,0)" }).promise;
      expect(mismatches(context, [x, y], row.probes)).toEqual([]);
      if ("text" in row) expect((await page.getTextContent()).items.map(item => ("str" in item ? item.str : "")).join("")).toBe(row.text as string);
    } finally {
      await task.destroy();
    }
  });
}

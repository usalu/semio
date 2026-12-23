/** 🎨️ Kernel-shaped scenes paint like their authored SVG references: `@napi-rs/canvas` runs the painter, `sharp` (librsvg) is the third-party oracle. */
import { createCanvas, GlobalFonts, Path2D as NativePath } from "@napi-rs/canvas";
import Ajv2020 from "ajv/dist/2020.js";
import { resolve } from "node:path";
import sharp from "sharp";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { drawingSceneToSvgMarkup, paintDrawingScene, type DrawingScene } from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🎨️painting/🔣️.json";

const TOLERANCE = 3;
const FONTS = resolve(import.meta.dirname, "../../../🖼️assets/🔤️fonts");
const FAMILIES = [
  ["Anta", "🚀️anta"],
  ["Kelly Slab", "🧱️kelly-slab"],
  ["Share Tech Mono", "⌨️share-tech-mono"],
] as const;

const validate = new Ajv2020({ strict: true }).compile(schema);
const scenes = fixture.cases as unknown as readonly { name: string; scene: DrawingScene; svg: string; samples: { at: number[]; rgba: number[] }[] }[];

const painted = (scene: DrawingScene) => {
  const canvas = createCanvas(scene.width, scene.height);
  const ctx = canvas.getContext("2d");
  paintDrawingScene(ctx as unknown as CanvasRenderingContext2D, scene);
  return ctx.getImageData(0, 0, scene.width, scene.height).data;
};
const rasterized = async (svg: string) => new Uint8Array(await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer());
const expectPixel = (data: ArrayLike<number>, width: number, at: number[], rgba: number[], label: string) => {
  const index = (at[1]! * width + at[0]!) * 4;
  const actual = [0, 1, 2, 3].map((channel) => data[index + channel]!);
  if (rgba[3] === 0) expect(actual[3], `${label} ${at}`).toBeLessThanOrEqual(TOLERANCE);
  else actual.forEach((value, channel) => expect(Math.abs(value - rgba[channel]!), `${label} ${at} ${actual}`).toBeLessThanOrEqual(TOLERANCE));
};

const previous = globalThis.Path2D;
beforeAll(() => {
  globalThis.Path2D = NativePath as unknown as typeof Path2D;
  for (const [family, folder] of FAMILIES) expect(GlobalFonts.registerFromPath(resolve(FONTS, folder, "🏛️latin/📖️regular/🔤️outline.ttf"), family)).toBeTruthy();
});
afterAll(() => {
  globalThis.Path2D = previous;
});

describe("kernel scene painting", () => {
  for (const row of scenes)
    it(row.name, async () => {
      expect(validate(row.scene), JSON.stringify(validate.errors)).toBe(true);
      const { width, height } = row.scene;
      const reference = await rasterized(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${row.svg}</svg>`);
      const canvas = painted(row.scene);
      const markup = await rasterized(drawingSceneToSvgMarkup(row.scene));
      for (const sample of row.samples) {
        expectPixel(reference, width, sample.at, sample.rgba, "oracle");
        expectPixel(canvas, width, sample.at, sample.rgba, "canvas");
        expectPixel(markup, width, sample.at, sample.rgba, "markup");
      }
    });

  const text = (node: object, extra: object = {}): DrawingScene => ({ width: 160, height: 64, nodes: [{ transform: [1, 0, 0, 1, 0, 0], node: { kind: "text", x: 4, y: 24, content: "Wide iii\nMMM", size: 20, ...node }, fill: { kind: "solid", color: [0, 0, 0, 1] }, opacity: 1, ...extra } as never] });
  const direct = (family: string) => {
    const canvas = createCanvas(160, 64);
    const ctx = canvas.getContext("2d");
    ctx.font = `20px "${family}"`;
    ctx.fillStyle = "#000";
    ctx.fillText("Wide iii", 4, 24);
    ctx.fillText("MMM", 4, 24 + 20 * 1.2);
    return Buffer.from(ctx.getImageData(0, 0, 160, 64).data);
  };

  for (const [family] of FAMILIES)
    it(`paints text in the authored family ${family}`, () => {
      const scene = text({ family });
      expect(validate(scene), JSON.stringify(validate.errors)).toBe(true);
      expect(Buffer.from(painted(scene)).equals(direct(family))).toBe(true);
      expect(direct(family).equals(direct("sans-serif"))).toBe(false);
    });

  it("leaves text without a fill unpainted, as the kernel export does", () => {
    expect(painted(text({ family: "Anta" }, { fill: undefined })).some((value) => value !== 0)).toBe(false);
    expect(drawingSceneToSvgMarkup(text({ family: "Anta" }, { fill: undefined }))).toContain('fill="none"');
  });

  it("places anchored text on the authored baseline", () => {
    const scene = text({ family: "Anta", x: 80, anchor: "middle", baseline: "top", content: "Wide" });
    const canvas = createCanvas(160, 64);
    const ctx = canvas.getContext("2d");
    ctx.font = '20px "Anta"';
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    ctx.fillStyle = "#000";
    ctx.fillText("Wide", 80, 24);
    expect(validate(scene), JSON.stringify(validate.errors)).toBe(true);
    expect(Buffer.from(painted(scene)).equals(Buffer.from(ctx.getImageData(0, 0, 160, 64).data))).toBe(true);
    expect(drawingSceneToSvgMarkup(scene)).toContain('text-anchor="middle" dominant-baseline="text-before-edge"');
  });

  it("refuses text fields no producer of the contract declares", () => {
    for (const extra of [{ font: "Anta" }, { weight: 700 }]) expect(validate(text({ family: "Anta", ...extra }))).toBe(false);
  });

  it("writes text, its family and its escaped content into the markup", () => {
    const markup = drawingSceneToSvgMarkup(text({ family: "Share Tech Mono", content: "A<B&C" }));
    expect(markup).toContain('font-family="Share Tech Mono"');
    expect(markup).toContain("A&lt;B&amp;C</text>");
  });
});

/** 🧪️ The shared content vectors judged by third parties: Ajv for the content schema, sharp (librsvg) for the shapes, and
 * opentype.js over the shipped font files with sharp for the text. Rust `🖼️content-render` answers the same expectations. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";
import opentype from "opentype.js";
import sharp from "sharp";
import schema from "../../🧬️schema/🔤️content/🔣️.json";
import { rasterContentFault, type RasterLayerContent, type RasterShape, type RasterTextContent } from "../../🧬️schema/🔤️content/🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

const framework = resolve(import.meta.dir, "../../../../../../../../../../../🧰️framework/🔨️modules");
const assets = resolve(framework, "🖼️assets/🔤️fonts");
const fonts: Record<string, string> = {
  anta: resolve(assets, "🚀️anta/🏛️latin/📖️regular/🔤️outline.ttf"),
  kellySlab: resolve(assets, "🧱️kelly-slab/🏛️latin/📖️regular/🔤️outline.ttf"),
  shareTechMono: resolve(assets, "⌨️share-tech-mono/🏛️latin/📖️regular/🔤️outline.ttf"),
  libertinusSerif: resolve(framework, "📚️compiler/🌍️world/🔤️fonts/📖️LibertinusSerif-Regular.otf"),
  libertinusSerifItalic: resolve(framework, "📚️compiler/🌍️world/🔤️fonts/🖋️LibertinusSerif-Italic.otf"),
};

type Expected = { offset: number[]; size: number[]; area: number; areaTolerance: number; pixels?: { at: number[]; rgba: number[] }[] };
type Row = { id: string; content: RasterLayerContent; expected: Expected };
const renders = fixture.renders as unknown as Row[];

function element(shape: RasterShape, paint: string): string {
  if (shape.kind === "rectangle") return `<rect x="${shape.x}" y="${shape.y}" width="${shape.width}" height="${shape.height}" ${paint}/>`;
  if (shape.kind === "roundedRectangle") return `<rect x="${shape.x}" y="${shape.y}" width="${shape.width}" height="${shape.height}" rx="${shape.radius}" ${paint}/>`;
  if (shape.kind === "ellipse") return `<ellipse cx="${shape.x + shape.width / 2}" cy="${shape.y + shape.height / 2}" rx="${shape.width / 2}" ry="${shape.height / 2}" ${paint}/>`;
  if (shape.kind === "line") return `<line x1="${shape.x1}" y1="${shape.y1}" x2="${shape.x2}" y2="${shape.y2}" ${paint}/>`;
  return `<polygon points="${shape.points.map((point) => `${point.x},${point.y}`).join(" ")}" ${paint}/>`;
}

const paint = (name: "fill" | "stroke", color: string): string => `${name}="${color.slice(0, 7)}" ${name}-opacity="${parseInt(color.slice(7), 16) / 255}"`;

async function rasterize(body: string, [x, y]: number[], [width, height]: number[]): Promise<Buffer> {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="${x} ${y} ${width} ${height}">${body}</svg>`;
  return sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
}

const area = (pixels: Buffer): number => pixels.reduce((sum, value, index) => (index % 4 === 3 ? sum + value / 255 : sum), 0);

function textPaths(content: RasterTextContent): string {
  const file = readFileSync(fonts[content.italic ? `${content.fontFamily}Italic` : content.fontFamily]!);
  const font = opentype.parse(file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength) as ArrayBuffer);
  const bold = content.weight === 700 ? content.size / 24 : 0;
  const options = { ...font.defaultRenderOptions, letterSpacing: bold / content.size };
  const width = (line: string): number => font.getAdvanceWidth(line, content.size, options);
  const embolden = bold === 0 ? "" : ` ${paint("stroke", content.color)} stroke-width="${bold}" stroke-miterlimit="4"`;
  const lines = content.text.split("\n").flatMap((paragraph) => {
    if (content.boxWidth === undefined) return [paragraph];
    const wrapped: string[] = [];
    for (const word of paragraph.split(" ")) {
      const joined = wrapped.length === 0 ? word : `${wrapped.at(-1)} ${word}`;
      if (wrapped.length === 0 || width(joined) > content.boxWidth) wrapped.push(word);
      else wrapped[wrapped.length - 1] = joined;
    }
    return wrapped;
  });
  const factor = { left: 0, center: 0.5, right: 1 }[content.alignment];
  return lines
    .map((line, index) => {
      const x = ((content.boxWidth ?? 0) - width(line)) * factor;
      return `<path d="${font.getPath(line, x + bold / 2, content.size * (1 + index * content.lineHeight), content.size, options).toPathData(3)}" ${paint("fill", content.color)}${embolden}/>`;
    })
    .join("");
}

async function measureText(content: RasterTextContent): Promise<{ offset: number[]; size: number[]; area: number }> {
  const [left, top, width, height] = [-512, -128, 1280, 512];
  const pixels = await rasterize(textPaths(content), [left, top], [width, height]);
  let [a, b, c, d] = [width, height, 0, 0];
  for (let y = 0; y < height; y += 1)
    for (let x = 0; x < width; x += 1)
      if (pixels[(y * width + x) * 4 + 3]! > 0) [a, b, c, d] = [Math.min(a, x), Math.min(b, y), Math.max(c, x + 1), Math.max(d, y + 1)];
  return { offset: [a + left, b + top], size: [c - a, d - b], area: Math.round(area(pixels) * 100) / 100 };
}

describe("🖼️ raster layer content", () => {
  const validate = new Ajv({ allErrors: true, strict: false }).compile(schema);

  test("every render vector is admitted by the schema and the twin", () => {
    for (const row of renders) expect([row.id, validate(row.content), rasterContentFault(row.content)]).toEqual([row.id, true, null]);
  });

  test("every refusal vector names its code", () => {
    for (const row of fixture.refusals) {
      expect([row.id, rasterContentFault(row.content as RasterLayerContent)]).toEqual([row.id, row.code]);
      if (row.schema) expect([row.id, validate(row.content)]).toEqual([row.id, false]);
    }
  });

  test("sharp draws every shape as expected", async () => {
    for (const row of renders) {
      if (row.content.kind !== "shape") continue;
      const { shape, fill, stroke } = row.content;
      const { offset, size } = row.expected;
      const body = [
        fill === undefined || shape.kind === "line" ? "" : element(shape, paint("fill", fill)),
        stroke === undefined ? "" : element(shape, `fill="none" ${paint("stroke", stroke.color)} stroke-width="${stroke.width}" stroke-miterlimit="4"`),
      ].join("");
      const margin = await rasterize(body, [offset[0]! - 2, offset[1]! - 2], [size[0]! + 4, size[1]! + 4]);
      const inside = await rasterize(body, offset, size);
      expect([row.id, Math.round(area(margin) - area(inside))]).toEqual([row.id, 0]);
      expect([row.id, Math.abs(area(inside) - row.expected.area) <= row.expected.area * row.expected.areaTolerance]).toEqual([row.id, true]);
      for (const { at, rgba } of row.expected.pixels!) {
        const index = ((at[1]! - offset[1]!) * size[0]! + (at[0]! - offset[0]!)) * 4;
        const found = [...inside.subarray(index, index + 4)];
        expect([row.id, at, rgba.every((value, channel) => Math.abs(value - found[channel]!) <= 3 || (rgba[3] === 0 && channel < 3))]).toEqual([row.id, at, true]);
      }
    }
  });

  test("bold covers more than regular and advances wider, without doubling the edge", async () => {
    for (const row of renders) {
      if (row.content.kind !== "text" || row.content.weight !== 700) continue;
      const [regular, bold] = [await measureText({ ...row.content, weight: 400 }), await measureText(row.content)];
      expect([row.id, bold.area > regular.area * 1.1, bold.size[0]! > regular.size[0]!]).toEqual([row.id, true, true]);
    }
  });

  test("opentype.js and sharp measure every text as expected", async () => {
    for (const row of renders) {
      if (row.content.kind !== "text") continue;
      const measured = await measureText(row.content);
      expect([row.id, measured.offset, measured.size]).toEqual([row.id, row.expected.offset, row.expected.size]);
      expect([row.id, Math.abs(measured.area - row.expected.area) <= 0.5]).toEqual([row.id, true]);
    }
  });
});

/** 🗺️ The region preview rows: tile by tile it equals the composite of the whole edited document, and a masked, grouped and
 * adjusted stack is checked against libvips. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { RasterStackJob, type RasterStackLayer } from "../../../../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import { composeStyled } from "../../../../../../../../../../../🔨️modules/🔲️pixels/💄️layer-style/🖼️render/🟦️.ts";
import { RegionPreview, regionImageKeys } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Image = { width: number; height: number; pixels: Uint8Array };
const solid = ({ width, height, color }: { width: number; height: number; color: number[] }): Image => ({ width, height, pixels: Uint8Array.from({ length: width * height * 4 }, (_, at) => color[at % 4]!) });
const place = (x: number, y: number, turned = false) => turned ? { x, y, a: 0.866, b: 0.5, c: -0.5, d: 0.866 } : { x, y, a: 1, b: 0, c: 0, d: 1 };
const pixel = (id: string, extra: object = {}) => ({ kind: "pixel", id, visible: true, opacity: 1, blendMode: "normal", imageKey: id, transform: place(100, 70), ...extra });

const scene = (row: (typeof fixture.cases)[number]) => ({
  canvas: fixture.page,
  layers: [
    ...(row.ground === false ? [] : [pixel("ground")]),
    { kind: "group", id: "group", visible: true, opacity: 1, blendMode: "normal", transform: place(0, 0, row.turned), children: [
      pixel("paint", { transform: place(100, 70), mask: { enabled: true, linked: false, invert: false, imageKey: "mask", transform: place(100, 70) } }),
      ...(row.clipping ? [pixel("lifted", { clipping: true, blendMode: "screen" })] : []),
    ] },
    pixel("over", { blendMode: "multiply", transform: place(100, 70) }),
    { kind: "adjustment", id: "adjust", visible: true, opacity: 1, blendMode: "normal", transform: place(0, 0), adjustmentKind: "brightnessContrast", params: { brightness: 0.1, contrast: 0 } },
  ],
});

const composite = (document: ReturnType<typeof scene>, images: Record<string, Image>) => {
  const job = new RasterStackJob({ layers: document.layers as unknown as RasterStackLayer[], images, canvas: document.canvas });
  while (!job.advance(1048576).done);
  return job.result().image.pixels;
};

for (const row of fixture.cases) test(`region preview: ${row.name}`, async () => {
  const { width, height } = fixture.page, document = scene(row), json = JSON.stringify(document);
  const images: Record<string, Image> = Object.fromEntries(Object.entries(fixture.images).map(([key, image]) => [key, solid(image)]));
  const used = Object.fromEntries(regionImageKeys(json).map(key => [key, images[key]!]));
  const preview = RegionPreview.create(json, [{ id: "paint", target: "pixels", image: { ...images.paint!, pixels: images.paint!.pixels.slice() } }], new Map(Object.entries(used)))!;
  expect(preview).not.toBeNull();
  const before = composite(document, used), shown = before.slice(), next = images.paint!.pixels.slice(), { stroke } = fixture;
  for (let y = stroke.y; y < stroke.y + stroke.height; y++) for (let x = stroke.x; x < stroke.x + stroke.width; x++) next.set(stroke.color, (y * images.paint!.width + x) * 4);
  preview.change("paint", stroke, next);
  let replaces = false, tiles = 0;
  const painted = new Uint8Array(width * height);
  for (let turn = 0; turn < 100; turn++) {
    const state = preview.paint((image, x, y) => {
      tiles++;
      for (let line = 0; line < image.height; line++) {
        shown.set(image.pixels.subarray(line * image.width * 4, (line + 1) * image.width * 4), ((y + line) * width + x) * 4);
        painted.fill(1, (y + line) * width + x, (y + line) * width + x + image.width);
      }
    }, () => true);
    replaces = state.replaces;
    if (!state.waiting) break;
  }
  const after = composite(document, { ...used, paint: { ...images.paint!, pixels: next } });
  expect(replaces).toBe(!!row.replaces);
  expect(Array.from(shown)).toEqual(Array.from(after));
  expect(tiles).toBeGreaterThan(0);
  if (!row.replaces) expect(painted.reduce((sum, value) => sum + value, 0)).toBeLessThan(width * height);
  expect(Array.from(after)).not.toEqual(Array.from(before));
  if (!row.oracle) return;
  const raw = (image: Image) => ({ input: Buffer.from(image.pixels), raw: { width: image.width, height: image.height, channels: 4 as const } });
  const layer = { width: images.paint!.width, height: images.paint!.height };
  const coverage = solid({ ...layer, color: [255, 255, 255, fixture.images.mask.color[0]!] });
  const masked = await sharp(Buffer.from(next), { raw: { ...layer, channels: 4 } })
    .composite([{ ...raw(coverage), blend: "dest-in" }]).raw().toBuffer();
  const left = (width - layer.width) / 2, top = (height - layer.height) / 2;
  const stacked = await sharp(raw(images.ground!).input, { raw: raw(images.ground!).raw }).composite([
    { input: masked, raw: { ...layer, channels: 4 }, left, top },
    { ...raw(images.over!), blend: "multiply", left: (width - images.over!.width) / 2, top: (height - images.over!.height) / 2 },
  ]).raw().toBuffer();
  const slope = 1, intercept = 0.1;
  const oracle = await sharp(stacked, { raw: { width, height, channels: 4 } }).removeAlpha().linear(slope, intercept * 255).ensureAlpha().raw().toBuffer();
  let largest = 0;
  for (let at = 0; at < oracle.length; at++) largest = Math.max(largest, Math.abs(oracle[at]! - shown[at]!));
  expect(largest).toBeLessThanOrEqual(1);
});

const styles = [
  { name: "a shadow forty pixels off", style: { dropShadow: { color: "#000000", opacity: 0.6, offsetX: 40, offsetY: 24, blur: 12 } } },
  { name: "an outline on both sides under a shadow", style: { outline: { color: "#ff0000ff", width: 7, position: "center" as const }, dropShadow: { color: "#102030", opacity: 0.8, offsetX: -40, offsetY: 40, blur: 30 } } },
  { name: "inner and outer effects under overlays", style: { innerShadow: { color: "#000000", opacity: 0.7, offsetX: 5, offsetY: -6, blur: 10 }, innerGlow: { color: "#ffffbe", opacity: 0.8, size: 8 }, outerGlow: { color: "#00ffff", opacity: 0.6, size: 14 } } },
  { name: "a gradient and a colour overlay", style: { colorOverlay: { color: "#ff880040" }, gradientOverlay: { from: "#000000ff", to: "#ffffff80", angle: 30 }, outline: { color: "#102030ff", width: 2, position: "inside" as const } } },
];
for (const row of styles) for (const grouped of [false, true]) test(`region preview: painting the edge of a layer with ${row.name}${grouped ? " inside a group" : ""} equals the whole rendering`, () => {
  const width = 260, height = 220, size = { width: 120, height: 90 };
  const ground = solid({ width, height, color: [200, 210, 220, 255] });
  const own: Image = { ...size, pixels: new Uint8Array(size.width * size.height * 4) };
  for (let y = 20; y < 60; y++) for (let x = 30; x < 70; x++) own.pixels.set([10, 120, 60, 255], (y * size.width + x) * 4);
  const at = { x: 130, y: 110 }, left = at.x - size.width / 2, top = at.y - size.height / 2;
  const layer = pixel("paint", { transform: place(at.x, at.y), width: size.width, height: size.height, style: row.style });
  const layers = [pixel("ground", { transform: place(width / 2, height / 2) }), ...(grouped ? [{ kind: "group", id: "g", visible: true, opacity: 1, blendMode: "normal", transform: place(0, 0), children: [layer] }] : [layer])];
  const json = JSON.stringify({ canvas: { x: 0, y: 0, width, height }, layers });
  const whole = (content: Image) => {
    const styledLayer = { width, height, pixels: composeStyled(content, row.style, { width, height }, left, top) };
    const job = new RasterStackJob({ layers: [pixel("ground", { transform: place(width / 2, height / 2) }), pixel("styled", { transform: place(width / 2, height / 2) })] as unknown as RasterStackLayer[], images: { ground, styled: styledLayer }, canvas: { x: 0, y: 0, width, height } });
    while (!job.advance(1048576).done);
    return job.result().image.pixels;
  };
  const preview = RegionPreview.create(json, [{ id: "paint", target: "pixels", image: { ...own, pixels: own.pixels.slice() } }], new Map([["ground", ground]]))!;
  expect(preview).not.toBeNull();
  const shown = whole(own), next = own.pixels.slice(), stroke = { x: 100, y: 70, width: 20, height: 20 };
  for (let y = stroke.y; y < stroke.y + stroke.height; y++) for (let x = stroke.x; x < stroke.x + stroke.width; x++) next.set([220, 30, 30, 255], (y * size.width + x) * 4);
  preview.change("paint", stroke, next);
  while (preview.paint((tile, x, y) => { for (let line = 0; line < tile.height; line++) shown.set(tile.pixels.subarray(line * tile.width * 4, (line + 1) * tile.width * 4), ((y + line) * width + x) * 4); }, () => false).waiting);
  const expected = whole({ ...own, pixels: next });
  let largest = 0, wrong = 0;
  for (let i = 0; i < expected.length; i++) { const d = Math.abs(expected[i]! - shown[i]!); largest = Math.max(largest, d); if (d) wrong++; }
  expect({ largest, wrong }).toEqual({ largest: 0, wrong: 0 });
});

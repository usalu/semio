/** 🧪️ Falsifies unexpected projections before any browser input. */
import { expect, test } from "bun:test";
import fixture from "./wgpu-raster-drop-projection.json" with { type: "json" };
import sharp from "sharp";
import imageFixture from "./raster-file-drop.json" with { type: "json" };
import { patternImage } from "./raster-pattern-fixture.ts";
import { requireDropPixels, requireRasterBinding, requireSingleAddedImage } from "./wgpu-raster-drop-gate.ts";

test("🧭️ only the exact accepted window, node and visible scene can authorize the target", () => {
  const { structure, accessibility, canvas, binding } = fixture;
  expect(() => requireRasterBinding(structure, accessibility, canvas, binding)).not.toThrow();
  expect(() => requireRasterBinding(structure, accessibility, canvas, { ...binding, windowGeneration: 8 })).toThrow();
  expect(() => requireRasterBinding(structure, accessibility, canvas, { ...binding, nodeKey: "other" })).toThrow();
  expect(() => requireRasterBinding(structure, accessibility, canvas, { ...binding, scenePath: "/missing" })).toThrow();
  expect(() => requireRasterBinding(structure, accessibility, canvas, { ...binding, point: { x: -1, y: 1 } })).toThrow();
  expect(() => requireRasterBinding({ ...structure, nodes: [] }, accessibility, canvas, binding)).toThrow();
});

test("🎨️ independent PNG decoder checks every changed pixel and rejects corruption", async () => {
  const png = await patternImage(imageFixture.width, imageFixture.height, "png");
  const expected = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const width = imageFixture.width + 2, height = imageFixture.height + 2;
  const background = Buffer.alloc(width * height * 4);
  for (let at = 0; at < background.length; at += 4) background.set([107, 63, 249, 255], at);
  const placed = await sharp(background, { raw: { width, height, channels: 4 } }).composite([{ input: png, left: 1, top: 1 }]).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  await expect(requireDropPixels({ data: background, info: placed.info }, placed, expected)).resolves.toBeUndefined();
  const altered = Buffer.from(placed.data); altered[(width + 1) * 4] ^= 1;
  await expect(requireDropPixels({ data: background, info: placed.info }, { ...placed, data: altered }, expected)).rejects.toThrow();
});

test("🖼️ a different document or a partial and ambiguous image change cannot pass", () => {
  const before = fixture.binding;
  expect(requireSingleAddedImage(before, { ...before, imageKeys: ["old", "new"] })).toBe("new");
  expect(() => requireSingleAddedImage(before, { ...before, documentId: "other", imageKeys: ["old", "new"] })).toThrow();
  expect(() => requireSingleAddedImage(before, { ...before, imageKeys: ["old"] })).toThrow();
  expect(() => requireSingleAddedImage(before, { ...before, imageKeys: ["old", "a", "b"] })).toThrow();
  expect(() => requireSingleAddedImage(before, { ...before, imageKeys: ["new", "new"] })).toThrow();
});

/** 🧪️ Stroke tool refusals, aligned clone source, dispatch payload and soft preview coverage against an SVG renderer. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🔣️.json";
import { alignSource, guideGeometry, retouchStrokeArgs, setRetouchSource, sourceCursorPoint, strokePreview, surfaceTools, toolRefusal, type PaintTools, type Point, type StrokeTool, type Tool } from "../🟦️.ts";
import { LiveStroke } from "../../🖌️live-stroke/🟦️.ts";

for (const row of fixture.refusals) test(`${row.tool} on ${row.target}${row.locked ? " locked" : ""} is ${row.refusal ?? "admitted"}`, () => {
  const source = row.source ? setRetouchSource(row.source, [0, 0]) : null;
  expect(toolRefusal(row.tool as Tool, { id: "p", locked: row.locked, visible: !("visible" in row && row.visible === false), alphaLocked: "alphaLocked" in row && row.alphaLocked === true }, row.target as "pixels" | "mask", source)).toBe(row.refusal as never);
});

test("every new utility id selects its tool", () => {
  for (const id of ["paintPencil", "paintGradient", "retouchClone", "retouchHeal", "retouchSmudge", "retouchDodge", "retouchBurn"]) expect(surfaceTools.has(id)).toBe(true);
});

test("the source offset stays aligned until a new source is set", () => {
  let source = setRetouchSource("p", fixture.aligned.source as never);
  expect(sourceCursorPoint(source, [1, 1])).toEqual(fixture.aligned.source as never);
  for (const [at, offset] of fixture.aligned.strokes) {
    source = alignSource(source, at as never);
    expect(source.offset).toEqual(offset as never);
  }
  expect(sourceCursorPoint(source, fixture.aligned.cursor.hover as never)).toEqual(fixture.aligned.cursor.point as never);
  expect(setRetouchSource("p", [1, 1]).offset).toBeNull();
});

test("a retouch stroke dispatches grid positions and the tonal range", () => {
  expect(retouchStrokeArgs("dodge", "p", fixture.args.path as unknown as Point[], null, fixture.args.tools as unknown as PaintTools)).toEqual(fixture.args.expected as never);
});

test("a soft dab ramps as the fixture says in the live stroke and as sharp renders the same radial gradient", async () => {
  const { size, hardness, profile } = fixture.soft, extent = 64, radius = size / 2;
  const image = new Uint8ClampedArray(extent * extent * 4);
  new LiveStroke({ width: extent, height: extent, size, hardness, opacity: 1, ink: { kind: "color", color: [255, 255, 255] } }, image).extend([32.5, 32.5]);
  const gradient = `<svg xmlns="http://www.w3.org/2000/svg" width="${extent}" height="${extent}"><defs><radialGradient id="g" gradientUnits="userSpaceOnUse" cx="32.5" cy="32.5" r="${radius}"><stop offset="${hardness}" stop-color="white"/><stop offset="1" stop-color="white" stop-opacity="0"/></radialGradient></defs><rect width="${extent}" height="${extent}" fill="url(#g)"/></svg>`;
  const oracle = await sharp(Buffer.from(gradient)).ensureAlpha().raw().toBuffer();
  for (const sample of profile) {
    const at = (32 * extent + 32 + sample.distance) * 4 + 3;
    expect(image[at]).toBe(sample.coverage);
    expect(Math.abs(oracle[at]! - sample.coverage)).toBeLessThanOrEqual(3);
  }
});

for (const row of fixture.previews) test(`${row.tool} preview on ${row.target}`, () => {
  const preview = strokePreview(row.tool as StrokeTool, { target: row.target as "pixels" | "mask", color: "#2878dc", maskValue: 64, opacity: 1, hardness: 0.5 });
  expect([preview.paint, preview.color, preview.blend, preview.hardness]).toEqual([row.paint, row.color, row.blend, row.hardness]);
});

test("layer placement is one transform that CSS and SVG both accept", () => {
  for (const row of fixture.guides) {
    const transform = guideGeometry(row.matrix, row.camera, row.viewport);
    expect(transform).toBe(row.transform);
    expect(transform).toMatch(/^matrix\((-?[\d.e+-]+, ){5}-?[\d.e+-]+\)$/);
  }
});

/** 🧪️ Stroke tool refusals, aligned clone source, dispatch payload and soft preview coverage against an SVG renderer. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🔣️.json";
import { alignSource, previewPasses, retouchStrokeArgs, setRetouchSource, sourceCursorPoint, strokePreview, surfaceTools, toolRefusal, type PaintTools, type Point, type StrokeTool, type Tool } from "../🟦️.ts";

for (const row of fixture.refusals) test(`${row.tool} on ${row.target}${row.locked ? " locked" : ""} is ${row.refusal ?? "admitted"}`, () => {
  const source = row.source ? setRetouchSource(row.source, [0, 0]) : null;
  expect(toolRefusal(row.tool as Tool, { id: "p", locked: row.locked, alphaLocked: "alphaLocked" in row && row.alphaLocked === true }, row.target as "pixels" | "mask", source)).toBe(row.refusal as never);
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
  expect(retouchStrokeArgs("dodge", "p", fixture.args.path as unknown as Point[], null, fixture.args.tools as PaintTools)).toEqual(fixture.args.expected as never);
});

test("soft preview passes stack to the fixture coverage in the SVG renderer", async () => {
  const { size, hardness, profile } = fixture.soft, extent = 64;
  const strokes = previewPasses(size, hardness).map((pass) => `<line x1="32" y1="32" x2="32.001" y2="32" stroke="white" stroke-linecap="round" stroke-width="${pass.width}" stroke-opacity="${pass.alpha}"/>`).join("");
  const data = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${extent}" height="${extent}">${strokes}</svg>`)).ensureAlpha().raw().toBuffer();
  for (const sample of profile) expect(Math.abs(data[(32 * extent + 32 + sample.distance) * 4 + 3]! - sample.coverage)).toBeLessThanOrEqual(3);
  expect(previewPasses(size, 1)).toEqual([{ width: size, alpha: 1 }]);
});

for (const row of fixture.previews) test(`${row.tool} preview on ${row.target}`, () => {
  const preview = strokePreview(row.tool as StrokeTool, { target: row.target as "pixels" | "mask", color: "#2878dc", maskValue: 64, opacity: 1, hardness: 0.5 });
  expect([preview.paint, preview.color, preview.blend, preview.hardness]).toEqual([row.paint, row.color, row.blend, row.hardness]);
});

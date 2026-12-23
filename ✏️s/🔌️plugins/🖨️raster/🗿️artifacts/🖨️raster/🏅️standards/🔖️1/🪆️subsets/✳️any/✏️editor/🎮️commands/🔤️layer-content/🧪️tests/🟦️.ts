/** 🧪️ The command planning against the shared cases, with Ajv as the third-party witness of the payload and content schemas and
 * `sharp` as the witness that the content origin keeps its canvas pixel when a layer image is replaced. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import { editedContent, newPlacement, plannedShape, plannedText, replacedPlacement, textCommit, type AddShapeLayer, type AddTextLayer, type ContentExtent, type ContentTransform, type EditLayerContent } from "../🟦️.ts";
import { regularPolygon, shapeBounds, type RasterLayerContent, type RasterShape } from "../../../../🧬️schema/🔤️content/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import contentSchema from "../../../../🧬️schema/🔤️content/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const ajv = new Ajv({ strict: false }).addSchema(schema, "commands");
const payloadValid = (command: string, payload: unknown) => ajv.validate(`commands#/definitions/${command}`, payload);
const contentValid = ajv.compile(contentSchema);
const content = (value: unknown) => value as RasterLayerContent;

/** 🖼️ Draws one layer image the way the compositor places it (axis-aligned) and answers where its red content-origin pixel lands. */
async function originPixel(extent: ContentExtent, size: number[], transform: ContentTransform): Promise<[number, number]> {
  const [width, height] = extent.size;
  const [left, top] = [-extent.offset[0], -extent.offset[1]];
  const scale = [size[0] / width, size[1] / height];
  const marker = await sharp({ create: { width: Math.round(2 * scale[0]), height: Math.round(2 * scale[1]), channels: 4, background: "#ff0000ff" } }).png().toBuffer();
  const image = await sharp({ create: { width: size[0], height: size[1], channels: 4, background: "#00000000" } }).composite([{ input: marker, left: Math.round(left * scale[0]), top: Math.round(top * scale[1]) }]).png().toBuffer();
  const { data, info } = await sharp({ create: { width: 256, height: 256, channels: 4, background: "#00000000" } }).composite([{ input: image, left: Math.round(transform.x - size[0] / 2), top: Math.round(transform.y - size[1] / 2) }]).raw().toBuffer({ resolveWithObject: true });
  for (let at = 0; at < data.length; at += info.channels) if (data[at] === 255 && data[at + 3] === 255) return [(at / info.channels) % info.width, Math.floor(at / info.channels / info.width)];
  throw new Error("marker not drawn");
}

describe("layer content commands", () => {
  test.each(fixture.texts)("$name", ({ payload, content: expected, anchor }) => {
    expect(payloadValid("addTextLayer", payload)).toBe(true);
    const planned = plannedText(payload as AddTextLayer, fixture.paint);
    expect(planned).toEqual({ content: content(expected), anchor: anchor as [number, number] });
    expect(contentValid(planned.content)).toBe(true);
  });

  test.each(fixture.shapes)("$name", ({ payload, content: expected, anchor }) => {
    expect(payloadValid("addShapeLayer", payload)).toBe(true);
    const planned = plannedShape(payload as AddShapeLayer, fixture.paint);
    expect(planned).toEqual({ content: content(expected), anchor: anchor as [number, number] });
    expect(contentValid(planned.content)).toBe(true);
  });

  test.each(fixture.edits)("$name", ({ current, payload, content: expected }) => {
    expect(payloadValid("editLayerContent", payload)).toBe(true);
    const next = editedContent(payload as EditLayerContent, content(current));
    expect(next).toEqual(content(expected));
    expect(contentValid(next)).toBe(true);
  });

  test.each(fixture.refusals)("$name is refused", ({ command, payload, current, code }) => {
    const run = () =>
      command === "addTextLayer" ? plannedText(payload as AddTextLayer, fixture.paint) : command === "addShapeLayer" ? plannedShape(payload as AddShapeLayer, fixture.paint) : editedContent(payload as EditLayerContent, content(current));
    expect(run).toThrow(code);
  });

  test.each(fixture.commits)("$name", ({ payload, expected }) => {
    expect(payloadValid("commitTextEdit", payload)).toBe(true);
    expect(textCommit(payload)).toEqual(expected as ReturnType<typeof textCommit>);
  });

  test.each(fixture.placements)("$name", async ({ anchor, size, before, after, transform, expected }) => {
    const [old, next] = [before as ContentExtent, after as ContentExtent];
    const placed = replacedPlacement(transform, size as [number, number], old, next);
    expect(placed).toEqual(expected as ReturnType<typeof replacedPlacement>);
    expect(await originPixel(old, size, transform)).toEqual(anchor as [number, number]);
    expect(await originPixel(next, placed.size, placed.transform)).toEqual(anchor as [number, number]);
  });

  const alpha = async (body: string, width: number, height: number) =>
    (await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${body}</svg>`)).ensureAlpha().raw().toBuffer()).filter((_, at) => at % 4 === 3);
  const outline = (shape: RasterShape) =>
    shape.kind === "polygon" ? `<polygon points="${shape.points.map(({ x, y }) => `${x},${y}`).join(" ")}"/>`
      : shape.kind === "line" ? `<line x1="${shape.x1}" y1="${shape.y1}" x2="${shape.x2}" y2="${shape.y2}" stroke="#000"/>`
        : shape.kind === "ellipse" ? `<ellipse cx="${shape.x + shape.width / 2}" cy="${shape.y + shape.height / 2}" rx="${shape.width / 2}" ry="${shape.height / 2}"/>`
          : `<rect x="${shape.x}" y="${shape.y}" width="${shape.width}" height="${shape.height}" rx="${shape.kind === "roundedRectangle" ? shape.radius : 0}"/>`;

  test.each(fixture.polygons)("sharp draws $name as the rotations of one corner", async ({ sides, box: [width, height], unit }) => {
    const sectors = Array.from({ length: sides }, (_, index) => `<path d="M0 0L0-1L${Math.sin((2 * Math.PI) / sides)} ${-Math.cos((2 * Math.PI) / sides)}Z" transform="rotate(${(360 / sides) * index})"/>`).join("");
    const rotated = await alpha(`<svg width="${width}" height="${height}" viewBox="${unit.join(" ")}" preserveAspectRatio="none">${sectors}</svg>`, width!, height!);
    const planned = await alpha(outline(regularPolygon(sides, [0, 0, width!, height!])), width!, height!);
    const differing = planned.reduce((sum, value, at) => sum + (Math.abs(value - rotated[at]!) > 128 ? 1 : 0), 0);
    expect(differing).toBeLessThanOrEqual(2);
  });

  test("sharp finds every new shape kind inside the bounds the old one had", async () => {
    for (const row of fixture.edits) {
      const [before, after] = [content(row.current), content(row.content)];
      if (before.kind !== "shape" || after.kind !== "shape" || before.shape.kind === "line" || row.payload.shape === undefined) continue;
      const [left, top, right, bottom] = shapeBounds(before.shape);
      const drawn = await alpha(outline(after.shape), 64, 64);
      const covered = [...drawn.keys()].filter((at) => drawn[at]! > 127);
      const xs = covered.map((at) => at % 64);
      const ys = covered.map((at) => Math.floor(at / 64));
      const slack = [Math.min(...xs) - left, Math.min(...ys) - top, right - 1 - Math.max(...xs), bottom - 1 - Math.max(...ys)];
      expect([row.name, slack.every((value) => Math.abs(value) <= 1)]).toEqual([row.name, true]);
    }
  });

  test("a new layer centres its image so that the content origin stands on the anchor", async () => {
    const extent: ContentExtent = { offset: [-12, -3], size: [30, 20] };
    expect(await originPixel(extent, extent.size, newPlacement([50, 60], extent))).toEqual([50, 60]);
  });
});

/** 🔤️ Create Outlines and alignment rectangles of one text, with opentype.js as the independent glyph oracle. */
import { expect, test } from "bun:test";
import opentype from "opentype.js";
import { loadBuiltinFontSources } from "@semio-tech/framework/2d/text/font/catalog";
import fixture from "../🧫️fixtures/🔣️.json";
import { drawingFontCatalogFamily, parseDrawingFontFamily } from "../../../../../../🧬️schema/📝️text/🔤️family/🟦️.ts";
import type { PathGeometrySegment } from "../../../../../../🧬️schema/🟦️.ts";
import type { PathLayer } from "../../../🪡️paths/🟦️.ts";
import { publishRegions } from "../../../🧵️region-job/🟦️.ts";

const sources = () => loadBuiltinFontSources(drawingFontCatalogFamily(parseDrawingFontFamily(fixture.font)), async source => new Uint8Array(await Bun.file(source.url).arrayBuffer()));

test("the shared text rectangle is the ink box an independent font parser measures", async () => {
  const font = opentype.parse((await sources()).find(source => source.id === "latin")!.bytes.slice().buffer as ArrayBuffer);
  const box = font.getPath(fixture.text.content, fixture.text.x, fixture.text.y + fixture.text.size, fixture.text.size, { kerning: false }).getBoundingBox();
  [box.x1, box.y1, box.x2 - box.x1, box.y2 - box.y1].forEach((value, index) => expect(Math.abs(value - fixture.bounds[index]!)).toBeLessThanOrEqual(fixture.tolerance));
  expect(fixture.rectangle.rect.x - fixture.bounds[0]!).toBeCloseTo(fixture.alignLeftTextX, 6);
});

test("Create Outlines replaces a text by a path of the same identity and place", () => {
  const layers = [fixture.text, fixture.rectangle] as unknown as PathLayer[], saved = structuredClone(layers);
  const segments: PathGeometrySegment[] = [{ kind: "move", to: [0, 0] }, { kind: "line", to: [1, 0] }, { kind: "close" }];
  const result = publishRegions(layers, "outlineStroke", [fixture.text.id], [segments], () => "new");
  const [path, rectangle] = result.layers as unknown as Record<string, unknown>[];
  expect(layers).toEqual(saved);
  expect(result.selection).toEqual([fixture.text.id]);
  expect(path).toEqual({ id: fixture.text.id, kind: "path", name: fixture.text.name, visible: true, locked: false, opacity: 1, blendMode: "normal", transform: fixture.text.transform, attributes: fixture.text.attributes, segments });
  expect(rectangle).toEqual(fixture.rectangle);
});

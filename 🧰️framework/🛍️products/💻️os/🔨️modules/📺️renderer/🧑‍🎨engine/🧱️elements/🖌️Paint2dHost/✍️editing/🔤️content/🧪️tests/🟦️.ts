import { expect, test } from "bun:test";
import corpus from "./🧫️fixtures/🔣️.json";
import { pixelLayers } from "../../🟦️.ts";
import { toolRefusal } from "../../🖌️tools/🟦️.ts";
import { canvasPoint, contentTools, screenPoint, shapeLayerArgs, shapePreviewPath, textEditId, textLayerIds, type CanvasPoint, type ShapeKind } from "../🟦️.ts";

const point = (value: number[]) => value as unknown as CanvasPoint;

test("canvas and screen points invert each other like the platform affine", () => {
  const { camera, size } = corpus;
  for (const row of corpus.points) {
    expect(canvasPoint(point(row.screen), camera, size)).toEqual(point(row.canvas));
    expect(screenPoint(point(row.canvas), camera, size)).toEqual(point(row.screen));
  }
});

test("a click opens the topmost unlocked text layer under it, else a new text", () => {
  const json = JSON.stringify(corpus.document);
  const ids = textLayerIds(json);
  expect([...ids]).toEqual(corpus.textIds);
  for (const row of corpus.clicks) expect(textEditId(pixelLayers(json), ids, point(row.point))).toBe(row.id);
});

test("a drag adds one shape and previews its outline", () => {
  expect(contentTools.get("addText")).toBe("text");
  expect(contentTools.get("addShape")).toBe("shape");
  for (const row of corpus.shapes) expect(shapeLayerArgs(row.kind as ShapeKind, point(row.start), point(row.end))).toEqual(row.args as ReturnType<typeof shapeLayerArgs>);
  for (const row of corpus.previews) expect(shapePreviewPath(row.kind as ShapeKind, point(row.start), point(row.end), (row as { sides?: number }).sides)).toBe(row.path);
});

test("painting a layer that holds text or a shape is refused on its pixels only", () => {
  const layers = pixelLayers(JSON.stringify(corpus.document));
  const holding = layers.find(layer => layer.id === "shape")!;
  expect(toolRefusal("brush", holding, "pixels", null)).toBe("contentLayer");
  expect(toolRefusal("brush", holding, "mask", null)).toBeNull();
});

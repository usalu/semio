/** 🧭️ Canvas navigation: wheel intents, fit bounds (checked against `three`'s box) and the camera that frames them. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { Box2, Matrix3, Vector2 } from "three";
import { canvasContentBoundsV1, canvasFitShortcutPolicyV1, canvasSelectedIdsV1, canvasViewMenuRowsV1, canvasWheelIntentV1 } from "../../🧭️navigation/🟦️.ts";
import { screenToWorldLogical, zoomCameraAtScreen } from "../../📷️camera-math/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "../🧫️fixtures/🧭️navigation.json";
import imageFit from "../🧫️fixtures/image-fit.json";
import hiddenFit from "../🧫️fixtures/hidden-fit.json";
import selectionFit from "../🧫️fixtures/selection-fit.json";
import selectionBoundsSchema from "../../🧬️schema/selection-bounds.schema.json";
import fitShortcuts from "../🧫️fixtures/fit-shortcuts.json";
import fitShortcutsSchema from "../🧫️fixtures/fit-shortcuts.schema.json";

test("fit shortcut fixture is valid", () => expect(new Ajv2020().validate(fitShortcutsSchema, fitShortcuts)).toBe(true));

for (const row of fitShortcuts) test(row.name, () => {
  const declared = new Map(Object.entries(row.declared));
  const effective = new Map(Object.entries(row.effective));
  const policy = canvasFitShortcutPolicyV1(declared, effective, "Linux");
  expect(policy).toEqual(row.expected);
  const items = canvasViewMenuRowsV1("en", () => {}, true, policy);
  expect(items.slice(1).map(item => "shortcut" in item ? item.shortcut ?? null : null)).toEqual(row.expectedShortcuts);
});

for (const row of fixture.wheel) test(row.name, () => {
  const intent = canvasWheelIntentV1(row.input, row.scrolling);
  expect(intent).toMatchObject(row.intent);
  if (intent.kind === "pinch") expect(intent.factor).toBeCloseTo(Math.exp(0.1), 12);
});

test("zoom keeps the world point under the pointer", () => {
  const camera = { x: 3, y: -7, zoom: 2 };
  const before = screenToWorldLogical(100, 40, camera, 640, 480);
  const after = screenToWorldLogical(100, 40, zoomCameraAtScreen(camera, 100, 40, 1.37, 640, 480), 640, 480);
  expect(after.x).toBeCloseTo(before.x, 9);
  expect(after.y).toBeCloseTo(before.y, 9);
});

test("fit and fit to selection frame the drawn extent", () => {
  const layers = fixture.layers as never;
  const box = new Box2().setFromPoints([[10, 0], [30, 5], [-4, 2], [6, 40], [50, -10], [55, -5]].map(([x, y]) => new Vector2(x, y)));
  expect(canvasContentBoundsV1(layers)).toEqual([box.min.x, box.min.y, box.max.x, box.max.y]);
  expect(canvasContentBoundsV1(layers)).toEqual(fixture.all as never);
  expect(canvasContentBoundsV1(layers, canvasSelectedIdsV1(layers))).toEqual(fixture.selection as never);
  const cameras: { x: number; y: number; zoom: number }[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify(fixture.layers), { x: 0, y: 0, zoom: 1 }, (camera) => cameras.push(camera));
  session.setSize(640, 480, 1);
  expect(session.fit("selection")).toBe(true);
  expect(cameras.at(-1)!.x).toBeCloseTo(1, 9);
  expect(cameras.at(-1)!.y).toBeCloseTo(21, 9);
  expect(cameras.at(-1)!.zoom).toBeCloseTo((480 - 64) / 38, 9);
});

test("the context menu gets the hit layer, the shown selection and the view rows in both languages", () => {
  const session = new JsonLayersCanvasSession(() => JSON.stringify(fixture.layers), { x: 0, y: 0, zoom: 1 }, () => {});
  session.setSize(640, 480, 1);
  expect(session.contextTarget(320 + 1, 240 + 21)).toEqual({ hits: [{ domain: "object", id: "b" }], selection: [{ domain: "object", ids: ["b"] }] });
  for (const [locale, label] of [["en", "Zoom to fit"], ["de-CH", "Auf Inhalt zoomen"]] as const) expect(canvasViewMenuRowsV1(locale, () => {}, false).map((row) => ("label" in row ? row.label : null))[1]).toBe(label);
});

for (const row of imageFit) test(`fits selected ${row.name} from its transformed image rectangle`, () => {
  const [a, b, c, d, e, f] = row.matrix as [number, number, number, number, number, number];
  const layer = { id: "photo", transform: row.matrix, image: { assetId: "photo", width: row.width, height: row.height, ...(row.crop ? { crop: row.crop } : {}) } };
  const matrix = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1);
  const independent = new Box2().setFromPoints([[0, 0], [row.width, 0], [0, row.height], [row.width, row.height]].map(([x, y]) => new Vector2(x, y).applyMatrix3(matrix)));
  const expected = [independent.min.x, independent.min.y, independent.max.x, independent.max.y];
  expect(expected).toEqual(row.expected);
  expect(canvasContentBoundsV1([layer] as never, new Set(["photo"]))).toEqual(expected);
  const cameras: { x: number; y: number; zoom: number }[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([{ role: "meta", selectionIds: ["photo"] }, layer]), { x: 0, y: 0, zoom: 1 }, camera => cameras.push(camera));
  session.setSize(640, 480, 1);
  expect(session.fit("selection")).toBe(true);
  expect(cameras.at(-1)?.x).toBeCloseTo((expected[0]! + expected[2]!) / 2);
  expect(cameras.at(-1)?.y).toBeCloseTo((expected[1]! + expected[3]!) / 2);
});

test("fit and navigator bounds ignore hidden Draw layers", () => {
  const { layers, expected } = hiddenFit;
  const independent = new Box2().setFromPoints(layers.filter(layer => layer.visible !== false).flatMap(layer => layer.segments.map(segment => new Vector2(...segment.to as [number, number]))));
  expect([independent.min.x, independent.min.y, independent.max.x, independent.max.y]).toEqual(expected);
  expect(canvasContentBoundsV1(layers as never)).toEqual(expected);
  expect(canvasContentBoundsV1(layers as never, new Set(["hidden"]))).toBeNull();
  const cameras: { x: number; y: number; zoom: number }[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify(layers), { x: 0, y: 0, zoom: 1 }, camera => cameras.push(camera));
  session.setSize(640, 480, 1);
  expect(session.fit("all")).toBe(true);
  expect(cameras.at(-1)).toMatchObject({ x: 5, y: 5, zoom: 32 });
});

const validSelectionBounds = new Ajv2020().compile(selectionBoundsSchema);
for (const row of selectionFit) test(row.name, () => {
  const hint = row.layers.find(layer => layer.role === "meta")?.selectionBounds;
  if (hint !== undefined) expect(validSelectionBounds(hint)).toBe(true);
  const cameras: { x: number; y: number; zoom: number }[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify(row.layers), { x: 0, y: 0, zoom: 1 }, camera => cameras.push(camera));
  session.setSize(640, 480, 1);
  expect(session.canFitSelection()).toBe(row.expected !== null);
  expect(session.fit("selection")).toBe(row.expected !== null);
  if (!row.expected) {
    expect(cameras).toHaveLength(0);
    return;
  }
  const [left, top, right, bottom] = row.expected as [number, number, number, number];
  const independent = new Box2(new Vector2(left, top), new Vector2(right, bottom));
  const centre = independent.getCenter(new Vector2());
  const extent = independent.getSize(new Vector2());
  expect(cameras.at(-1)).toEqual({ x: centre.x, y: centre.y, zoom: Math.min(32, 576 / extent.x, 416 / extent.y) });
});

import clippedFit from "../🧫️fixtures/clipped-fit.json";
import clippedFitSchema from "../🧫️fixtures/clipped-fit.schema.json";
test("fit uses the painted extent of a clipped image", () => {
  expect(new Ajv2020().validate(clippedFitSchema, clippedFit)).toBe(true);
  for (const row of clippedFit) {
    const layer = { id: row.name, role: "node", transform: row.transform, image: { assetId: "image", width: row.size[0], height: row.size[1] }, ...(row.clip ? { clipRect: row.clip } : {}) };
    expect(canvasContentBoundsV1([layer] as never)).toEqual(row.expected as never);
  }
});

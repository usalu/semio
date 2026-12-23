/** 🧭️ Canvas navigation: wheel intents, fit bounds (checked against `three`'s box) and the camera that frames them. */
import { expect, test } from "bun:test";
import { Box2, Vector2 } from "three";
import { canvasContentBoundsV1, canvasSelectedIdsV1, canvasViewMenuRowsV1, canvasWheelIntentV1 } from "../../🧭️navigation/🟦️.ts";
import { screenToWorldLogical, zoomCameraAtScreen } from "../../📷️camera-math/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "../🧫️fixtures/🧭️navigation.json";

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

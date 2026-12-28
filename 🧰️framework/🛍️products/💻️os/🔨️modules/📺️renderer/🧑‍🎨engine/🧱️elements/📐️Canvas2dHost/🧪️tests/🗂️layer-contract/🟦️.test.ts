import Ajv from "ajv";
import { expect, test } from "vitest";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import schema from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧬️.json";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import type { CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";
import fixture from "./🔣️.json";

test("layer metadata and image rotation survive the scene boundary", () => {
  const ajv = new Ajv();
  expect(ajv.compile(schema.items.properties.rotation)(fixture.layers[1]!.rotation)).toBe(true);
  expect(ajv.compile(schema.items.properties.secondaryPresses)(fixture.layers[0]!.secondaryPresses)).toBe(true);
  expect(ajv.compile(schema.items.properties.secondaryPresses)("true")).toBe(false);
  const layers = canvas2dLayerRecords(JSON.stringify(fixture.layers)) as unknown as readonly CanvasLayerRecord[];
  expect(layers[1]!.rotation).toBe(fixture.layers[1]!.rotation);
  expect(layers[0]!.secondaryPresses).toBe(true);
  const sent: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify(fixture.layers), { x: 0, y: 0, zoom: 1 }, () => {}, action => { sent.push(action); });
  session.setSize(200, 100, 1);
  session.pointerDown(100, 50, 2, false);
  expect(sent).toContain(fixture.secondaryAction);
  session.setSize(100, 100, 1);
  const onScreen = Reflect.get(session, "onScreen").bind(session) as (layer: CanvasLayerRecord) => boolean;
  expect(onScreen(layers[1]!)).toBe(true);
  expect(onScreen({ ...layers[1], rotation: 0 })).toBe(false);
});

import { expect, test } from "bun:test";
import Ajv from "ajv";
import { TerrainMeasurePress } from "../../📏️measure/🗂️store/🟦️.ts";
import { TerrainPositionDrag } from "../../🗺️overlays/📍️move-position.ts";
import { terrainPointerHovers, terrainPointerInterrupts, terrainPointerSlop } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const pointerType = { enum: ["mouse", "pen", "touch"] };
const validate = new Ajv().compile({
  type: "object",
  required: ["slop", "interrupts", "hovers", "measurePresses"],
  properties: {
    slop: { type: "array", items: { type: "object", properties: { pointerType } } },
    interrupts: { type: "array", items: { type: "object", properties: { press: pointerType, other: pointerType, ends: { type: "boolean" } } } },
  },
});

test("slop, interruption and hover follow the pointer type", () => {
  expect(validate(fixture)).toBe(true);
  for (const row of fixture.slop) expect([terrainPointerSlop(row.pointerType, 4), terrainPointerSlop(row.pointerType, 3)]).toEqual([row.measure, row.position]);
  for (const row of fixture.interrupts) expect(terrainPointerInterrupts(row.press, row.other)).toBe(row.ends);
  for (const row of fixture.hovers) expect(terrainPointerHovers(row.pointerType, row.drawing)).toBe(row.shown);
});

test("a measure press survives finger jitter and a palm, not a pinch or a cancel", () => {
  for (const row of fixture.measurePresses) {
    const press = new TerrainMeasurePress();
    press.begin(1, 0, 0, true, row.type);
    if (row.other) press.begin(2, 40, 40, row.other === "pen", row.other);
    if (row.cancel) press.cancel(1);
    expect(press.finish(1, row.travel, 0) !== null, row.id).toBe(row.click);
  }
});

test("a marker tapped by a finger does not move", () => {
  for (const row of fixture.slop) {
    for (const [travel, moved] of [[row.position - 1, false], [row.position, true]] as const) {
      const drag = new TerrainPositionDrag();
      drag.begin(1, "marker", 0, 0, () => {}, row.pointerType);
      expect(drag.finish(1, travel, 0, [5, 50]) !== undefined, `${row.pointerType} ${travel}`).toBe(moved);
    }
  }
});

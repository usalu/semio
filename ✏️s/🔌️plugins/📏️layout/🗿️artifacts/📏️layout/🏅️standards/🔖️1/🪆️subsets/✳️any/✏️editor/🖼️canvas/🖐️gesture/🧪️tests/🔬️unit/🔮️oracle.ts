/** 🔮️ The draw fixture's unsnapped drag boxes re-derived with `three`'s `Box2`. */
import { expect, test } from "bun:test";
import { Box2, Vector2 } from "three";
import fixture from "../🧫️fixtures/🔣️draw.json";

test("dragged boxes agree with Box2", () => {
  const dragged = fixture.cases.filter((row) => row.box && row.keys.includes("free") && Math.hypot(row.release[0]! - row.press[0]!, row.release[1]! - row.press[1]!) >= 3);
  expect(dragged.length).toBeGreaterThan(5);
  for (const row of dragged) {
    const press = new Vector2(row.press[0], row.press[1]);
    const reach = new Vector2(row.release[0], row.release[1]).sub(press);
    if (row.keys.includes("shift")) {
      const side = Math.max(Math.abs(reach.x), Math.abs(reach.y));
      reach.set(reach.x < 0 ? -side : side, reach.y < 0 ? -side : side);
    }
    const from = row.keys.includes("alt") ? press.clone().sub(reach) : press.clone();
    const box = new Box2().setFromPoints([from, press.clone().add(reach)]);
    const size = box.getSize(new Vector2());
    expect([box.min.x, box.min.y, size.x, size.y]).toEqual(row.box as number[]);
  }
});

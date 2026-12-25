/** 🧪️ Independent computation of the slot graph's scale with d3-array, checked against `🧫️fixtures/🔭️graph-scale.json`. */
import { extent, max, median } from "d3-array";
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔭️graph-scale.json";

const room = [fixture.node[0]! + fixture.gap[0]!, fixture.node[1]! + fixture.gap[1]!];
const need = (slot: number[], slots: number[][]) => max(slots.map((other) => Math.min(...room.map((size, axis) => size / Math.abs(other[axis]! - slot[axis]!)))).filter(Number.isFinite));

test("every example opens as a readable graph", () => {
  for (const { slots, scale } of fixture.cases) {
    const found = median(slots, (slot) => need(slot, slots))!;
    expect(found).toBeCloseTo(scale, 2);
    slots.forEach((a, index) => slots.slice(index + 1).forEach((b) => expect(fixture.node.some((size, axis) => Math.abs(a[axis]! - b[axis]!) * found >= size)).toBe(true)));
    const zoom = Math.min(...fixture.window.map((side, axis) => {
      const [low, high] = extent(slots, (slot) => slot[axis]!) as [number, number];
      return (side - 2 * fixture.padding) / ((high - low) * found + fixture.node[axis]!);
    }));
    expect(zoom).toBeGreaterThanOrEqual(Math.max(fixture.namesFromZoom, fixture.text.min / fixture.text.world));
    expect(Math.min(fixture.text.max, Math.max(fixture.text.min, fixture.text.world * zoom))).toBeGreaterThanOrEqual(fixture.minLabelPx);
  }
});

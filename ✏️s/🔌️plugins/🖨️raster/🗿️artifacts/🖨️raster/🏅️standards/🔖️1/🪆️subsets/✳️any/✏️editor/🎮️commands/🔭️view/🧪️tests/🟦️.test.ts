import { expect, test } from "bun:test";
import clamp from "lodash/clamp";
import { bignumber, divide, min, multiply, subtract } from "mathjs";
import fixture from "./🧫️fixtures/🔣️.json";

const bounded = (value: number) => clamp(value, 0.05, 32);

test("🔭️ mathjs reproduces the fit-to-window zoom", () => {
  for (const { canvas, viewport, zoom } of fixture.fit) {
    const ratios = [0, 1].map((axis) => divide(subtract(bignumber(viewport[axis]!), 48), bignumber(canvas[axis]!)));
    expect(bounded(Number(min(...(ratios as [never, never]))))).toBeCloseTo(zoom, 9);
  }
});

test("🔎️ relative zoom multiplies by the paint surface's step inside its range", () => {
  for (const { from, in: nearer, out: further } of fixture.zoom) {
    expect(bounded(Number(multiply(bignumber(from), bignumber(1.25))))).toBeCloseTo(nearer, 9);
    expect(bounded(Number(divide(bignumber(from), bignumber(1.25))))).toBeCloseTo(further, 9);
  }
});

test("🖌️ hardness steps land on the tenth grid inside 0..1", () => {
  for (const { from, harder, to } of fixture.hardness) {
    const tenths = bignumber(from).times(10);
    const next = harder ? tenths.floor().plus(1) : tenths.ceil().minus(1);
    expect(clamp(next.toNumber(), 0, 10) / 10).toBe(to);
  }
});

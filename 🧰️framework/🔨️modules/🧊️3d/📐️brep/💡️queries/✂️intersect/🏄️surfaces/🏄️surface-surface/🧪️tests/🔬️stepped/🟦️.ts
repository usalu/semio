/** ⏱️ Third-party oracle of the stepped intersection fixture: three measures each closed-form branch. */
import { expect, test } from "bun:test";
import { Curve, Vector3 } from "three";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

class Closed extends Curve<Vector3> {
  constructor(private readonly at: (turn: number) => [number, number, number]) {
    super();
  }
  override getPoint(t: number, target = new Vector3()): Vector3 {
    return target.set(...this.at(2 * Math.PI * t));
  }
}

const oval = (s: number): [number, number, number] => {
  const half = s < Math.PI;
  const tube = half ? s - Math.PI / 2 : (3 * Math.PI) / 2 - s;
  const radial = 2 + 0.5 * Math.cos(tube);
  return [2, (half ? 1 : -1) * Math.sqrt(Math.max(radial * radial - 4, 0)), 0.5 * Math.sin(tube)];
};

const branches: Record<string, Closed[]> = {
  "plane-sphere": [new Closed((s) => [0.8 * Math.cos(s), 0.8 * Math.sin(s), 0.6])],
  "crossing-cylinders": [1, -1].map((side) => new Closed((s) => [side * Math.sqrt(1 - 0.64 * Math.cos(s) ** 2), 0.8 * Math.cos(s), 0.8 * Math.sin(s)])),
  "sphere-pierced-off-centre": [1, -1].map((side) => new Closed((s) => [0.4 + 0.5 * Math.cos(s), 0.5 * Math.sin(s), side * Math.sqrt(0.59 - 0.4 * Math.cos(s))])),
  "torus-plane-oval": [new Closed(oval)],
};

test("three measures every fixture branch", () => {
  for (const row of fixture.cases) {
    const lengths = branches[row.name]!.map((curve) => {
      curve.arcLengthDivisions = 1 << 16;
      return curve.getLength();
    });
    expect(lengths.length).toBe(row.branches);
    lengths.forEach((length, index) => expect(Math.abs(length - row.lengths[index]!)).toBeLessThan(fixture.lengthTolerance / 4));
  }
});

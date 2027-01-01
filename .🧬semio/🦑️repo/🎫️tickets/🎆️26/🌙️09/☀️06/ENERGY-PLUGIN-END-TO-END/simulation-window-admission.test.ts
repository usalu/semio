import { expect, test } from "bun:test";
import Ajv from "ajv";
import { ShapeUtils, Vector2 } from "three";
import { orient2d } from "robust-predicates";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/window-admission.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/window-admission.json";

function area(ring: number[][]): number {
  const vertices = ring.map(([x, y]) => new Vector2(x, y));
  return ShapeUtils.triangulateShape(vertices, []).reduce((value, [a, b, c]) => {
    const first = vertices[a!]!;
    return value + Math.abs(vertices[b!]!.clone().sub(first).cross(vertices[c!]!.clone().sub(first))) / 2;
  }, 0);
}

test("independent window geometry gives the expected opaque remainder or refusal", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    if (row.id === "crossed") {
      const [a, b, c, d] = row.windows[0]!.ring as [number, number][];
      expect(orient2d(...a!, ...b!, ...c!) * orient2d(...a!, ...b!, ...d!)).toBeLessThan(0);
      expect(orient2d(...c!, ...d!, ...a!) * orient2d(...c!, ...d!, ...b!)).toBeLessThan(0);
      expect(row.refusal).toBe("fenestrationPolygon");
      continue;
    }
    const net = area(fixture.host) - row.windows.reduce((sum, window) => sum + (window.ring.length ? area(window.ring) : window.area), 0);
    expect(net >= 0 ? net : null).toBe(row.net);
    expect(net >= 0 ? null : "fenestrationAreaExceedsHost").toBe(row.refusal);
  }
});

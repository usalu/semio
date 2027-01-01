import { expect, test } from "bun:test";
import Ajv from "ajv";
import polygonClipping from "polygon-clipping";
import { Box3, ShapeUtils, Vector2, Vector3 } from "three";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🧪️tests/🧫️fixtures/projections.schema.json";
import cases from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🧪️tests/🧫️fixtures/projections.json";

test("the physical envelopes place triangular and concave projection casters on the intended edges", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const normal = new Vector3().fromArray(row.normal).normalize();
    const right = new Vector3().crossVectors(new Vector3(0, 0, 1), normal).normalize();
    const up = new Vector3().crossVectors(normal, right);
    const points = row.ring.map((vertex) => new Vector3().fromArray(vertex));
    const plane = new Vector3().fromArray(row.origin).dot(normal);
    const [left, rightmost] = [Math.min, Math.max].map((fn) => fn(...points.map((point) => point.dot(right))));
    const [bottom, top] = [Math.min, Math.max].map((fn) => fn(...points.map((point) => point.dot(up))));
    const ranges = [
      [[left!, top! + row.offset], [rightmost!, top! + row.offset]],
      [[left! - row.offset, bottom!], [left! - row.offset, top!]],
      [[rightmost! + row.offset, bottom!], [rightmost! + row.offset, top!]],
    ];
    for (const [index, span] of ranges.entries()) {
      const corners = span.flatMap(([x, y]) => [0, row.depth].map((depth) => right.clone().multiplyScalar(x!).addScaledVector(up, y!).addScaledVector(normal, plane + depth)));
      const bounds = new Box3().setFromPoints(corners);
      expect([bounds.min.toArray(), bounds.max.toArray()]).toEqual(row.bounds[index]!);
    }
  }
});

test("an exterior overhang casts the measured shadow on the triangular aperture", () => {
  const aperture = cases.find((row) => row.shadowAreaM2 !== undefined)!;
  const [minimum, maximum] = aperture.bounds[0]!;
  const ring = aperture.ring.map(([x, , z]) => [x!, z!] as [number, number]);
  ring.push(ring[0]!);
  const x0 = minimum[0]!, x1 = maximum[0]!, upper = maximum[2]!, lower = upper - aperture.depth;
  const outline: [number, number][] = [[x0, lower], [x1, lower], [x1, upper], [x0, upper], [x0, lower]];
  const shadow = polygonClipping.intersection([ring], [outline]);
  const area = shadow.reduce((sum, component) => sum + Math.abs(ShapeUtils.area(component[0]!.map(([x, y]) => new Vector2(x, y)))), 0);
  expect(area).toBeCloseTo(aperture.shadowAreaM2!, 12);
});

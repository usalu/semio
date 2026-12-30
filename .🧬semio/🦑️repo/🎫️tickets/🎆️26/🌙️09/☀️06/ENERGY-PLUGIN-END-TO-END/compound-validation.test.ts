import {expect, test} from "bun:test";
import Ajv from "ajv";
import {Plane, Vector3} from "three";
import data from "./compound-glazed-fixture.json" with {type: "json"};
import schema from "./compound-glazed.schema.json" with {type: "json"};

type Point = number[];
type Aperture = {id: number; host: number; ring: Point[]};
const vector = (point: Point) => new Vector3(...point as [number, number, number]);

function validate(host: number, before: Aperture[], replacement: Aperture[], polygon: Point[]): boolean {
  if (new Set(replacement.map(item => item.id)).size !== replacement.length) return false;
  if (replacement.some(item => !before.some(original => original.id === item.id && original.host === host))) return false;
  const plane = new Plane().setFromCoplanarPoints(vector(polygon[0]!), vector(polygon[1]!), vector(polygon[2]!));
  return before.filter(item => item.host === host).every(item => {
    const ring = replacement.find(candidate => candidate.id === item.id)?.ring ?? item.ring;
    return ring.length === 0 || ring.length >= 3 && ring.every(point => point.every(Number.isFinite) && Math.abs(plane.distanceToPoint(vector(point))) < 1e-10);
  });
}

test("compound validation checks omitted authored rings and every replacement identity", () => {
  expect(new Ajv().validate(schema, data)).toBe(true);
  const before = data.before.apertures, after = data.after.apertures, polygon = data.after.surface;
  expect(validate(data.surfaceId, before, after.slice(0, 2), polygon)).toBe(true);
  expect(validate(data.surfaceId, before, after.slice(0, 1), polygon)).toBe(false);
  expect(validate(data.surfaceId, before, [after[0]!, after[0]!], polygon)).toBe(false);
  expect(validate(data.surfaceId, before, [{...after[0]!, id: 99}], polygon)).toBe(false);
  const foreign = [{...before[0]!, host: 99}, ...before.slice(1)];
  expect(validate(data.surfaceId, foreign, after, polygon)).toBe(false);
  const short = [{...after[0]!, ring: after[0]!.ring.slice(0, 2)}, ...after.slice(1)];
  expect(validate(data.surfaceId, before, short, polygon)).toBe(false);
  const invalid = structuredClone(after);
  invalid[0]!.ring[0]![0] = Number.NaN;
  expect(validate(data.surfaceId, before, invalid, polygon)).toBe(false);
  expect(validate(data.surfaceId, before, before, data.before.surface)).toBe(true);
});

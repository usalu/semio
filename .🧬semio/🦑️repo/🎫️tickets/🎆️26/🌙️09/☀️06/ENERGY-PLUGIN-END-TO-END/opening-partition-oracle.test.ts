import {expect, test} from "bun:test";
import Ajv from "ajv";
import {intersection, difference, union} from "polygon-clipping";
import {ShapeUtils, Vector2} from "three";

const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🧪️tests/🧫️fixtures/opening-partition.json").json();
const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/🧪️tests/🧫️fixtures/opening-partition.schema.json").json();
const polygon = ({min, max}: any): any => [[[min[0], min[1]], [max[0], min[1]], [max[0], max[1]], [min[0], max[1]], [min[0], min[1]]]];
const area = (multi: any): number => multi.reduce((sum: number, poly: number[][][]) => sum + poly.reduce((part, ring, index) => {
  const shape = ring.map(point => new Vector2(point[0], point[1]));
  return part + (index ? -1 : 1) * Math.abs(ShapeUtils.area(shape));
}, 0), 0);

test("neutral cases agree with independent clipping and geometry", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const host = polygon(row.host);
    const all = row.openings.map((item: any) => polygon(item.bounds));
    if (row.error === "duplicate") {
      expect(new Set(row.openings.map((item: any) => item.family + ":" + item.id)).size).toBeLessThan(row.openings.length);
    } else if (row.error === "area") {
      expect(row.openings.some((item: any) => Math.abs(area([polygon(item.bounds)]) - item.area) > 1e-6)).toBe(true);
    } else if (row.error === "outside") {
      expect(all.some((shape: any) => area(difference(shape, host)) > 0)).toBe(true);
    } else if (row.error === "overlap") {
      expect(area(intersection(all[0], all[1]))).toBeGreaterThan(0);
    } else {
      const covered = all.length ? area(union(...all)) : 0;
      expect(area([host])).toBeCloseTo(row.gross, 10);
      expect(area([host]) - covered).toBeCloseTo(row.net, 10);
      expect(all.every((shape: any) => area(difference(shape, host)) === 0)).toBe(true);
    }
  }
});

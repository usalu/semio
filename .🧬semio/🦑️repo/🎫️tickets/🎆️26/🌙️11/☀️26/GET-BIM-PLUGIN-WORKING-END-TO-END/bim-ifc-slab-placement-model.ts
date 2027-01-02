import assert from "node:assert/strict";
import { ifcSlabPlacementExpectedV1 as expected } from "./bim-ifc-slab-placement-fixture.ts";

type Fields = Record<string, unknown>;
const near = (value: number, target: number) => Math.abs(value - target) <= 0.000002;
function record(value: unknown): Fields {
  assert.ok(value && typeof value === "object" && !Array.isArray(value), "Expected native model object");
  return value as Fields;
}
function member(map: Fields, key: unknown): Fields {
  assert.ok(typeof key === "string" && Object.hasOwn(map, key), "Missing native model key " + String(key));
  return record(map[key]);
}
function finite(value: unknown): number {
  assert.ok(typeof value === "number" && Number.isFinite(value), "Invalid native IFC distance");
  return value;
}

/** 🪪 Verifies each imported slab’s independently authored footprint and full vertical span. */
export function verifyIfcSlabPlacementV1(value: unknown): Readonly<{ slabs: number }> {
  const model = record(value);
  const slabs = record(model.slabs), storeys = record(model.storeys);
  assert.equal(Object.keys(slabs).length, expected.slabs.length, "Unexpected IFC slab population");
  const datumKey = "ifc-0000000000000000000003";
  const datum = member(storeys, datumKey);
  const building = member(record(model.buildings), datum.building);
  const storeyLevel = finite(datum.level);
  const levels = Object.values(storeys).map(record).filter(row => row.building === datum.building && finite(row.level) >= 0 && finite(row.level) < storeyLevel);
  assert.equal(datum.name, "Datum");
  assert.equal(storeyLevel, 1);
  assert.deepEqual(levels.map(row => row.level), [0], "Expected the exact base storey below Datum");
  const elevation = finite(building.elevation) + levels.reduce((height, row) => height + finite(row.height), 0);
  assert.ok(near(elevation, expected.storeyElevation), "IFC storey datum was not preserved");

  const types = record(model.slab_types);
  for (const item of expected.slabs) {
    const { guid, name, bounds: [[x0, x1], [y0, y1], [low, high]] } = item;
    const row = member(slabs, "ifc-" + guid);
    assert.equal(row.name, name);
    assert.equal(row.storey, datumKey);
    assert.ok(row.slope == null, "Horizontal IFC slab gained slope");
    assert.ok(row.holes === undefined || Array.isArray(row.holes) && row.holes.length === 0, "IFC slab gained holes");
    const type = member(types, row.slab_type);
    if ("ifcTypeGuid" in item) {
      assert.equal(row.slab_type, "ifc-" + item.ifcTypeGuid, "IFC slab type identity changed");
      assert.equal(type.name, item.ifcTypeName, "IFC slab type name changed");
    }
    const { layers } = type;
    assert.ok(Array.isArray(layers) && layers.length > 0, "Missing imported slab construction");
    const thickness = layers.reduce((sum, item) => {
      const distance = finite(record(item).thickness);
      assert.ok(distance > 0, "Invalid native slab layer thickness");
      return sum + distance;
    }, 0);
    const top = elevation + finite(row.offset);
    assert.ok(near(top, high) && near(top - thickness, low), "Imported slab vertical span differs: " + name);

    assert.ok(Array.isArray(row.boundary) && row.boundary.length === 4, "Expected four slab corners");
    const corners = row.boundary.map(value => {
      const vertex = record(value), point = record(vertex.point);
      assert.equal(vertex.bulge ?? 0, 0, "Straight IFC footprint gained a curve");
      return [finite(point.x), finite(point.y)] as const;
    });
    const wanted = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]] as const;
    assert.ok(wanted.every(([x, y]) => corners.some(([a, b]) => near(a, x) && near(b, y))), "Imported slab footprint differs: " + name);
    const edges = corners.map(([x, y], i) => {
      const [a, b] = corners[(i + 1) % corners.length]!;
      return near(x, a) !== near(y, b);
    });
    assert.ok(edges.every(Boolean), "Imported slab boundary is crossed or unordered: " + name);
  }
  return { slabs: expected.slabs.length };
}

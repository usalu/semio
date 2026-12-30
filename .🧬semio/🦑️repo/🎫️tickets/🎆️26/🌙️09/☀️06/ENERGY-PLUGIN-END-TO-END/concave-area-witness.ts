import {strict as assert} from "node:assert";
import {ShapeUtils, Triangle, Vector2, Vector3} from "three";
import fixture from "./concave-solver.fixture.json" with {type: "json"};

for (const row of fixture.cases) {
  const ring = row.ringM.map(([x, y]) => row.rotateAndTranslate
    ? new Vector2(40 + 0.6*x - 0.8*y, -20 + 0.8*x + 0.6*y)
    : new Vector2(x, y));
  const spatial = ring.map(point => new Vector3(point.x, point.y, 0));
  const triangles = ShapeUtils.triangulateShape(ring, []);
  const physicalArea = triangles.reduce((area, [a, b, c]) => area + new Triangle(spatial[a], spatial[b], spatial[c]).getArea(), 0);
  let unsignedFanArea = 0;
  for (let index = 1; index + 1 < ring.length; index++) {
    unsignedFanArea += new Triangle(spatial[0], spatial[index], spatial[index+1]).getArea();
  }
  assert.ok(Math.abs(physicalArea - row.areaM2) < 1e-10, row.id);
  assert.ok(Math.abs(unsignedFanArea - row.unsignedFanM2) < 1e-10, row.id);
  console.log(JSON.stringify({case: row.id, physicalArea, unsignedFanArea, triangles}));
}

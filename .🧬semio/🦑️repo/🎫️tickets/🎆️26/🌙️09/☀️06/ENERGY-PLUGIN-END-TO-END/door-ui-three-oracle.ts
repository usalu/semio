import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Vector3, Triangle, Plane } from "three";
const input = JSON.parse(readFileSync(new URL("./door-ui-geometry-fixture.json", import.meta.url), "utf8"));
const origin = new Vector3(...input.wall.origin), u = new Vector3(...input.wall.u), v = new Vector3(...input.wall.v);
const plane = new Plane().setFromCoplanarPoints(origin, origin.clone().add(u), origin.clone().add(v));
for (const test of input.cases) {
  const [x0, y0, x1, y1] = test.rect;
  const point = (x: number, y: number) => origin.clone().addScaledVector(u, x).addScaledVector(v, y);
  const [a, b, c, d] = [point(x0,y0), point(x1,y0), point(x1,y1), point(x0,y1)];
  const area = new Triangle(a,b,c).getArea() + new Triangle(a,c,d).getArea();
  assert.ok(Math.abs(area - test.expectedArea) < 1e-10, test.name);
  const inside = [a,b,c,d].every(p => { const q = p.clone().sub(origin); const x = q.dot(u), y = q.dot(v); return Math.abs(plane.distanceToPoint(p)) < 1e-10 && x >= -1e-10 && x <= input.wall.width + 1e-10 && y >= -1e-10 && y <= input.wall.height + 1e-10; });
  assert.equal(inside, test.inside, test.name);
}
console.log(`Three.js checked ${input.cases.length} wall-plane area and containment cases`);

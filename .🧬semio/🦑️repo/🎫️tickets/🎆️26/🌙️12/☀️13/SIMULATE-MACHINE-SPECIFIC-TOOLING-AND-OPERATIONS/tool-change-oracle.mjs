import fs from 'node:fs';
import assert from 'node:assert/strict';
import { Box3, Sphere, Vector3 } from 'three';

const fixture = JSON.parse(fs.readFileSync(new URL('./tool-change-fixture.json', import.meta.url), 'utf8'));
const box = new Box3(new Vector3(...fixture.stock.min), new Vector3(...fixture.stock.max));
for (const test of fixture.cases) {
  const center = new Vector3(...test.probeCenter);
  const flange = new Vector3(...test.flange);
  const sphere = new Sphere(center, test.probeRadius);
  const nearest = box.clampPoint(center, new Vector3());
  const top = box.max.z;
  const touching = new Sphere(center, sphere.radius + 1e-10).intersectsBox(box) && Math.abs(center.distanceTo(nearest) - sphere.radius) < 1e-10 && Math.abs(nearest.z - top) < 1e-10;
  const supported = center.x - sphere.radius >= box.min.x && center.x + sphere.radius <= box.max.x && center.y - sphere.radius >= box.min.y && center.y + sphere.radius <= box.max.y;
  const coaxial = Math.abs(center.x - flange.x) < 1e-10 && Math.abs(center.y - flange.y) < 1e-10 && flange.z > center.z;
  const valid = touching && supported && coaxial && flange.length() <= test.reach && test.changeTime <= 30 && test.toolRadius <= 0.15 && Number.isInteger(test.toolIndex) && [0.04, 0.08, 0.12][test.toolIndex - 1] === test.toolRadius;
  assert.equal(valid, test.accepted, test.id);
  if (valid) assert.ok(Math.abs((flange.z - nearest.z) - test.calibratedLength) < 1e-10, test.id);
}
console.log('tool-change fixture: independent three.js geometry agrees');

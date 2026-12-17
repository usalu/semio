import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box3, Line3, Plane, Vector3 } from "three";

const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/sheet-shear.json", "utf8"));
const sheet = new Box3(new Vector3(...fixture.sheet.min), new Vector3(...fixture.sheet.max));
const near = (a, b) => assert(Math.abs(a - b) < 1e-12, `${a} differs from ${b}`);
const volume = body => body.getSize(new Vector3()).toArray().reduce((a, b) => a * b, 1);
for (const row of fixture.cases) {
  const { gap, length, maxThickness, rake } = { ...fixture.operation, ...row };
  const contact = new Vector3(...(row.position ?? fixture.operation.pose.position));
  const knife = new Line3(
    new Vector3(contact.x - length / 2, contact.y + gap / 2, contact.z),
    new Vector3(contact.x + length / 2, contact.y + gap / 2, contact.z + Math.tan(rake) * length),
  );
  const plane = new Plane(new Vector3(0, 1, 0), -contact.y);
  const thickness = sheet.getSize(new Vector3()).z;
  const valid = (row.material ?? fixture.sheet.material) === "mildSteel" && (row.stockAngle ?? 0) === 0
    && gap > 0 && gap < thickness && thickness <= maxThickness && rake >= 0 && rake < Math.PI / 2
    && contact.z === sheet.max.z && knife.start.x <= sheet.min.x && knife.end.x >= sheet.max.x
    && plane.distanceToPoint(sheet.min) < 0 && plane.distanceToPoint(sheet.max) > 0;
  assert.equal(valid, row.valid, row.id);
  if (!valid) continue;

  const lower = sheet.clone().intersect(new Box3(new Vector3(-Infinity, -Infinity, -Infinity), new Vector3(Infinity, contact.y, Infinity)));
  const upper = sheet.clone().intersect(new Box3(new Vector3(-Infinity, contact.y, -Infinity), new Vector3(Infinity, Infinity, Infinity)));
  near(volume(lower), fixture.expected.volumes[0]);
  near(volume(upper), fixture.expected.volumes[1]);
  near(volume(lower) + volume(upper), fixture.expected.unchangedVolume);
  near(plane.distanceToPoint(lower.max), 0);
  near(plane.distanceToPoint(upper.min), 0);
  near(lower.clone().intersect(upper).getSize(new Vector3()).y, 0);
  near(knife.delta(new Vector3()).angleTo(new Vector3(1, 0, 0)), rake);
  near(knife.end.z - (thickness + knife.delta(new Vector3()).z), sheet.min.z);
}
console.log("Three.js agrees with opposing-blade stroke, stock fit, split plane and conserved sheet volume");

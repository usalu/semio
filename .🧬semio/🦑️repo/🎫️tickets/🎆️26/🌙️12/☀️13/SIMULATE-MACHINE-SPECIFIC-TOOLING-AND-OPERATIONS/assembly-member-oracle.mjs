import assert from "node:assert/strict";
import { Box3, Vector3 } from "three";

const fixture = await Bun.file("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/member-placement.json").json();
const box = ([min, max]) => new Box3(new Vector3(...min), new Vector3(...max));
for (const row of fixture.cases) {
  const origin = new Vector3(...row.origin);
  const size = new Vector3(...(row.dimensions ?? fixture.dimensions));
  const placed = new Box3(origin, origin.clone().add(size));
  const extent = placed.getSize(new Vector3());
  const obstacles = [fixture.stock, ...(row.obstacle ? [row.obstacle] : [])].map(box);
  const intersections = obstacles.map(obstacle => obstacle.clone().intersect(placed));
  const valid = extent.toArray().every(value => value > 0) && !intersections.some(intersection => {
    const size = intersection.getSize(new Vector3());
    return size.x * size.y * size.z > 0;
  });
  assert.equal(valid, Boolean(row.bounds), row.id);
  if (!valid) continue;
  assert.deepEqual([placed.min.toArray(), placed.max.toArray()], row.bounds);
  const contact = intersections[0].getSize(new Vector3());
  const expected = placed.min.z === obstacles[0].max.z && contact.x > 0 && contact.y > 0 ? placed.min.z : undefined;
  assert.equal(expected, row.contactHeight, row.id);
}
console.log(`${fixture.cases.length} independent assembly-member fixture cases passed`);

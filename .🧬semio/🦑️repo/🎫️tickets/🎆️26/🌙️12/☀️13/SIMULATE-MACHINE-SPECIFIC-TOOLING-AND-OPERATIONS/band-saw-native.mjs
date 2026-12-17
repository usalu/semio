import assert from "node:assert/strict";
const fixture = await Bun.file("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/band-saw-curve.json").json();
const cases = fixture.cases.map(test => {
  const { min, max } = structuredClone(fixture.stock);
  let points = structuredClone(test.points ?? fixture.points);
  let direction = 1;
  for (const [axis, flag] of ["reflectX", "reflectY"].entries()) {
    if (!test[flag]) continue;
    [min[axis], max[axis]] = [-max[axis], -min[axis]];
    points.forEach(point => { point[axis] *= -1; });
    direction *= -1;
  }
  if (test.reverse) { points.reverse(); direction *= -1; }
  const [[x, y], [ax, ay], [bx, by]] = points;
  return [...["kerf", "width", "minimumRadius", "throat", "maxHeight"].map(key => test[key] ?? fixture.blade[key]),
    Number(test.materialIsTimber ?? true), x, y, test.entryZ ?? max[2], ax - x, ay - y, bx - x, by - y,
    ...min, ...max, Number(test.valid), direction, fixture.expected.remainingVolume].join(" ");
});
for (const test of fixture.pickCases) {
  cases.push([...test.position, ...fixture.stock.min, ...fixture.stock.max, Number(test.snapped !== null),
    ...(test.snapped ?? [0, 0, 0])].join(" "));
}
const run = Bun.spawnSync([Bun.argv[2]], { stdin: Buffer.from(cases.join("\n")) });
assert.equal(run.exitCode, 0, run.stderr.toString());
console.log(`Band saw: ${cases.length} pure native fixtures passed`);

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Box3, CylinderGeometry, Vector2, Vector3 } from "three";

const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/concrete-vibration.json", "utf8"));
const stock = new Box3(new Vector3(...fixture.stock.min), new Vector3(...fixture.stock.max));
const near = (actual, expected, tolerance = 1e-7) => assert(Math.abs(actual - expected) < tolerance, `${actual} differs from ${expected}`);
const volume = shape => shape.getSize(new Vector3()).toArray().reduce((a, b) => a * b, 1);
near(volume(stock), fixture.expected.stockVolume);

function cylinder(radius, depth, [x, y, top]) {
  const shape = new CylinderGeometry(radius, radius, depth, 2048);
  shape.rotateX(Math.PI / 2);
  shape.translate(x, y, top - depth / 2);
  shape.computeBoundingBox();
  return shape;
}

for (const row of fixture.cases) {
  const { pose: defaults, ...settings } = fixture.operation;
  const { needleRadius, needleLength, immersionDepth, actionRadius, durationSeconds } = { ...settings, ...row };
  const [x, y, top] = row.position ?? defaults.position;
  const aligned = (row.angle ?? defaults.angle) === 0;
  const needle = cylinder(needleRadius, immersionDepth, [x, y, top]);
  const bounds = needle.boundingBox.clone().expandByScalar(-1e-7);
  const valid = row.fresh && aligned && Math.abs(top - stock.max.z) < 1e-7
    && actionRadius >= needleRadius && immersionDepth <= needleLength && durationSeconds > 0
    && stock.containsBox(bounds);
  assert.equal(valid, row.valid, row.id);
  if (!valid) continue;

  const influence = cylinder(actionRadius, immersionDepth, [x, y, top]);
  assert.equal(!stock.containsBox(influence.boundingBox.clone().expandByScalar(-1e-7)), row.influenceClipsStock ?? false, row.id);
  if (row.id === "fresh-center") {
    for (const [bounds, expected] of [[needle.boundingBox, fixture.expected.needleBounds], [influence.boundingBox, fixture.expected.influenceBounds]]) {
      bounds.min.toArray().forEach((value, i) => near(value, expected[0][i]));
      bounds.max.toArray().forEach((value, i) => near(value, expected[1][i]));
    }
    const points = influence.attributes.position;
    let derived = 0;
    for (let i = 0; i < influence.index.count; i += 3) {
      const [a, b, c] = [i, i + 1, i + 2].map(j => new Vector3().fromBufferAttribute(points, influence.index.getX(j)));
      derived += a.dot(b.cross(c)) / 6;
    }
    near(Math.abs(derived), fixture.expected.fullInfluenceVolume, 5e-7);
  }
}
let previous;
let passes = 0;
let dwellSeconds = 0;
for (const row of fixture.sequence) {
  const center = new Vector2(...row.position);
  const admitted = previous === undefined || previous.distanceTo(center) < 2 * fixture.operation.actionRadius;
  assert.equal(admitted, row.admitted);
  if (admitted) {
    previous = center;
    passes++;
    dwellSeconds += fixture.operation.durationSeconds;
  }
  assert.deepEqual([passes, dwellSeconds], [row.passes, row.dwellSeconds]);
}
console.log("Three.js agrees with needle bounds, affected volume, immersion cases, and insertion overlap");

if (Bun.argv.includes("--native")) {
  const binary = fileURLToPath(new URL(`./🗑️generated/concrete-vibration-native${process.platform === "win32" ? ".exe" : ""}`, import.meta.url));
  const encode = (name, row) => {
    const operation = { ...fixture.operation, ...row };
    return [name, row.fresh === false ? "set" : "fresh", ...fixture.stock.min, ...fixture.stock.max,
      operation.needleRadius, operation.needleLength, operation.immersionDepth, operation.actionRadius, operation.durationSeconds,
      ...(row.position ?? operation.pose.position), row.angle ?? operation.pose.angle].join(" ");
  };
  const input = [...fixture.cases.map(row => encode("case", row)), ...fixture.sequence.map(row => encode("sequence", row))].join("\n");
  const native = Bun.spawn([binary], { stdin: new Blob([input]), stdout: "pipe", stderr: "pipe" });
  const [output, error, status] = await Promise.all([new Response(native.stdout).text(), new Response(native.stderr).text(), native.exited]);
  assert.equal(status, 0, error);
  const result = output.trim().split("\n").map(row => row.split(" ").map(Number));
  assert.equal(result.length, fixture.cases.length + fixture.sequence.length);
  for (const [index, row] of fixture.cases.entries()) {
    assert.equal(result[index][0], Number(row.valid), row.id);
    if (row.id === "fresh-center") result[index].slice(1).forEach((value, i) => near(value, fixture.expected.influenceBounds.flat()[i], 1e-12));
  }
  for (const [index, row] of fixture.sequence.entries()) {
    assert.deepEqual(result[fixture.cases.length + index], [Number(row.admitted), row.passes, row.dwellSeconds]);
  }
  console.log("The Rust evaluator matches all fixture cases and insertion sequences");
}

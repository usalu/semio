/** 🔮️ Third-party pose oracle (three.js): a box's centre is its minimum corner plus the rotated half size. Run with `node <this file> <repo root>`. */
const { readFileSync } = require("node:fs");
const { join, resolve } = require("node:path");

const { Quaternion, Vector3 } = require(require.resolve("three", { paths: [process.argv[2]] }));
const fixture = JSON.parse(readFileSync(join(resolve(__dirname, ".."), "🧫️fixtures", "🔣️.json"), "utf8"));
const failed = [];
for (const { row, centre } of fixture.poses) {
  const shape = fixture.document.parts.find((part) => part.id === row.partId).shape;
  const { x, y, z, qx, qy, qz, qw } = row.pose;
  const found = new Vector3(shape.width / 2, shape.depth / 2, shape.height / 2).applyQuaternion(new Quaternion(qx, qy, qz, qw)).add(new Vector3(x, y, z));
  if (found.distanceTo(new Vector3(...centre)) > 1e-9) failed.push(`${row.partId}#${row.copy}: ${found.toArray()} instead of ${centre}`);
}
console.log(JSON.stringify({ checked: fixture.poses.length, failed }));
process.exitCode = failed.length ? 1 : 0;

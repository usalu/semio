import { readFile } from "node:fs/promises";
import { Vector3 } from "three";

const path = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/disc-orientation.json";
const cases = JSON.parse(await readFile(path, "utf8"));
for (const { orientation, angle, normal } of cases) {
  const actual = new Vector3(0, 0, 1);
  if (orientation.kind === "edgeOn") actual.applyAxisAngle(new Vector3(0, 1, 0), Math.PI / 2);
  if (orientation.kind === "bevel") actual.applyAxisAngle(new Vector3(0, 1, 0), Math.PI / 2 + angle);
  if (orientation.kind === "miter") actual.applyAxisAngle(new Vector3(-Math.sin(angle), Math.cos(angle), 0), Math.PI / 2);
  if (actual.toArray().some((value, index) => Math.abs(value - normal[index]) > 1e-12)) throw new Error(orientation.kind);
}
console.log(`Three.js matched ${cases.length} disc orientation cases`);

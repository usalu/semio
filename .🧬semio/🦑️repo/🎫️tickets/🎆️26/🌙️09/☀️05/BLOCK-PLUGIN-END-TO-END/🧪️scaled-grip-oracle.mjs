import { readFileSync } from "node:fs";
import { Matrix4, Quaternion, Vector3 } from "three";
const path = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/scaled-grip.json";
const cases = JSON.parse(readFileSync(path, "utf8"));
for (const row of cases) {
  const { origin = [0,0,0], orientation = [0,0,0,1], scale = [1,1,1] } = row.part["3d"];
  const axes = typeof scale === "number" ? [scale,scale,scale] : scale;
  const matrix = new Matrix4().compose(new Vector3(...origin), new Quaternion(...orientation), new Vector3(...axes));
  const actual = new Vector3(...row.grip["3d"].position).applyMatrix4(matrix).toArray();
  if (actual.some((v, i) => Math.abs(v - row.expected[i]) > 1e-10)) throw new Error(JSON.stringify({row,actual}));
}
console.log(`Three.js matrix validates ${cases.length} scaled grip vectors`);

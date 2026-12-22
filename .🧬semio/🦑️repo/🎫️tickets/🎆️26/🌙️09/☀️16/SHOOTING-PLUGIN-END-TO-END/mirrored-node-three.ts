import * as THREE from "three";
import { readFileSync } from "node:fs";
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🦴️glb-decode/🧪️tests/🔣️mirrored-transform.csv";
for (const row of readFileSync(path, "utf8").trim().split("\n").slice(1)) {
  const [x, y, z, indices] = row.split(",");
  const matrix = new THREE.Matrix4().makeScale(+x, +y, +z);
  const vertices = [new THREE.Vector3(0, 0, 0), new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 1, 0)].map((point) => point.applyMatrix4(matrix));
  const points = [...indices].map((index) => vertices[+index]);
  const face = new THREE.Triangle(points[0], points[1], points[2]).getNormal(new THREE.Vector3());
  const normal = new THREE.Vector3(0, 0, 1).applyNormalMatrix(new THREE.Matrix3().getNormalMatrix(matrix));
  if (face.dot(normal) < 0.999999) throw Error(row);
  console.log(row, face.dot(normal));
}

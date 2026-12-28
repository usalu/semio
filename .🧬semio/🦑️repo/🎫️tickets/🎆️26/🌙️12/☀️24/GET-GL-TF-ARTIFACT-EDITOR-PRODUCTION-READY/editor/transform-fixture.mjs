import * as THREE from "three";
import { writeFileSync } from "node:fs";

const cases = [
  { translation: [1, 2, 3], euler: [30, -45, 60], scale: [2, 0.5, 1.5] },
  { translation: [-4, 0, 7.5], euler: [0, 90, 0], scale: [1, 1, 1] },
  { translation: [0, 0, 0], euler: [170, 10, -80], scale: [-1, 2, 3] },
];
const parent = new THREE.Matrix4().compose(new THREE.Vector3(5, -1, 2), new THREE.Quaternion().setFromEuler(new THREE.Euler(0.3, 0.2, -0.4)), new THREE.Vector3(2, 2, 2));
const out = cases.map((entry) => {
  const rotation = new THREE.Quaternion().setFromEuler(new THREE.Euler(...entry.euler.map(THREE.MathUtils.degToRad), "XYZ"));
  const matrix = new THREE.Matrix4().compose(new THREE.Vector3(...entry.translation), rotation, new THREE.Vector3(...entry.scale));
  const shown = new THREE.Euler().setFromQuaternion(rotation, "XYZ");
  return { ...entry, quaternion: rotation.toArray(), matrix: matrix.toArray(), eulerBack: [shown.x, shown.y, shown.z].map(THREE.MathUtils.radToDeg), inverse: matrix.clone().invert().toArray(), underParent: new THREE.Matrix4().multiplyMatrices(parent, matrix).toArray() };
});
writeFileSync(process.argv[2], JSON.stringify({ parent: parent.toArray(), cases: out }, null, 2) + "\n");

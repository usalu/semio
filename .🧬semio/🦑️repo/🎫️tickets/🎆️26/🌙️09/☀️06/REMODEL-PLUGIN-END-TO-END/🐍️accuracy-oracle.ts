/** 🔬️ Independent scoring of an accuracy dump with third-party geometry (three.js, mathjs): similarity alignment by Horn's quaternion method, pose errors, reprojection, point-to-cube and mesh measures, compared with the Rust test's numbers.
 * Usage (repo root): bun <this file> <dump.json> */
import { readFileSync } from "node:fs";
import { eigs } from "mathjs";
import { Box3, Quaternion, Triangle, Vector3, BufferGeometry, Float32BufferAttribute } from "three";
import { mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";

const subset = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any";
const truth = JSON.parse(readFileSync(`${subset}/📚️examples/🛰️synthetic-orbit/🖼️assets/🔮️ground-truth.json`, "utf8"));
const law = JSON.parse(readFileSync(`${subset}/✏️editor/🧵️reconstruction-session/🧪️tests/🧫️fixtures/🎯️accuracy.json`, "utf8"));
const dump = JSON.parse(readFileSync(process.argv[2], "utf8"));
const half: number = law.cube.halfExtent;
const spacing: number = law.truthSampleSpacing;
const vec = (a: number[]) => new Vector3(a[0], a[1], a[2]);
const quat = (w: number[]) => new Quaternion(w[1], w[2], w[3], w[0]).normalize();

const worldToCamera: Quaternion[] = dump.cameras.map((c: any) => quat(c.rotationWxyzWorldToCamera));
const centres = dump.cameras.map((c: any, i: number) => vec(c.translation).negate().applyQuaternion(worldToCamera[i].clone().invert()));
const expected = dump.cameras.map((c: any) => vec(truth.extrinsics[c.frame].cameraCenterM));
const mean = (list: Vector3[]) => list.reduce((sum, v) => sum.add(v), new Vector3()).divideScalar(list.length);
const from = mean(centres), to = mean(expected);
const a = centres.map((v: Vector3) => v.clone().sub(from)), b = expected.map((v: Vector3) => v.clone().sub(to));
const s = [0, 1, 2].map((i) => [0, 1, 2].map((j) => a.reduce((sum: number, v: Vector3, k: number) => sum + v.getComponent(i) * b[k].getComponent(j), 0)));
const [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = s;
const horn = [[xx + yy + zz, yz - zy, zx - xz, xy - yx], [yz - zy, xx - yy - zz, xy + yx, zx + xz], [zx - xz, xy + yx, -xx + yy - zz, yz + zy], [xy - yx, zx + xz, yz + zy, -xx - yy + zz]];
const eigen = eigs(horn).eigenvectors.reduce((best, next) => (Number(next.value) > Number(best.value) ? next : best));
const vector = (eigen.vector as any).valueOf() as number[];
const rotation = quat(vector);
const scale = a.reduce((sum: number, v: Vector3, k: number) => sum + v.clone().applyQuaternion(rotation).dot(b[k]), 0) / a.reduce((sum: number, v: Vector3) => sum + v.lengthSq(), 0);
const align = (p: Vector3) => p.clone().sub(from).applyQuaternion(rotation).multiplyScalar(scale).add(to);

const rotationErrors = dump.cameras.map((c: any, i: number) => (rotation.clone().multiply(worldToCamera[i].clone().invert()).angleTo(quat(truth.extrinsics[c.frame].rotationWxyzCameraToWorld)) * 180) / Math.PI);
const centreErrors = centres.map((v: Vector3, i: number) => align(v).distanceTo(expected[i]));

let squared = 0;
for (const [camera, point, u, v] of dump.observations) {
  const c = dump.cameras[camera];
  const p = vec(dump.points[point]).applyQuaternion(worldToCamera[camera]).add(vec(c.translation));
  const [fx, fy, cx, cy, k1, k2] = c.intrinsics;
  const x = p.x / p.z, y = p.y / p.z, r2 = x * x + y * y, radial = 1 + k1 * r2 + k2 * r2 * r2;
  squared += (fx * x * radial + cx - u) ** 2 + (fy * y * radial + cy - v) ** 2;
}

const cube = new Box3(new Vector3(-half, -half, -half), new Vector3(half, half, half));
const cubeDistance = (p: Vector3) => (cube.containsPoint(p) ? Math.min(half - Math.abs(p.x), half - Math.abs(p.y), half - Math.abs(p.z)) : cube.distanceToPoint(p));
const quantile = (values: number[], q: number) => [...values].sort((x, y) => x - y)[Math.round((values.length - 1) * q)] ?? Infinity;
const sparse = dump.points.map((p: number[]) => cubeDistance(align(vec(p))));
const dense = dump.dense.map((p: number[]) => cubeDistance(align(vec(p))));
const vertices: Vector3[] = dump.positions.map((p: number[]) => align(vec(p)));
const triangles = dump.triangles.map(([i, j, k]: number[]) => new Triangle(vertices[i], vertices[j], vertices[k]));

const mesh: number[] = [];
for (const t of triangles) {
  const steps = Math.max(1, Math.ceil(Math.max(t.a.distanceTo(t.b), t.a.distanceTo(t.c), t.b.distanceTo(t.c)) / spacing));
  for (let i = 0; i < steps; i++)
    for (let j = 0; j < steps - i; j++) mesh.push(cubeDistance(t.a.clone().addScaledVector(t.b.clone().sub(t.a), (i + 1 / 3) / steps).addScaledVector(t.c.clone().sub(t.a), (j + 1 / 3) / steps)));
}
const samplesPerEdge = Math.round((2 * half) / spacing);
let total = 0, covered = 0;
const target = new Vector3();
for (const [axis, side] of [[0, 1], [0, -1], [1, 1], [2, 1], [2, -1]]) {
  for (let i = 0; i < samplesPerEdge; i++)
    for (let j = 0; j < samplesPerEdge; j++) {
      const p = new Vector3();
      p.setComponent(axis, side * half);
      p.setComponent((axis + 1) % 3, -half + (i + 0.5) * spacing);
      p.setComponent((axis + 2) % 3, -half + (j + 0.5) * spacing);
      total += 1;
      if (triangles.some((t: Triangle) => t.closestPointToPoint(p, target).distanceTo(p) <= law.thresholds.meshCompletenessRadius)) covered += 1;
    }
}
const soup = new BufferGeometry();
soup.setAttribute("position", new Float32BufferAttribute(dump.positions.flat(), 3));
soup.setIndex(dump.triangles.flat());
const surface = Array.from(mergeVertices(soup, 1e-7).index!.array);
const edges = new Map<string, [number, number]>();
for (const [i, j, k] of Array.from({ length: surface.length / 3 }, (_, t) => surface.slice(3 * t, 3 * t + 3)))
  for (const [x, y] of [[i, j], [j, k], [k, i]]) {
    const key = `${Math.min(x, y)}:${Math.max(x, y)}`;
    const [uses, winding] = edges.get(key) ?? [0, 0];
    edges.set(key, [uses + 1, winding + (x < y ? 1 : -1)]);
  }

const oracle: Record<string, number> = {
  registeredCameras: dump.cameras.length,
  maxRotationErrorDeg: Math.max(...rotationErrors),
  maxCentreRmse: Math.sqrt(centreErrors.reduce((sum: number, e: number) => sum + e * e, 0) / centreErrors.length),
  maxReprojectionRmsPx: Math.sqrt(squared / dump.observations.length),
  sparseSurfaceMedian: quantile(sparse, 0.5),
  sparseSurfaceP90: quantile(sparse, 0.9),
  denseSurfaceMedian: quantile(dense, 0.5),
  denseSurfaceP90: quantile(dense, 0.9),
  meshSurfaceMedian: quantile(mesh, 0.5),
  meshSurfaceP90: quantile(mesh, 0.9),
  meshMinCompleteness: covered / total,
  meshBoundaryEdges: [...edges.values()].filter(([uses]) => uses === 1).length,
  meshNonManifoldEdges: [...edges.values()].filter(([uses, winding]) => uses > 2 || (uses === 2 && winding !== 0)).length,
};
let disagreements = 0;
for (const [name, value] of Object.entries(oracle)) {
  const engine: number = dump.measured[name];
  const agrees = Math.abs(engine - value) <= 1e-3 * Math.max(1, Math.abs(value));
  disagreements += agrees ? 0 : 1;
  console.log(`${name.padEnd(22)} rust ${String(engine?.toFixed(4)).padStart(10)}  oracle ${value.toFixed(4).padStart(10)}  ${agrees ? "agree" : "DIFFER"}`);
}
console.log(`${Object.keys(oracle).length - disagreements} agree, ${disagreements} differ`);
process.exit(disagreements === 0 ? 0 : 1);

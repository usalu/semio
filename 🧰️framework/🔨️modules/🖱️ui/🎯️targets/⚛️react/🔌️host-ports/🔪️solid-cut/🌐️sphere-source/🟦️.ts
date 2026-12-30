/** 🧭️ Verifies the display mesh and placed frame of a certified spherical cutter operand. */
import * as THREE from "three";
import { isIconInstancedMesh, isIconLine, isIconMesh, isIconSkinnedMesh } from "../../🧊️scene-objects/🟦️.ts";
import { solidFaces, type CutPoint, type CutTriangle } from "../🟦️.ts";
import type { PlacedCutModel } from "../🧩️placed/🟦️.ts";

const MAX_FACES = 100_000;
const ROUNDING = 2 ** -22;

export interface VerifiedSphereSource {
  readonly center: CutPoint;
  readonly radius: number;
  readonly object: THREE.Mesh;
  readonly material: THREE.Material;
}

function sphereScale(matrix: THREE.Matrix4): number | undefined {
  const x = new THREE.Vector3().setFromMatrixColumn(matrix, 0), y = new THREE.Vector3().setFromMatrixColumn(matrix, 1), z = new THREE.Vector3().setFromMatrixColumn(matrix, 2);
  const a = x.length(), b = y.length(), c = z.length();
  const tolerance = 64 * Number.EPSILON * a;
  if (!(a > 0) || !matrix.elements.every(Number.isFinite) || Math.abs(a - b) > tolerance || Math.abs(a - c) > tolerance) return;
  if (Math.abs(x.dot(y)) > tolerance * b || Math.abs(x.dot(z)) > tolerance * c || Math.abs(y.dot(z)) > tolerance * c) return;
  return a;
}

/** 🌐️ Accepts a static, uniformly placed sphere whose mesh covers its boundary once. */
export function* verifySphereSource({ model, sphere }: PlacedCutModel): Generator<void, VerifiedSphereSource | undefined> {
  if (!sphere) return;
  const pending: THREE.Object3D[] = [model];
  let mesh: THREE.Mesh | undefined;
  while (pending.length) {
    yield;
    const object = pending.pop()!;
    if (!object.visible) continue;
    for (const child of object.children) pending.push(child);
    if (isIconLine(object) || isIconInstancedMesh(object) || isIconSkinnedMesh(object)) return;
    if (!isIconMesh(object)) continue;
    if (mesh || object.morphTargetInfluences?.length) return;
    mesh = object;
  }
  if (!mesh || Array.isArray(mesh.material) || !mesh.material.visible || !mesh.matrixWorld.equals(sphere.frame.matrixWorld)) return;
  const material = mesh.material;
  if (Object.values(material).some(value => value && typeof value === "object" && (value as THREE.Texture).isTexture)
    || (material as THREE.MeshStandardMaterial).vertexColors) return;
  const scale = sphereScale(sphere.frame.matrixWorld);
  const { radius, frame } = sphere.band;
  if (scale === undefined) return;
  const placedRadius = radius * scale, floatRadius = Math.fround(placedRadius);
  if (!Number.isFinite(floatRadius) || !(floatRadius > 0)) return;
  const origin = new THREE.Vector3(...frame.origin), worldCenter = origin.clone().applyMatrix4(sphere.frame.matrixWorld);
  if (!worldCenter.toArray().every(Number.isFinite)) return;

  const { geometry } = mesh;
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  if (!position || position.itemSize !== 3 || !(position.array instanceof Float32Array) || position.normalized) return;
  const count = index?.count ?? position.count;
  if (count < 12 || count % 3 || count > 3 * MAX_FACES || geometry.drawRange.start !== 0 || geometry.drawRange.count < count) return;
  const trials: CutTriangle<null>[] = [], points = new Map<number, THREE.Vector3>();
  const magnitude = Math.max(Math.abs(origin.x), Math.abs(origin.y), Math.abs(origin.z));
  const tolerance = ROUNDING * (magnitude + radius);
  if (tolerance > radius * 2e-5) return;
  const unit = (id: number) => {
    const known = points.get(id);
    if (known) return known;
    if (!Number.isInteger(id) || id < 0 || id >= position.count) return;
    const point = new THREE.Vector3().fromBufferAttribute(position, id).sub(origin);
    const length = Math.hypot(point.x, point.y, point.z);
    if (!Number.isFinite(length) || Math.abs(length - radius) > tolerance) return;
    const normalized = point.multiplyScalar(1 / length);
    points.set(id, normalized);
    return normalized;
  };
  let area = 0;
  const cross = new THREE.Vector3();
  for (let first = 0; first < count; first += 3) {
    if (first % 192 === 0) yield;
    const a = unit(index?.getX(first) ?? first), b = unit(index?.getX(first + 1) ?? first + 1), c = unit(index?.getX(first + 2) ?? first + 2);
    if (!a || !b || !c) return;
    const determinant = a.dot(cross.crossVectors(b, c));
    if (!(determinant > 64 * Number.EPSILON)) return;
    area += 2 * Math.atan2(determinant, 1 + a.dot(b) + b.dot(c) + c.dot(a));
    trials.push({ points: [a.toArray(), b.toArray(), c.toArray()], source: null });
  }
  if (Math.abs(area - 4 * Math.PI) > 2e-5) return;
  yield* solidFaces(trials);
  return { center: worldCenter.toArray(), radius: placedRadius, object: mesh, material };
}

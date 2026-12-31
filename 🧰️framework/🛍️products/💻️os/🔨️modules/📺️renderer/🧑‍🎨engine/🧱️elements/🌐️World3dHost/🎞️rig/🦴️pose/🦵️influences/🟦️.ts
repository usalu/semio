/** 🦵️ Binds a mesh's authored skin influences to its actual draw vertices. */
import { BufferAttribute, Matrix4, Vector3, type BufferGeometry } from "@semio-tech/ui-react";

/** 🧬️ The complete, normalized influence table in draw-vertex order. */
export type WorldSkinInfluences = { readonly stride: number; readonly joints: Uint16Array; readonly weights: Float32Array };
const layouts = new WeakMap<BufferGeometry, WorldSkinInfluences>();

/** 🦴️ Preserves vertex order or gathers by the expanded corner order. */
export function bindWorldSkinInfluences(
  geometry: BufferGeometry,
  vertexCount: number,
  order: ArrayLike<number> | null,
  joints?: ArrayLike<number>,
  weights?: ArrayLike<number>,
): void {
  if (!joints?.length && !weights?.length) return;
  const stride = vertexCount > 0 && joints ? joints.length / vertexCount : 0;
  if (!Number.isSafeInteger(vertexCount) || vertexCount <= 0 || !joints || !weights || !Number.isSafeInteger(stride) || stride < 4 || stride % 4 || weights.length !== joints.length) {
    throw new Error("surface skin requires complete four-influence sets per vertex");
  }
  for (let index = 0; index < joints.length; index += 1) {
    const joint = joints[index]!, weight = weights[index]!;
    if (!Number.isInteger(joint) || joint < 0 || joint > 0xffff || !Number.isFinite(weight) || weight < 0) {
      throw new Error("surface skin has an invalid joint index or weight");
    }
  }
  if (order) for (let index = 0; index < order.length; index += 1) {
    const vertex = order[index]!;
    if (!Number.isInteger(vertex) || vertex < 0 || vertex >= vertexCount) throw new Error("surface skin has an invalid corner vertex");
  }
  const count = order?.length ?? vertexCount;
  const indices = new Uint16Array(count * stride);
  let normalized = !order && weights instanceof Float32Array;
  for (let vertex = 0; vertex < vertexCount && normalized; vertex++) {
    let sum = 0;
    for (let slot = 0; slot < stride; slot++) sum += weights[vertex * stride + slot]!;
    normalized = Math.abs(sum - 1) < 1e-6;
  }
  const shares = normalized ? weights as Float32Array : new Float32Array(count * stride);
  for (let vertex = 0; vertex < count; vertex += 1) {
    const source = (order ? order[vertex]! : vertex) * stride;
    let sum = 0;
    for (let slot = 0; slot < stride; slot++) sum += weights[source + slot]!;
    for (let slot = 0; slot < stride; slot++) {
      indices[vertex * stride + slot] = joints[source + slot]!;
      if (!normalized) shares[vertex * stride + slot] = sum ? weights[source + slot]! / sum : Number(slot === 0);
    }
  }
  const firstJoints = stride === 4 ? indices : new Uint16Array(count * 4);
  const firstWeights = stride === 4 ? shares : new Float32Array(count * 4);
  if (stride !== 4) for (let vertex = 0; vertex < count; vertex++) {
    firstJoints.set(indices.subarray(vertex * stride, vertex * stride + 4), vertex * 4);
    firstWeights.set(shares.subarray(vertex * stride, vertex * stride + 4), vertex * 4);
  }
  geometry.setAttribute("skinIndex", new BufferAttribute(firstJoints, 4));
  geometry.setAttribute("skinWeight", new BufferAttribute(firstWeights, 4));
  layouts.set(geometry, { stride, joints: indices, weights: shares });
}

/** 📖️ Reads the complete influences owned by a drawn geometry. */
export function worldSkinInfluences(geometry: BufferGeometry): WorldSkinInfluences | undefined {
  return layouts.get(geometry);
}

/** 📍️ Applies all joint sets for CPU picking in the same bind space as the GPU. */
export function worldSkinVertex(influences: WorldSkinInfluences, matrices: ArrayLike<number>, bind: Matrix4, inverse: Matrix4): (index: number, target: Vector3) => Vector3 {
  const point = new Vector3(), transformed = new Vector3(), matrix = new Matrix4();
  return (index, target) => {
    point.copy(target).applyMatrix4(bind);
    target.set(0, 0, 0);
    const start = index * influences.stride;
    for (let slot = 0; slot < influences.stride; slot++) {
      const weight = influences.weights[start + slot]!;
      if (weight) target.addScaledVector(transformed.copy(point).applyMatrix4(matrix.fromArray(matrices as number[], influences.joints[start + slot]! * 16)), weight);
    }
    return target.applyMatrix4(inverse);
  };
}

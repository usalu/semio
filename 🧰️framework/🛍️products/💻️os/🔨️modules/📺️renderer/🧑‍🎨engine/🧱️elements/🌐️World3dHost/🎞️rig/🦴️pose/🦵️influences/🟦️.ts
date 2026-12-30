/** 🦵️ Binds a mesh's four authored skin influences to its actual draw vertices. */
import { BufferAttribute, type BufferGeometry } from "@semio-tech/ui-react";

/** 🦴️ Preserves vertex order or gathers by the expanded corner order without changing weights. */
export function bindWorldSkinInfluences(
  geometry: BufferGeometry,
  vertexCount: number,
  order: ArrayLike<number> | null,
  joints?: ArrayLike<number>,
  weights?: ArrayLike<number>,
): void {
  if (!joints?.length && !weights?.length) return;
  if (!Number.isSafeInteger(vertexCount) || vertexCount < 0 || !joints || !weights || joints.length !== vertexCount * 4 || weights.length !== vertexCount * 4) {
    throw new Error("surface skin requires four joint indices and weights per vertex");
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
  const indices = new Uint16Array(count * 4);
  const shares = !order && weights instanceof Float32Array ? weights : new Float32Array(count * 4);
  for (let vertex = 0; vertex < count; vertex += 1) {
    const source = (order ? order[vertex]! : vertex) * 4;
    for (let axis = 0; axis < 4; axis += 1) {
      indices[vertex * 4 + axis] = joints[source + axis]!;
      if (shares !== weights) shares[vertex * 4 + axis] = weights[source + axis]!;
    }
  }
  geometry.setAttribute("skinIndex", new BufferAttribute(indices, 4));
  geometry.setAttribute("skinWeight", new BufferAttribute(shares, 4));
}

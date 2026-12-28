/** 🌲️ Ray picking of large surfaces: a bounding volume hierarchy built on the first ray that reaches a geometry, so a
 * hover over a million triangles costs microseconds instead of a full triangle walk. Small geometry keeps three.js's own
 * raycast; large skinned and morphed geometry is picked through {@link ./🧭️deformed/🟦️.ts | its posed copy}.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}.
 */
import { BackSide, DoubleSide, FrontSide, Matrix4, Mesh, MeshBVH, Vector3, type Ray } from "@semio-tech/ui-react";
import { raycastWorldDeformed } from "./🧭️deformed/🟦️.ts";

export const WORLD_BVH_TRIANGLES = 100_000;

type Geometry = InstanceType<typeof Mesh>["geometry"];
type Raycast = InstanceType<typeof Mesh>["raycast"];

const HIERARCHIES = new WeakMap<Geometry, MeshBVH>();

export const worldSurfaceRaycast: Raycast = function (this: InstanceType<typeof Mesh>, raycaster, intersects) {
  const geometry = this.geometry;
  const triangles = (geometry.index?.count ?? geometry.getAttribute("position")?.count ?? 0) / 3;
  if (triangles < WORLD_BVH_TRIANGLES) return Mesh.prototype.raycast.call(this, raycaster, intersects);
  if (geometry.morphAttributes.position || geometry.hasAttribute("skinIndex")) return raycastWorldDeformed(this, raycaster, intersects);
  let hierarchy = HIERARCHIES.get(geometry);
  if (!hierarchy) HIERARCHIES.set(geometry, (hierarchy = new MeshBVH(geometry, { indirect: true })));
  const inverse = new Matrix4().copy(this.matrixWorld).invert();
  const local: Ray = raycaster.ray.clone().applyMatrix4(inverse);
  const materials = Array.isArray(this.material) ? this.material : [this.material];
  const side = materials.some((material) => material.side === DoubleSide) ? DoubleSide : materials[0]!.side === BackSide ? BackSide : FrontSide;
  const hit = hierarchy.raycastFirst(local, side);
  if (!hit) return;
  const point = new Vector3().copy(hit.point).applyMatrix4(this.matrixWorld);
  const distance = raycaster.ray.origin.distanceTo(point);
  if (distance < raycaster.near || distance > raycaster.far) return;
  intersects.push({ ...hit, point, distance, object: this } as (typeof intersects)[number]);
};

type Instanced = InstanceType<typeof Mesh> & { readonly count: number; readonly instanceMatrix: { readonly array: ArrayLike<number>; readonly version: number } };
type Tree = { readonly version: number; readonly count: number; readonly boxes: Float64Array; readonly items: Uint32Array };

const TREES = new WeakMap<object, Tree>();
const LEAF = 8;

function instanceBoxes(mesh: Instanced): Float64Array {
  const geometry = mesh.geometry;
  if (!geometry.boundingBox) geometry.computeBoundingBox();
  const { min, max } = geometry.boundingBox!;
  const low = [min.x, min.y, min.z];
  const high = [max.x, max.y, max.z];
  const matrices = mesh.instanceMatrix.array;
  const out = new Float64Array(mesh.count * 6);
  for (let at = 0; at < mesh.count; at += 1) {
    for (let row = 0; row < 3; row += 1) {
      let from = matrices[at * 16 + 12 + row]!;
      let to = from;
      for (let column = 0; column < 3; column += 1) {
        const a = matrices[at * 16 + column * 4 + row]! * low[column]!;
        const b = matrices[at * 16 + column * 4 + row]! * high[column]!;
        from += Math.min(a, b);
        to += Math.max(a, b);
      }
      out[at * 6 + row] = from;
      out[at * 6 + 3 + row] = to;
    }
  }
  return out;
}

/** 🌳️ A median-split hierarchy stored implicitly: a node is a range of `items`, its box at the range's split position. */
function instanceTree(mesh: Instanced): Tree {
  const known = TREES.get(mesh);
  if (known && known.version === mesh.instanceMatrix.version && known.count === mesh.count) return known;
  const leaves = instanceBoxes(mesh);
  const items = Uint32Array.from({ length: mesh.count }, (_unused, at) => at);
  const boxes = new Float64Array(Math.max(mesh.count, 1) * 6);
  const build = (start: number, end: number): void => {
    const node = (start + end) >> 1;
    const box = boxes.subarray(node * 6, node * 6 + 6);
    box.set([Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity]);
    for (let at = start; at < end; at += 1) for (let axis = 0; axis < 3; axis += 1) {
      box[axis] = Math.min(box[axis]!, leaves[items[at]! * 6 + axis]!);
      box[axis + 3] = Math.max(box[axis + 3]!, leaves[items[at]! * 6 + 3 + axis]!);
    }
    if (end - start <= LEAF) return;
    const axis = [0, 1, 2].reduce((best, next) => (box[next + 3]! - box[next]! > box[best + 3]! - box[best]! ? next : best), 0);
    const centre = (item: number) => leaves[item * 6 + axis]! + leaves[item * 6 + 3 + axis]!;
    items.subarray(start, end).sort((a, b) => centre(a) - centre(b));
    build(start, node);
    build(node, end);
  };
  if (mesh.count > 0) build(0, mesh.count);
  const tree = { version: mesh.instanceMatrix.version, count: mesh.count, boxes, items };
  TREES.set(mesh, tree);
  return tree;
}

/** 🎯️ The instances of one instanced draw a ray can reach, found without looking at the others. */
export function worldInstanceCandidates(mesh: Instanced, ray: Ray): number[] {
  const { boxes, items, count } = instanceTree(mesh);
  const local = ray.clone().applyMatrix4(new Matrix4().copy(mesh.matrixWorld).invert());
  const origin = [local.origin.x, local.origin.y, local.origin.z];
  const inverse = [1 / local.direction.x, 1 / local.direction.y, 1 / local.direction.z];
  const found: number[] = [];
  const visit = (start: number, end: number): void => {
    const node = (start + end) >> 1;
    let near = 0;
    let far = Infinity;
    for (let axis = 0; axis < 3; axis += 1) {
      const a = (boxes[node * 6 + axis]! - origin[axis]!) * inverse[axis]!;
      const b = (boxes[node * 6 + 3 + axis]! - origin[axis]!) * inverse[axis]!;
      near = Math.max(near, Math.min(a, b));
      far = Math.min(far, Math.max(a, b));
    }
    if (near > far) return;
    if (end - start <= LEAF) {
      for (let at = start; at < end; at += 1) found.push(items[at]!);
      return;
    }
    visit(start, node);
    visit(node, end);
  };
  if (count > 0) visit(0, count);
  return found;
}

/** 🧊️ `InstancedMesh.raycast` through the instance hierarchy and, per candidate, the surface raycast. */
export const worldInstancedRaycast: Raycast = function (this: InstanceType<typeof Mesh>, raycaster, intersects) {
  const mesh = this as Instanced;
  const probe = new Mesh(mesh.geometry, mesh.material);
  const hits: typeof intersects = [];
  for (const instanceId of worldInstanceCandidates(mesh, raycaster.ray)) {
    probe.matrixWorld.fromArray(mesh.instanceMatrix.array as number[], instanceId * 16).premultiply(mesh.matrixWorld);
    worldSurfaceRaycast.call(probe, raycaster, hits);
    for (const hit of hits) intersects.push({ ...hit, instanceId, object: mesh });
    hits.length = 0;
  }
};

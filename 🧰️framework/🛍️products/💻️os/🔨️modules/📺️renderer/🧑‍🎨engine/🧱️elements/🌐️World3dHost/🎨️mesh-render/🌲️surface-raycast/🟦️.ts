/** 🌲️ Ray picking of large surfaces: a bounding volume hierarchy built on the first ray that reaches a geometry, so a
 * hover over a million triangles costs microseconds instead of a full triangle walk. Small geometry keeps three.js's own
 * raycast; large skinned and morphed geometry is picked through {@link ./🧭️deformed/🟦️.ts | its posed copy}.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}.
 */
import { Matrix4, Mesh, MeshBVH, Vector3, type Ray } from "@semio-tech/ui-react";
import { raycastWorldDeformed } from "./🧭️deformed/🟦️.ts";
import { worldMaterialKeepsPoint } from "./✂️clipping.ts";
import { worldLocalRay, worldRaycastTopology } from "./📏️local-ray.ts";

export const WORLD_BVH_TRIANGLES = 100_000;

type Geometry = InstanceType<typeof Mesh>["geometry"];
type Raycast = InstanceType<typeof Mesh>["raycast"];

const HIERARCHIES = new WeakMap<Geometry, {
  readonly topology: string;
  readonly position: ReturnType<Geometry["getAttribute"]>;
  readonly positionCount: number;
  positionVersion: number;
  readonly index: Geometry["index"];
  readonly indexVersion: number | undefined;
  readonly hierarchy: MeshBVH;
}>();

export const worldSurfaceRaycast: Raycast = function (this: InstanceType<typeof Mesh>, raycaster, intersects) {
  const geometry = this.geometry;
  const position = geometry.getAttribute("position");
  const index = geometry.index;
  const triangles = (index?.count ?? position?.count ?? 0) / 3;
  if (triangles < WORLD_BVH_TRIANGLES) return Mesh.prototype.raycast.call(this, raycaster, intersects);
  if (geometry.morphAttributes.position || geometry.hasAttribute("skinIndex")) return raycastWorldDeformed(this, raycaster, intersects);
  const local = worldLocalRay(this, raycaster);
  if (!local) return;
  if (!position) return;
  const topology = worldRaycastTopology(geometry);
  const positionVersion = "data" in position ? position.data.version : position.version;
  const indexVersion = index?.version;
  let held = HIERARCHIES.get(geometry);
  if (!held || held.topology !== topology || held.position !== position || held.positionCount !== position.count || held.index !== index || held.indexVersion !== indexVersion) {
    held = { topology, position, positionCount: position.count, positionVersion, index, indexVersion, hierarchy: new MeshBVH(geometry, { indirect: true }) };
    HIERARCHIES.set(geometry, held);
  } else if (held.positionVersion !== positionVersion) {
    held.hierarchy.refit();
    held.positionVersion = positionVersion;
  }
  const materials = Array.isArray(this.material) ? this.material : [this.material];
  const clipped = materials.some(material => material.clippingPlanes?.length);
  let hit: ReturnType<typeof held.hierarchy.raycastFirst> = null;
  if (clipped) {
    const worldPoint = new Vector3();
    for (const candidate of held.hierarchy.raycast(local.ray, this.material, local.near, local.far)) {
      if (hit && candidate.distance >= hit.distance) continue;
      const material = Array.isArray(this.material) ? this.material[candidate.face?.materialIndex ?? 0] : this.material;
      if (material && worldMaterialKeepsPoint(material, worldPoint.copy(candidate.point).applyMatrix4(this.matrixWorld))) hit = candidate;
    }
  } else hit = held.hierarchy.raycastFirst(local.ray, this.material, local.near, local.far);
  if (!hit) return;
  const point = new Vector3().copy(hit.point).applyMatrix4(this.matrixWorld);
  const distance = raycaster.ray.origin.distanceTo(point);
  if (distance < raycaster.near || distance > raycaster.far) return;
  intersects.push({ ...hit, point, distance, object: this } as (typeof intersects)[number]);
};

type Instanced = InstanceType<typeof Mesh> & { readonly count: number; readonly instanceMatrix: { readonly array: ArrayLike<number>; readonly version: number } };
type Tree = { readonly first: number; readonly count: number; readonly boxes: Float64Array; readonly items: Uint32Array };
type ProgressiveIndex = { readonly version: number; readonly count: number; readonly covered: number; readonly trees: readonly Tree[] };

const TREES = new WeakMap<Instanced, { readonly version: number; readonly tree: Tree }>();
const PROGRESSIVE = new WeakMap<Instanced, ProgressiveIndex>();
const LEAF = 8;
const PICK_BLOCK = 128;

function instanceBoxes(mesh: Instanced, first: number, count: number): Float64Array {
  const geometry = mesh.geometry;
  if (!geometry.boundingBox) geometry.computeBoundingBox();
  const { min, max } = geometry.boundingBox!;
  const low = [min.x, min.y, min.z];
  const high = [max.x, max.y, max.z];
  const matrices = mesh.instanceMatrix.array;
  const out = new Float64Array(count * 6);
  for (let at = 0; at < count; at += 1) {
    const matrix = (first + at) * 16;
    for (let row = 0; row < 3; row += 1) {
      let from = matrices[matrix + 12 + row]!;
      let to = from;
      for (let column = 0; column < 3; column += 1) {
        const a = matrices[matrix + column * 4 + row]! * low[column]!;
        const b = matrices[matrix + column * 4 + row]! * high[column]!;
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
function buildInstanceTree(mesh: Instanced, first: number, count: number): Tree {
  const leaves = instanceBoxes(mesh, first, count);
  const items = Uint32Array.from({ length: count }, (_unused, at) => at);
  const boxes = new Float64Array(count * 6);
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
  if (count > 0) build(0, count);
  return { first, count, boxes, items };
}

function instanceTree(mesh: Instanced): Tree {
  const version = mesh.instanceMatrix.version;
  const known = TREES.get(mesh);
  if (known?.version === version && known.tree.count === mesh.count) return known.tree;
  const tree = buildInstanceTree(mesh, 0, mesh.count);
  TREES.set(mesh, { version, tree });
  return tree;
}

/** 🪵️ Builds fixed-size picking trees as the corresponding draw slots are filled. */
export class WorldInstancePickIndex {
  readonly #mesh: Instanced;
  #trees: Tree[] = [];
  #count = 0;
  #covered = 0;

  constructor(mesh: Instanced) {
    this.#mesh = mesh;
  }

  reset(): void {
    this.#trees = [];
    this.#count = 0;
    this.#covered = 0;
    PROGRESSIVE.delete(this.#mesh);
    TREES.delete(this.#mesh);
  }

  append(slot: number): void {
    if (slot !== this.#count) return;
    this.#count += 1;
    if (this.#count - this.#covered === PICK_BLOCK) this.#seal();
  }

  publish(complete: boolean): void {
    if (complete && this.#covered < this.#count) this.#seal();
    PROGRESSIVE.set(this.#mesh, { count: this.#count, covered: this.#covered, version: this.#mesh.instanceMatrix.version, trees: this.#trees });
  }

  #seal(): void {
    this.#trees.push(buildInstanceTree(this.#mesh, this.#covered, this.#count - this.#covered));
    this.#covered = this.#count;
  }
}

/** 🎯️ The instances of one instanced draw a ray can reach, found without looking at the others. */
export function worldInstanceCandidates(mesh: Instanced, ray: Ray): number[] {
  if (mesh.count === 0) return [];
  const indexed = PROGRESSIVE.get(mesh);
  const current = indexed?.count === mesh.count && indexed.version === mesh.instanceMatrix.version ? indexed : null;
  const trees = current?.trees ?? [instanceTree(mesh)];
  const local = ray.clone().applyMatrix4(new Matrix4().copy(mesh.matrixWorld).invert());
  const origin = [local.origin.x, local.origin.y, local.origin.z];
  const inverse = [1 / local.direction.x, 1 / local.direction.y, 1 / local.direction.z];
  const found: number[] = [];
  const visit = (tree: Tree, start: number, end: number): void => {
    const { first, boxes, items } = tree;
    const node = (start + end) >> 1;
    let near = 0;
    let far = Infinity;
    for (let axis = 0; axis < 3; axis += 1) {
      const from = boxes[node * 6 + axis]! - origin[axis]!;
      const to = boxes[node * 6 + 3 + axis]! - origin[axis]!;
      const stride = inverse[axis]!;
      if (!Number.isFinite(stride)) {
        if (from > 0 || to < 0) return;
        continue;
      }
      const a = from * stride;
      const b = to * stride;
      near = Math.max(near, Math.min(a, b));
      far = Math.min(far, Math.max(a, b));
    }
    if (near > far) return;
    if (end - start <= LEAF) {
      for (let at = start; at < end; at += 1) found.push(first + items[at]!);
      return;
    }
    visit(tree, start, node);
    visit(tree, node, end);
  };
  for (const tree of trees) visit(tree, 0, tree.count);
  if (current) for (let at = current.covered; at < mesh.count; at += 1) found.push(at);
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

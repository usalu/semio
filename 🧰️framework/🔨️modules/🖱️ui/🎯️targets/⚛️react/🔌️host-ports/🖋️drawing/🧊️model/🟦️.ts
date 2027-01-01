/** 🧊️ The view-independent part of a drawing: world triangles, adjacency per body, authored lines and surface contacts. */
import * as THREE from "three";
import { isIconInstancedMesh, isIconLine, isIconMesh } from "../../🧊️scene-objects/🟦️.ts";
import { MeshTopologyBuilder, type MeshTopology } from "../../🕸️mesh-topology/🟦️.ts";
import { Floats, Ints } from "../../🧺️flat-lists/🟦️.ts";
import { authoredLineSegments, readAuthoredLineSegment } from "../../📏️authored-lines/🟦️.ts";
import { Intersections, type IntersectionSegment, type Point } from "../../✂️surface-intersections/🟦️.ts";
import { ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../🗂️layers/🟦️.ts";
import type { ModelSection } from "../✂️section/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";

const TOPOLOGY_BUDGET = 1024;
/** 🧩️ One visible primitive of the scene, in the order every collection repeats. */
export interface Primitive {
  readonly object: THREE.Mesh | THREE.Line;
  readonly instance: number;
  readonly layer: string;
}

/** 🫀️ One node instance: its welded adjacency and the model triangle behind each topology face. */
export interface Body {
  readonly topology: MeshTopology;
  readonly faces: Int32Array;
}

/** 🗿️ Baked geometry; triangles are counterclockwise seen from their front, also under reflections. */
export interface DrawingModel {
  readonly count: number;
  readonly corners: Float64Array;
  readonly normals: Float64Array;
  readonly slots: Int32Array;
  readonly materials: Int32Array;
  readonly textureBasis?: { readonly indices: Int32Array; readonly corners: Float64Array; readonly sources?: Int32Array };
  readonly textureMaskApproximation?: true;
  readonly faceOpacities?: readonly number[];
  /** 🌈️ The mean vertex colour of each triangle that has one. */
  readonly tints: (readonly [number, number, number] | undefined)[];
  readonly bodies: Body[];
  readonly lines: { readonly points: readonly [Point, Point]; readonly slot: number }[];
  /** 🔪️ Present on a model a plane has cut. */
  readonly section?: ModelSection;
  contacts?: IntersectionSegment[];
}

/** 🧺️ The visible meshes and authored lines of a scene. */
export function collectPrimitives(scene: THREE.Scene, camera: THREE.Camera): Primitive[] {
  const primitives: Primitive[] = [];
  scene.updateMatrixWorld(true);
  scene.traverseVisible((object) => {
    if (!camera.layers.test(object.layers) || !(isIconMesh(object) || isIconLine(object))) return;
    const layer = typeof object.userData[ICON_SOURCE_LAYER] === "string" ? (object.userData[ICON_SOURCE_LAYER] as string) : "";
    const count = isIconInstancedMesh(object) ? object.count : 1;
    for (let instance = 0; instance < count; instance++) primitives.push({ object, instance, layer });
  });
  return primitives;
}

export function meshPrimitiveWorldMatrix({ object, instance }: Primitive, matrix: THREE.Matrix4): THREE.Matrix4 {
  if (!(isIconInstancedMesh(object))) return matrix.copy(object.matrixWorld);
  const local = new THREE.Matrix4();
  object.getMatrixAt(instance, local);
  return matrix.multiplyMatrices(object.matrixWorld, local);
}

export function posedMeshPrimitive(primitive: Primitive): THREE.Mesh {
  const object = primitive.object as THREE.Mesh;
  if (!(isIconInstancedMesh(object)) || !object.morphTexture) return object;
  const mesh = new THREE.Mesh(object.geometry, object.material);
  object.getMorphAt(primitive.instance, mesh);
  return mesh;
}

export function bodyIdentity(object: THREE.Object3D, instance: number): string {
  const node = object.userData[ICON_SOURCE_NODE];
  if (node === undefined) return `${object.uuid}:${instance}`;
  for (let ancestor: THREE.Object3D | null = object; ancestor; ancestor = ancestor.parent) {
    if (ancestor.userData[ICON_SOURCE_ROOT] === true) return `${ancestor.uuid}:${node}:${instance}`;
  }
  return `${node}:${instance}`;
}

/** 🏗️ Bakes deformed and instanced meshes to world space and welds each body across its primitives. */
export async function bakeModel(primitives: readonly Primitive[], slices: Slices): Promise<DrawingModel> {
  let expected = 0;
  for (const { object } of primitives) {
    if (slices.due()) await slices.pause();
    if (!isIconMesh(object)) continue;
    const geometry = object.geometry, total = geometry.getIndex()?.count ?? geometry.getAttribute("position")?.count ?? 0;
    const start = geometry.drawRange.start, end = Math.min(total, start + geometry.drawRange.count);
    const ranges = Array.isArray(object.material) ? geometry.groups : [{ start: 0, count: total, materialIndex: 0 }];
    for (const range of ranges) {
      if (slices.due()) await slices.pause();
      const material = Array.isArray(object.material) ? object.material[range.materialIndex ?? 0] : object.material;
      if (material?.visible) expected += Math.max(0, Math.floor((Math.min(end, range.start + range.count) - Math.max(start, range.start)) / 3));
    }
  }
  const corners = new Floats(9 * expected), normals = new Floats(3 * expected), slots = new Ints(expected), materials = new Ints(expected);
  const indices = new Ints(3 * expected);
  const tints: DrawingModel["tints"] = [];
  const lines: DrawingModel["lines"] = [];
  const builders = new Map<string, { builder: MeshTopologyBuilder; faces: Ints }>();
  const matrix = new THREE.Matrix4();
  const vertex = new THREE.Vector3(), lineEnd = new THREE.Vector3();
  for (const [slot, primitive] of primitives.entries()) {
    const { object } = primitive;
    meshPrimitiveWorldMatrix(primitive, matrix);
    const geometry = object.geometry;
    const position = geometry.getAttribute("position");
    if (!position) continue;
    if (isIconLine(object)) {
      for (const pair of authoredLineSegments(object)) {
        if (slices.due()) await slices.pause();
        if (readAuthoredLineSegment(position, pair, matrix, vertex, lineEnd)) lines.push({ points: [vertex.toArray(), lineEnd.toArray()], slot });
      }
      continue;
    }
    const mesh = posedMeshPrimitive(primitive);
    const flipped = matrix.determinant() < 0;
    const index = geometry.getIndex();
    const color = geometry.getAttribute("color");
    const total = index?.count ?? position.count;
    const ranges = Array.isArray(mesh.material) ? geometry.groups : [{ start: 0, count: total, materialIndex: 0 }];
    const start = geometry.drawRange.start;
    const end = Math.min(total, start + geometry.drawRange.count);
    let submitted = 0;
    for (const range of ranges) {
      if (slices.due()) await slices.pause();
      const material = Array.isArray(mesh.material) ? mesh.material[range.materialIndex ?? 0] : mesh.material;
      if (material?.visible) submitted += Math.max(0, Math.floor((Math.min(end, range.start + range.count) - Math.max(start, range.start)) / 3)) * 3;
    }
    const direct = !index && !Array.isArray(mesh.material) && mesh.material.visible && start === 0 && end === position.count && position.count % 3 === 0;
    const dense = direct || submitted * 4 >= position.count;
    const sparse = dense ? undefined : new Map<number, number>();
    const world = new Floats(dense ? position.count * 3 : 0), welded = new Ints(dense ? position.count : 0);
    const unplaced = -2;
    if (dense) {
      welded.data.fill(direct ? -1 : unplaced);
      welded.length = position.count;
      world.length = position.count * 3;
    }
    if (direct) for (let vertexIndex = 0; vertexIndex < position.count; vertexIndex++) {
      if (slices.due()) await slices.pause();
      mesh.getVertexPosition(vertexIndex, vertex).applyMatrix4(matrix).toArray(world.data, vertexIndex * 3);
    }
    const vertexId = sparse ? (index: number): number => {
      const cached = sparse.get(index);
      if (cached !== undefined) return cached;
      const id = welded.push(-1);
      sparse.set(index, id);
      const offset = world.extend(3);
      mesh.getVertexPosition(index, vertex).applyMatrix4(matrix).toArray(world.data, offset);
      return id;
    } : (index: number): number => {
      if (welded.data[index] === unplaced) {
        mesh.getVertexPosition(index, vertex).applyMatrix4(matrix).toArray(world.data, index * 3);
        welded.data[index] = -1;
      }
      return index;
    };
    const node = bodyIdentity(object, primitive.instance);
    let body = builders.get(node);
    if (!body) builders.set(node, (body = { builder: new MeshTopologyBuilder(), faces: new Ints() }));
    const { builder, faces } = body;
    for (const range of ranges) {
      const material = Array.isArray(mesh.material) ? mesh.material[range.materialIndex ?? 0] : mesh.material;
      if (!material?.visible) continue;
      const stop = Math.min(end, range.start + range.count);
      for (let i = Math.max(start, range.start); i + 2 < stop; i += 3) {
        if (slices.due()) await slices.pause();
        const a = index?.getX(i) ?? i, b = index?.getX(i + (flipped ? 2 : 1)) ?? i + (flipped ? 2 : 1), c = index?.getX(i + (flipped ? 1 : 2)) ?? i + (flipped ? 1 : 2);
        if (index && (!Number.isInteger(a) || a < 0 || a >= position.count || !Number.isInteger(b) || b < 0 || b >= position.count || !Number.isInteger(c) || c < 0 || c >= position.count)) continue;
        const ai = direct ? a : vertexId(a), bi = direct ? b : vertexId(b), ci = direct ? c : vertexId(c), points = world.data;
        const ax = points[ai * 3]!, ay = points[ai * 3 + 1]!, az = points[ai * 3 + 2]!, bx = points[bi * 3]!, by = points[bi * 3 + 1]!, bz = points[bi * 3 + 2]!, cx = points[ci * 3]!, cy = points[ci * 3 + 1]!, cz = points[ci * 3 + 2]!;
        const ux = bx - ax, uy = by - ay, uz = bz - az, vx = cx - ax, vy = cy - ay, vz = cz - az;
        const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
        const length = Math.sqrt(nx * nx + ny * ny + nz * nz);
        if (!(length > 0 && Number.isFinite(length))) continue;
        if (welded.data[ai]! < 0) welded.data[ai] = builder.vertex(ax, ay, az);
        if (welded.data[bi]! < 0) welded.data[bi] = builder.vertex(bx, by, bz);
        if (welded.data[ci]! < 0) welded.data[ci] = builder.vertex(cx, cy, cz);
        builder.face(welded.data[ai]!, welded.data[bi]!, welded.data[ci]!);
        const face = slots.push(slot), corner = corners.extend(9), normal = normals.extend(3);
        faces.push(face);
        indices.push(a); indices.push(b); indices.push(c);
        materials.push(range.materialIndex ?? 0);
        corners.data[corner] = ax; corners.data[corner + 1] = ay; corners.data[corner + 2] = az;
        corners.data[corner + 3] = bx; corners.data[corner + 4] = by; corners.data[corner + 5] = bz;
        corners.data[corner + 6] = cx; corners.data[corner + 7] = cy; corners.data[corner + 8] = cz;
        normals.data[normal] = nx / length;
        normals.data[normal + 1] = ny / length;
        normals.data[normal + 2] = nz / length;
        if (color) tints[face] = [0, 1, 2].map((channel) => (color.getComponent(a, channel) + color.getComponent(b, channel) + color.getComponent(c, channel)) / 3) as [number, number, number];
      }
    }
  }
  const bodies: Body[] = [];
  for (const { builder, faces } of builders.values()) {
    await slices.tick();
    let topology = builder.step(TOPOLOGY_BUDGET);
    while (!topology) {
      await slices.tick();
      topology = builder.step(TOPOLOGY_BUDGET);
    }
    bodies.push({ topology, faces: faces.data.slice(0, faces.length) });
  }
  const bakedCorners = corners.data.subarray(0, corners.length);
  return {
    count: slots.length,
    corners: bakedCorners,
    textureBasis: { indices: indices.data.subarray(0, indices.length), corners: bakedCorners },
    normals: normals.data.subarray(0, normals.length),
    slots: slots.data.subarray(0, slots.length),
    materials: materials.data.subarray(0, materials.length),
    tints,
    bodies,
    lines,
  };
}

/** ✂️ The segments where surfaces cross or stand on each other, found once per model. */
export async function surfaceContacts(model: DrawingModel, slices: Slices): Promise<IntersectionSegment[]> {
  if (model.contacts) return model.contacts;
  const owner = new Int32Array(model.count);
  for (const [body, { faces }] of model.bodies.entries()) for (const face of faces) owner[face] = body;
  const finder = new Intersections({}, model.count);
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    finder.insertCorners(model.corners, face * 9, owner[face]!);
  }
  const contacts: IntersectionSegment[] = [];
  for (;;) {
    const step = finder.step();
    if (step.kind === "finished") break;
    if (step.kind === "segments") for (const segment of step.segments) contacts.push(segment);
    if (slices.spent()) await slices.pause();
  }
  return (model.contacts = contacts);
}

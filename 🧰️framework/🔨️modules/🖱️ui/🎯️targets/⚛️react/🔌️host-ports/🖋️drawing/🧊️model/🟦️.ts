/** 🧊️ The view-independent part of a drawing: world triangles, adjacency per body, authored lines and surface contacts. */
import * as THREE from "three";
import { isIconInstancedMesh, isIconLine, isIconMesh } from "../../🧊️scene-objects/🟦️.ts";
import { MeshTopologyBuilder, type MeshTopology } from "../../🕸️mesh-topology/🟦️.ts";
import { Floats, Ints } from "../../🧺️flat-lists/🟦️.ts";
import { authoredLineSegments } from "../../📏️authored-lines/🟦️.ts";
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

function bodyIdentity(object: THREE.Object3D, instance: number): string {
  const node = object.userData[ICON_SOURCE_NODE];
  if (node === undefined) return `${object.uuid}:${instance}`;
  for (let ancestor: THREE.Object3D | null = object; ancestor; ancestor = ancestor.parent) {
    if (ancestor.userData[ICON_SOURCE_ROOT] === true) return `${ancestor.uuid}:${node}:${instance}`;
  }
  return `${node}:${instance}`;
}

/** 🏗️ Bakes deformed and instanced meshes to world space and welds each body across its primitives. */
export async function bakeModel(primitives: readonly Primitive[], slices: Slices): Promise<DrawingModel> {
  const expected = primitives.reduce((sum, { object }) => sum + (isIconMesh(object) ? Math.ceil((object.geometry.getIndex()?.count ?? object.geometry.getAttribute("position")?.count ?? 0) / 3) : 0), 0);
  const corners = new Floats(9 * expected), normals = new Floats(3 * expected), slots = new Ints(expected), materials = new Ints(expected);
  const tints: DrawingModel["tints"] = [];
  const lines: DrawingModel["lines"] = [];
  const builders = new Map<string, { builder: MeshTopologyBuilder; faces: Ints }>();
  const matrix = new THREE.Matrix4();
  const vertex = new THREE.Vector3();
  for (const [slot, primitive] of primitives.entries()) {
    const { object } = primitive;
    meshPrimitiveWorldMatrix(primitive, matrix);
    const geometry = object.geometry;
    const position = geometry.getAttribute("position");
    if (!position) continue;
    if (isIconLine(object)) {
      for (const pair of authoredLineSegments(object)) {
        if (slices.due()) await slices.pause();
        const points = pair.map((index) => vertex.fromBufferAttribute(position, index).applyMatrix4(matrix).toArray()) as unknown as [Point, Point];
        lines.push({ points, slot });
      }
      continue;
    }
    const mesh = posedMeshPrimitive(primitive);
    const world = new Float64Array(position.count * 3), welded = new Int32Array(position.count).fill(-1);
    for (let index = 0; index < position.count; index++) {
      if (slices.due()) await slices.pause();
      mesh.getVertexPosition(index, vertex).applyMatrix4(matrix).toArray(world, index * 3);
    }
    const flipped = matrix.determinant() < 0;
    const index = geometry.getIndex();
    const color = geometry.getAttribute("color");
    const total = index?.count ?? position.count;
    const ranges = Array.isArray(mesh.material) ? geometry.groups : [{ start: 0, count: total, materialIndex: 0 }];
    const start = geometry.drawRange.start;
    const end = Math.min(total, start + geometry.drawRange.count);
    const node = bodyIdentity(object, primitive.instance);
    let body = builders.get(node);
    if (!body) builders.set(node, (body = { builder: new MeshTopologyBuilder(), faces: new Ints() }));
    const { builder, faces } = body;
    for (const range of ranges) {
      const stop = Math.min(end, range.start + range.count);
      for (let i = Math.max(start, range.start); i + 2 < stop; i += 3) {
        if (slices.due()) await slices.pause();
        const a = index?.getX(i) ?? i, b = index?.getX(i + (flipped ? 2 : 1)) ?? i + (flipped ? 2 : 1), c = index?.getX(i + (flipped ? 1 : 2)) ?? i + (flipped ? 1 : 2);
        const ax = world[a * 3]!, ay = world[a * 3 + 1]!, az = world[a * 3 + 2]!, bx = world[b * 3]!, by = world[b * 3 + 1]!, bz = world[b * 3 + 2]!, cx = world[c * 3]!, cy = world[c * 3 + 1]!, cz = world[c * 3 + 2]!;
        const ux = bx - ax, uy = by - ay, uz = bz - az, vx = cx - ax, vy = cy - ay, vz = cz - az;
        const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
        const length = Math.sqrt(nx * nx + ny * ny + nz * nz);
        if (!(length > 0 && Number.isFinite(length))) continue;
        if (welded[a]! < 0) welded[a] = builder.vertex(world[a * 3]!, world[a * 3 + 1]!, world[a * 3 + 2]!);
        if (welded[b]! < 0) welded[b] = builder.vertex(world[b * 3]!, world[b * 3 + 1]!, world[b * 3 + 2]!);
        if (welded[c]! < 0) welded[c] = builder.vertex(world[c * 3]!, world[c * 3 + 1]!, world[c * 3 + 2]!);
        builder.face(welded[a]!, welded[b]!, welded[c]!);
        const face = slots.push(slot), corner = corners.extend(9), normal = normals.extend(3);
        faces.push(face);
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
  return {
    count: slots.length,
    corners: corners.data.subarray(0, corners.length),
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

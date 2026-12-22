/** 🧊️ The view-independent part of a drawing: world triangles, adjacency per body, authored lines and surface contacts. */
import * as THREE from "three";
import { MeshTopologyBuilder, type MeshTopology, type MeshTriangle } from "../../🕸️mesh-topology/🟦️.ts";
import { authoredLineSegments } from "../../📏️authored-lines/🟦️.ts";
import { Intersections, type IntersectionSegment, type Point } from "../../✂️surface-intersections/🟦️.ts";
import { ICON_SOURCE_LAYER, ICON_SOURCE_NODE } from "../🗂️layers/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";

const TOPOLOGY_BUDGET = 4096;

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
  readonly tints: (readonly [number, number, number] | undefined)[];
  readonly bodies: Body[];
  readonly lines: { readonly points: readonly [Point, Point]; readonly slot: number }[];
  contacts?: IntersectionSegment[];
}

/** 🧺️ The visible meshes and authored lines of a scene. */
export function collectPrimitives(scene: THREE.Scene, camera: THREE.Camera): Primitive[] {
  const primitives: Primitive[] = [];
  scene.updateMatrixWorld(true);
  scene.traverseVisible((object) => {
    if (!camera.layers.test(object.layers) || !(object instanceof THREE.Mesh || object instanceof THREE.Line)) return;
    const layer = typeof object.userData[ICON_SOURCE_LAYER] === "string" ? (object.userData[ICON_SOURCE_LAYER] as string) : "";
    const count = object instanceof THREE.InstancedMesh ? object.count : 1;
    for (let instance = 0; instance < count; instance++) primitives.push({ object, instance, layer });
  });
  return primitives;
}

function worldMatrix({ object, instance }: Primitive, matrix: THREE.Matrix4): THREE.Matrix4 {
  if (!(object instanceof THREE.InstancedMesh)) return matrix.copy(object.matrixWorld);
  const local = new THREE.Matrix4();
  object.getMatrixAt(instance, local);
  return matrix.multiplyMatrices(object.matrixWorld, local);
}

function posed(primitive: Primitive): THREE.Mesh {
  const object = primitive.object as THREE.Mesh;
  if (!(object instanceof THREE.InstancedMesh) || !object.morphTexture) return object;
  const mesh = new THREE.Mesh(object.geometry, object.material);
  object.getMorphAt(primitive.instance, mesh);
  return mesh;
}

/** 🏗️ Bakes deformed and instanced meshes to world space and welds each body across its primitives. */
export async function bakeModel(primitives: readonly Primitive[], slices: Slices): Promise<DrawingModel> {
  const corners: number[] = [], normals: number[] = [], slots: number[] = [], materials: number[] = [];
  const tints: DrawingModel["tints"] = [];
  const lines: DrawingModel["lines"] = [];
  const builders = new Map<string, { builder: MeshTopologyBuilder; faces: number[] }>();
  const matrix = new THREE.Matrix4();
  const vertex = new THREE.Vector3();
  for (const [slot, primitive] of primitives.entries()) {
    const { object } = primitive;
    worldMatrix(primitive, matrix);
    const geometry = object.geometry;
    const position = geometry.getAttribute("position");
    if (!position) continue;
    if (object instanceof THREE.Line) {
      for (const pair of authoredLineSegments(object)) {
        if (slices.due()) await slices.pause();
        const points = pair.map((index) => vertex.fromBufferAttribute(position, index).applyMatrix4(matrix).toArray()) as unknown as [Point, Point];
        lines.push({ points, slot });
      }
      continue;
    }
    const mesh = posed(primitive);
    const world: Point[] = new Array(position.count);
    for (let index = 0; index < position.count; index++) {
      if (slices.due()) await slices.pause();
      world[index] = mesh.getVertexPosition(index, vertex).applyMatrix4(matrix).toArray();
    }
    const flipped = matrix.determinant() < 0;
    const index = geometry.getIndex();
    const color = geometry.getAttribute("color");
    const total = index?.count ?? position.count;
    const ranges = Array.isArray(mesh.material) ? geometry.groups : [{ start: 0, count: total, materialIndex: 0 }];
    const start = geometry.drawRange.start;
    const end = Math.min(total, start + geometry.drawRange.count);
    const node = `${object.userData[ICON_SOURCE_NODE] ?? object.uuid}:${primitive.instance}`;
    let body = builders.get(node);
    if (!body) builders.set(node, (body = { builder: new MeshTopologyBuilder(), faces: [] }));
    const smooth = geometry.getAttribute("normal");
    const normalMatrix = new THREE.Matrix3().getNormalMatrix(matrix);
    for (const range of ranges) {
      const stop = Math.min(end, range.start + range.count);
      for (let i = Math.max(start, range.start); i + 2 < stop; i += 3) {
        if (slices.due()) await slices.pause();
        const at = (corner: number) => index?.getX(i + corner) ?? i + corner;
        const ids = [at(0), at(flipped ? 2 : 1), at(flipped ? 1 : 2)] as const;
        const [a, b, c] = [world[ids[0]]!, world[ids[1]]!, world[ids[2]]!];
        const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2], vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2];
        const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
        const length = Math.hypot(nx, ny, nz);
        if (!(length > 0 && Number.isFinite(length))) continue;
        body.faces.push(slots.length);
        const vertexNormals = smooth && (ids.map((id) => vertex.fromBufferAttribute(smooth, id).applyMatrix3(normalMatrix).normalize().toArray()) as unknown as MeshTriangle);
        body.builder.add([a, b, c], vertexNormals);
        corners.push(a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]);
        normals.push(nx / length, ny / length, nz / length);
        slots.push(slot);
        materials.push(range.materialIndex ?? 0);
        tints.push(color ? ([0, 1, 2].map((channel) => ids.reduce((sum, id) => sum + color.getComponent(id, channel), 0) / 3) as [number, number, number]) : undefined);
      }
    }
  }
  const bodies: Body[] = [];
  for (const { builder, faces } of builders.values()) {
    let topology = builder.step(TOPOLOGY_BUDGET);
    while (!topology) {
      await slices.tick();
      topology = builder.step(TOPOLOGY_BUDGET);
    }
    bodies.push({ topology, faces: Int32Array.from(faces) });
  }
  return { count: slots.length, corners: Float64Array.from(corners), normals: Float64Array.from(normals), slots: Int32Array.from(slots), materials: Int32Array.from(materials), tints, bodies, lines };
}

/** ✂️ The segments where surfaces cross or stand on each other, found once per model. */
export async function surfaceContacts(model: DrawingModel, slices: Slices): Promise<IntersectionSegment[]> {
  if (model.contacts) return model.contacts;
  const owner = new Int32Array(model.count);
  for (const [body, { faces }] of model.bodies.entries()) for (const face of faces) owner[face] = body;
  const finder = new Intersections();
  const { corners } = model;
  const point = (offset: number): Point => [corners[offset]!, corners[offset + 1]!, corners[offset + 2]!];
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    finder.insert([point(face * 9), point(face * 9 + 3), point(face * 9 + 6)], owner[face]!);
  }
  const contacts: IntersectionSegment[] = [];
  for (;;) {
    const step = finder.step();
    if (step.kind === "finished") break;
    if (step.kind === "segments") contacts.push(...step.segments);
    await slices.tick();
  }
  return (model.contacts = contacts);
}

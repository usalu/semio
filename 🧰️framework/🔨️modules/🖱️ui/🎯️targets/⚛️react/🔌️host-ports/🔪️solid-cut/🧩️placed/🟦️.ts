/** 🧩️ Places and reconstructs the closed mesh inputs of a shot's cutter operation. */
import * as THREE from "three";
import { isIconInstancedMesh, isIconLine, isIconMesh, isIconSkinnedMesh } from "../../🧊️scene-objects/🟦️.ts";
import type { Payload, SphereBand } from "../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import type { TorusBand } from "../../../../../🎬️scene/📐️math/🧊️brep/🍩️torus/🟦️.ts";
import type { ConeBand } from "../../../../../🎬️scene/📐️math/🧊️brep/🔺️cone/🟦️.ts";
import type { CylinderBand } from "../../../../../🎬️scene/📐️math/🧊️brep/🪈️cylinder/🟦️.ts";
import { projectPolyhedronMesh, type ConvexBoundary } from "../🔷️planar-mesh/🟦️.ts";
import { coversBox } from "../📦️box-mesh/🟦️.ts";
import { verifySphereSource, type VerifiedSphereSource } from "../🌐️sphere-source/🟦️.ts";
import { exactSphereContact } from "../🌐️sphere-source/contact.ts";
import { generateSphereCavities, generateSphereCut, generateSphereCutWithCavities, type SphereCutOptions, type SphereCutResult, type SphereCutSphere } from "../🌐️sphere-cut/🟦️.ts";
import { generateMultiAxisSphereCuts, MULTI_AXIS_MAX_CUTTERS } from "../🌐️sphere-cut/multi-axis-cut.ts";
import { generateEnclosedSphereUnion } from "../🌐️sphere-cut/enclosed-union.ts";
import { generateOverlappingCavities } from "../🌐️sphere-cut/overlap-cavities.ts";
import { generateInteractingSphereCut } from "../🌐️sphere-cut/interacting-cut.ts";
import { generateOpposedSphereCuts } from "../🌐️sphere-cut/opposed-cut.ts";
import { generateOverlappingTransverseCut } from "../🌐️sphere-cut/transverse-overlap.ts";
import { appendCutCavities } from "../🌐️sphere-cut/multi-cut-cavities.ts";
import { generateTripleSphereCut, isTripleSphereCutApplicable } from "../🌐️sphere-cut/triple-cut.ts";
import type { BoxBore } from "../../🖋️drawing/✂️section/🪈️cylinder/bore-section.ts";
import { boxBoreDifference } from "./box-bore.ts";
import { multiBoreDifference } from "./multi-bore.ts";
import { boxDifference, hasExactBoxInputs } from "./box-difference.ts";
import type { AssemblyPart } from "../../assembly-corroboration/🟦️.ts";
import { proveWholeAssemblyParts, proveSeparatedAssemblyParts, proveStandaloneSeparation, type SeparatedAssemblyPart } from "./separation.ts";
import { nativeSphereDifference } from "./sphere-difference.ts";
import { registerGeneratedSphereSection, type SphereCavitySection } from "../../🖋️drawing/✂️section/🌐️sphere/cavities.ts";
import { solidFaces, SolidSubtraction, type CutFace, type CutPoint, type CutTriangle, type CutVertex } from "../🟦️.ts";
import { meshPrimitiveWorldMatrix, posedMeshPrimitive, type Primitive } from "../../🖋️drawing/🧊️model/🟦️.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../../🖋️drawing/🗂️layers/🟦️.ts";

const ATTRIBUTES = ["uv", "uv1", "uv2", "uv3", "color"] as const;
const MAX_INPUT_FACES = 100_000;
const MAX_POSED_BOUND_VERTICES = 300_000;

export type ProveExactSeparation = ReturnType<typeof import("../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts").createExactSolidWorkerPort>["proveSeparation"];

export type RenderExactCut = ReturnType<typeof import("../../../../../🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️.ts").createExactSolidWorkerPort>["render"];

export interface PlacedCutModel {
  readonly model: THREE.Group;
  readonly role?: "subject" | "cutter";
  readonly hasBrep?: boolean;
  readonly cutAccuracy?: "mesh";
  readonly nativeBoreFallback?: true;
  readonly exactGlb?: Uint8Array;
  readonly exactAssembly?: readonly AssemblyPart[];
  readonly pairedSourceVerified?: true;
  readonly retainedAssemblyAnchors?: readonly { readonly node: number; readonly path: readonly number[]; readonly topology: Uint8Array }[];
  readonly exactBox?: { readonly size: CutPoint; readonly frame: THREE.Object3D };
  readonly polyhedron?: { readonly band: ConvexBoundary; readonly frame: THREE.Object3D };
  readonly cylinder?: { readonly band: CylinderBand; readonly frame: THREE.Object3D };
  readonly cone?: { readonly band: ConeBand; readonly frame: THREE.Object3D };
  readonly torus?: { readonly band: TorusBand; readonly frame: THREE.Object3D };
  readonly sphere?: { readonly band: SphereBand; readonly frame: THREE.Object3D };
  readonly cutLinework?: Payload;
  readonly sphereCavities?: SphereCavitySection;
  readonly boxBore?: BoxBore;
  readonly dispose?: () => void;
}

interface OperandInstance {
  readonly object: THREE.Mesh;
  readonly cutterSource?: number;
}

interface FaceOwner {
  readonly instance: OperandInstance;
  readonly material: THREE.Material;
  readonly indices: readonly [number, number, number];
  readonly normal?: { readonly attribute: THREE.BufferAttribute | THREE.InterleavedBufferAttribute; readonly matrix: THREE.Matrix3 };
}

interface Part {
  readonly material: THREE.Material;
  readonly bounds: THREE.Box3;
  readonly positions: number[];
  readonly normals: number[];
  readonly attributes: ReadonlyMap<string, { readonly source: THREE.BufferAttribute | THREE.InterleavedBufferAttribute; readonly data: number[] }>;
}

function overlaps(a: THREE.Box3 | undefined, b: THREE.Box3 | undefined): boolean {
  if (a?.isEmpty() || b?.isEmpty()) return false;
  if (!a || !b) return true;
  return a.min.x < b.max.x && a.max.x > b.min.x && a.min.y < b.max.y && a.max.y > b.min.y && a.min.z < b.max.z && a.max.z > b.min.z;
}

function finiteBounds(bounds: THREE.Box3): boolean {
  return [...bounds.min.toArray(), ...bounds.max.toArray()].every(Number.isFinite);
}

function localRadialBounds({ frame, radius }: Pick<CylinderBand, "frame" | "radius">, lower: number, upper: number, nearRadius: number): THREE.Box3 {
  const { origin, x, y, z } = frame;
  const envelope = (axis: number, sign: -1 | 1) => {
    const near = lower * z[axis]!, far = upper * z[axis]!;
    const reach = Math.abs(x[axis]!) + Math.abs(y[axis]!);
    const padding = radius * 4e-9 + 128 * Number.EPSILON * (Math.abs(origin[axis]!) + Math.abs(near) + Math.abs(far) + radius * reach);
    const bound = Math.max(sign * near + nearRadius * reach, sign * far + radius * reach);
    return origin[axis]! + sign * (bound + padding);
  };
  return new THREE.Box3(new THREE.Vector3(envelope(0, -1), envelope(1, -1), envelope(2, -1)), new THREE.Vector3(envelope(0, 1), envelope(1, 1), envelope(2, 1)));
}

async function geometryBounds(geometry: THREE.BufferGeometry, slices: Slices, advance: () => void): Promise<THREE.Box3> {
  if (geometry.boundingBox) return geometry.boundingBox;
  const position = geometry.getAttribute("position");
  if (position && (position as THREE.BufferAttribute & { isGLBufferAttribute?: boolean }).isGLBufferAttribute) {
    geometry.computeBoundingBox();
    return geometry.boundingBox!;
  }
  const bounds = new THREE.Box3(), morphBounds = new THREE.Box3(), vertex = new THREE.Vector3();
  const scan = async (attribute: THREE.BufferAttribute | THREE.InterleavedBufferAttribute, target: THREE.Box3) => {
    target.makeEmpty();
    for (let i = 0; i < attribute.count; i++) {
      if (slices.due()) { advance(); await slices.pause(); }
      target.expandByPoint(vertex.fromBufferAttribute(attribute, i));
    }
  };
  if (position) {
    await scan(position, bounds);
    for (const morph of geometry.morphAttributes.position ?? []) {
      await scan(morph, morphBounds);
      if (geometry.morphTargetsRelative) {
        bounds.expandByPoint(vertex.addVectors(bounds.min, morphBounds.min));
        bounds.expandByPoint(vertex.addVectors(bounds.max, morphBounds.max));
      } else {
        bounds.expandByPoint(morphBounds.min);
        bounds.expandByPoint(morphBounds.max);
      }
    }
  }
  slices.signal?.throwIfAborted();
  geometry.boundingBox = bounds;
  return bounds;
}

async function operandBounds({ model, exactBox, polyhedron, cylinder, cone, torus, sphere }: PlacedCutModel, slices: Slices, progress?: (completed: number) => void): Promise<THREE.Box3 | undefined> {
  let steps = 0;
  const advance = () => { progress?.(++steps / (steps + 16)); slices.signal?.throwIfAborted(); };
  const solid = exactBox ?? polyhedron ?? cylinder ?? cone ?? torus ?? sphere;
  model.updateWorldMatrix(true, false);
  const mesh = new THREE.Box3(), box = new THREE.Box3(), instance = new THREE.Matrix4(), matrix = new THREE.Matrix4();
  const pending: THREE.Object3D[] = [model], deformed: THREE.Mesh[] = [];
  while (pending.length) {
    if (slices.due()) { advance(); await slices.pause(); }
    const object = pending.pop()!;
    if (object !== model) {
      if (object.matrixAutoUpdate) object.updateMatrix();
      if (object.matrixWorldAutoUpdate) object.matrixWorld.multiplyMatrices(object.parent!.matrixWorld, object.matrix);
    }
    if (isIconSkinnedMesh(object)) {
      if (object.bindMode === "attached") object.bindMatrixInverse.copy(object.matrixWorld).invert();
      else if (object.bindMode === "detached") object.bindMatrixInverse.copy(object.bindMatrix).invert();
    }
    for (const child of object.children) {
      if (slices.due()) { advance(); await slices.pause(); }
      pending.push(child);
    }
    const candidate = object as THREE.Mesh;
    const geometry = candidate.geometry;
    if (!geometry) continue;
    if (isIconMesh(object) && (isIconSkinnedMesh(object) || object.morphTargetInfluences?.some(Boolean) || (isIconInstancedMesh(object) && object.morphTexture))) {
      deformed.push(object);
      continue;
    }
    if (isIconInstancedMesh(object)) {
      if (!geometry.boundingBox) await geometryBounds(geometry, slices, advance);
      if (!geometry.boundingBox || geometry.boundingBox.isEmpty()) continue;
      if (!Number.isSafeInteger(object.count) || object.count < 0 || object.count > object.instanceMatrix.count) throw new Error("Cutter instance count is invalid");
      for (let i = 0; i < object.count; i++) {
        if (slices.due()) { advance(); await slices.pause(); }
        object.getMatrixAt(i, instance);
        matrix.multiplyMatrices(object.matrixWorld, instance);
        mesh.union(box.copy(geometry.boundingBox).applyMatrix4(matrix));
      }
    } else {
      const bounded = candidate as THREE.Mesh & { boundingBox?: THREE.Box3 | null; computeBoundingBox?: () => void };
      if (bounded.boundingBox !== undefined) {
        if (bounded.boundingBox === null) bounded.computeBoundingBox?.();
        if (bounded.boundingBox) mesh.union(box.copy(bounded.boundingBox).applyMatrix4(object.matrixWorld));
      } else {
        if (!geometry.boundingBox) await geometryBounds(geometry, slices, advance);
        if (geometry.boundingBox) mesh.union(box.copy(geometry.boundingBox).applyMatrix4(object.matrixWorld));
      }
    }
  }
  let remaining = MAX_POSED_BOUND_VERTICES;
  const vertex = new THREE.Vector3();
  for (const object of deformed) {
    const position = object.geometry.getAttribute("position");
    if (!position) continue;
    const count = isIconInstancedMesh(object) ? object.count : 1;
    if (isIconInstancedMesh(object) && (!Number.isSafeInteger(count) || count < 0 || count > object.instanceMatrix.count)) throw new Error("Cutter instance count is invalid");
    if (count > Math.floor(remaining / Math.max(1, position.count))) {
      mesh.min.setScalar(-Number.MAX_VALUE);
      mesh.max.setScalar(Number.MAX_VALUE);
      break;
    }
    remaining -= count * position.count;
    for (let i = 0; i < count; i++) {
      if (slices.due()) { advance(); await slices.pause(); }
      const primitive: Primitive = { object, instance: i, layer: "" };
      const posed = posedMeshPrimitive(primitive);
      meshPrimitiveWorldMatrix(primitive, matrix);
      for (let j = 0; j < position.count; j++) {
        if (slices.due()) { advance(); await slices.pause(); }
        mesh.expandByPoint(posed.getVertexPosition(j, vertex).applyMatrix4(matrix));
      }
    }
  }
  if (!finiteBounds(mesh) && !mesh.equals(new THREE.Box3())) throw new Error("Cutter operand bounds must be finite");
  progress?.(1);
  if (!solid) return mesh;
  solid.frame.updateWorldMatrix(true, false);
  let local: THREE.Box3;
  if (exactBox) local = new THREE.Box3(new THREE.Vector3(), new THREE.Vector3(...exactBox.size));
  else if (polyhedron) local = new THREE.Box3(new THREE.Vector3(...polyhedron.band.min), new THREE.Vector3(...polyhedron.band.max));
  else if (cylinder) local = localRadialBounds(cylinder.band, cylinder.band.lower, cylinder.band.upper, cylinder.band.radius);
  else if (sphere) local = localRadialBounds(sphere.band, -sphere.band.radius, sphere.band.radius, sphere.band.radius);
  else if (cone) local = localRadialBounds(cone.band, 0, cone.band.height, 0);
  else {
    const { frame, major, minor } = torus!.band;
    const radius = major + minor;
    local = localRadialBounds({ frame, radius }, -minor, minor, radius);
  }
  const proven = local.applyMatrix4(solid.frame.matrixWorld);
  if (!finiteBounds(proven)) throw new Error("Analytic cutter operand bounds must be finite");
  return mesh.union(proven);
}

async function collectSolidTriangles({ model: root, exactBox, polyhedron }: PlacedCutModel, slices: Slices, cutterSource?: number): Promise<CutTriangle<FaceOwner>[]> {
  const planar = exactBox ?? polyhedron;

  if (planar) {
    const { matrixWorld } = planar.frame, m = matrixWorld.elements;
    const determinant = matrixWorld.determinant();
    const scale = Math.hypot(m[0]!, m[1]!, m[2]!) * Math.hypot(m[4]!, m[5]!, m[6]!) * Math.hypot(m[8]!, m[9]!, m[10]!);
    if (!m.every(Number.isFinite) || !Number.isFinite(determinant) || !(Math.abs(determinant) > scale * 1e-8)) throw new Error("Analytic cutter placement is singular");
  }
  const pending: THREE.Object3D[] = [root];
  const triangles: CutTriangle<FaceOwner>[] = [];
  const localFaces: CutTriangle<FaceOwner>["points"][] = [];
  const matrix = new THREE.Matrix4(), vertex = new THREE.Vector3();
  while (pending.length) {
    if (slices.due()) await slices.pause();
    const node = pending.pop()!;
    if (!node.visible) continue;
    for (let i = node.children.length - 1; i >= 0; i--) {
      if (slices.due()) await slices.pause();
      pending.push(node.children[i]!);
    }
    if (isIconLine(node)) throw new Error("Cutter operands cannot contain separate authored lines");
    if (!isIconMesh(node)) continue;
    const object = node as THREE.Mesh;
    const count = isIconInstancedMesh(node) ? node.count : 1;
    if (!count) continue;
    const layer: string = node.userData[ICON_SOURCE_LAYER] ?? "";
    const geometry = object.geometry, position = geometry.getAttribute("position");
    if (!position) continue;
    const total = geometry.getIndex()?.count ?? position.count;
    const ranges = Array.isArray(object.material) ? geometry.groups : [{ start: 0, count: total, materialIndex: 0 }];
    const start = geometry.drawRange.start, end = Math.min(total, start + geometry.drawRange.count);
    let faces = 0;
    const active: typeof ranges = [];
    for (const range of ranges) {
      if (slices.due()) await slices.pause();
      const material = Array.isArray(object.material) ? object.material[range.materialIndex ?? 0] : object.material;
      if (!material || (planar && !material.visible)) continue;
      const amount = Math.max(0, Math.ceil((Math.min(end, range.start + range.count) - Math.max(start, range.start) - 2) / 3));
      if (amount) active.push(range);
      faces += amount;
      if (faces > MAX_INPUT_FACES - triangles.length) throw new Error("Cutter operand exceeded its triangle budget");
    }
    if (!faces) continue;
    if (count > Math.floor((MAX_INPUT_FACES - triangles.length) / faces)) throw new Error("Cutter operand exceeded its triangle budget");
    for (let instance = 0; instance < count; instance++) {
      if (slices.due()) await slices.pause();
      const primitive: Primitive = { object, instance, layer };
      const placement: OperandInstance = { object, cutterSource };
      const mesh = posedMeshPrimitive(primitive);
      const { geometry } = mesh;
      const position = geometry.getAttribute("position");
      if (!position) continue;
      meshPrimitiveWorldMatrix(primitive, matrix);
      if (planar && (isIconInstancedMesh(object) || isIconSkinnedMesh(mesh)
        || mesh.morphTargetInfluences?.length || !matrix.equals(planar.frame.matrixWorld))) {
        throw new Error("The analytic render mesh must use its attachment frame without deformation");
      }
      if (polyhedron && (!(position.array instanceof Float32Array) || position.normalized || position.itemSize !== 3)) {
        throw new Error("The analytic polyhedron render mesh requires unnormalized Float32 coordinates");
      }
      const index = geometry.getIndex(), total = index?.count ?? position.count;
      const start = geometry.drawRange.start, end = Math.min(total, start + geometry.drawRange.count);
      const mirrored = matrix.determinant() < 0;
      const order = mirrored ? [0, 2, 1] : [0, 1, 2];
      const normalAttribute = geometry.getAttribute("normal");
      const normal = normalAttribute && !isIconSkinnedMesh(mesh) && !mesh.morphTargetInfluences?.some(Boolean)
        ? { attribute: normalAttribute, matrix: new THREE.Matrix3().getNormalMatrix(matrix) }
        : undefined;
      const world = new Map<number, CutPoint>();
      const worldPoint = (index: number): CutPoint => {
        const known = world.get(index);
        if (known) return known;
        const placed = mesh.getVertexPosition(index, vertex).applyMatrix4(matrix).toArray();
        world.set(index, placed);
        return placed;
      };
      const local = (index: number): CutPoint => [position.getX(index), position.getY(index), position.getZ(index)];
      for (const range of active) {
        const material = Array.isArray(mesh.material) ? mesh.material[range.materialIndex ?? 0] : mesh.material;
        if (!material || (planar && !material.visible)) continue;
        const stop = Math.min(end, range.start + range.count);
        for (let first = Math.max(start, range.start); first + 2 < stop; first += 3) {
          if (slices.due()) await slices.pause();
          if (triangles.length >= MAX_INPUT_FACES) throw new Error("Cutter operand exceeded its triangle budget");
          const indices = order.map((offset) => index?.getX(first + offset) ?? first + offset) as [number, number, number];
          const points = indices.map(polyhedron ? local : worldPoint) as [CutPoint, CutPoint, CutPoint];
          triangles.push({ points, source: { instance: placement, material, indices, normal } });
          if (planar) {
            const [a, b, c] = polyhedron ? points : indices.map(local) as [CutPoint, CutPoint, CutPoint];
            localFaces.push(mirrored ? [a, c, b] : [a, b, c]);
          }
        }
      }
    }
  }
  if (exactBox && !(await slices.drain(coversBox(exactBox.size, localFaces)))) {
    throw new Error("The render mesh does not match its analytic box");
  }
  if (polyhedron) {
    const snapped = await slices.drain(projectPolyhedronMesh(polyhedron.band, localFaces));
    if (!snapped) throw new Error("The render mesh does not match its analytic polyhedron");
    const placement = polyhedron.frame.matrixWorld, mirrored = placement.determinant() < 0;
    const world = new Map<CutPoint, CutPoint>();
    const place = (point: CutPoint): CutPoint => {
      const known = world.get(point);
      if (known) return known;
      const placed = vertex.set(...point).applyMatrix4(placement).toArray();
      world.set(point, placed);
      return placed;
    };
    for (const [index, [a, b, c]] of snapped.entries()) {
      if (slices.due()) await slices.pause();
      triangles[index] = { points: mirrored ? [place(a), place(c), place(b)] : [place(a), place(b), place(c)], source: triangles[index]!.source };
    }
  }
  return triangles;
}

/** 🪓️ Certifies independent solid parts, while keeping coupled boundaries together. */
async function collectOperandSolids(model: PlacedCutModel, slices: Slices, sourceIndex?: number): Promise<readonly CutFace<FaceOwner>[][]> {
  const triangles = await collectSolidTriangles(model, slices, sourceIndex);
  if (triangles[0]?.source.instance === triangles.at(-1)?.source.instance) return [await slices.drain(solidFaces(triangles))];
  const parts = new Map<OperandInstance, CutTriangle<FaceOwner>[]>();
  for (const triangle of triangles) {
    if (slices.due()) await slices.pause();
    const { instance } = triangle.source;
    const part = parts.get(instance);
    if (part) part.push(triangle);
    else parts.set(instance, [triangle]);
  }
  if (parts.size > 1) {
    const solids: CutFace<FaceOwner>[][] = [];
    try {
      for (const part of parts.values()) solids.push(await slices.drain(solidFaces(part)));
      return solids;
    } catch (error) {
      if (slices.signal?.aborted) throw error;
    }
  }
  return [await slices.drain(solidFaces(triangles))];
}

function assemblyBodyNodes(model: PlacedCutModel, bodies: readonly (readonly CutFace<FaceOwner>[])[]): readonly number[] | undefined {
  if (!model.exactAssembly || model.exactAssembly.length !== bodies.length) return;
  const expected = new Set(model.exactAssembly.map(part => part.node)), found = new Set<number>();
  if (expected.size !== bodies.length) return;
  const nodes: number[] = [];
  for (const body of bodies) {
    const object = body[0]?.source.instance.object, node = object?.userData[ICON_SOURCE_NODE];
    if (!object || !Number.isInteger(node) || !expected.has(node) || found.has(node) ||
      body.some(face => face.source.instance.object !== object || face.source.instance.cutterSource !== undefined)) return;
    found.add(node);
    nodes.push(node);
  }
  return nodes;
}

function appendVertex(part: Part, vertex: CutVertex, face: CutFace<FaceOwner>, position: THREE.Vector3, normal: THREE.Vector3): void {
  const [x, y, z] = vertex.point;
  part.positions.push(x, y, z);
  part.bounds.expandByPoint(position.set(x, y, z));
  const { indices: [a, b, c], normal: authored } = face.source;
  const [u, v, w] = vertex.weights;
  normal.set(0, 0, 0);
  if (authored) {
    const { attribute, matrix } = authored;
    normal.set(
      u * attribute.getX(a) + v * attribute.getX(b) + w * attribute.getX(c),
      u * attribute.getY(a) + v * attribute.getY(b) + w * attribute.getY(c),
      u * attribute.getZ(a) + v * attribute.getZ(b) + w * attribute.getZ(c),
    ).applyNormalMatrix(matrix);
    if (face.flipped) normal.negate();
  }
  if (!(normal.lengthSq() > 0) || !Number.isFinite(normal.lengthSq())) normal.set(...face.plane.normal);
  part.normals.push(normal.x, normal.y, normal.z);
  for (const { source, data } of part.attributes.values()) for (let component = 0; component < source.itemSize; component++) {
    data.push(u * source.getComponent(a, component) + v * source.getComponent(b, component) + w * source.getComponent(c, component));
  }
}

/** 🧱️ Packs each retained instance and material around its own bounds before rounding to Float32. */
async function reconstruct(bodies: readonly (readonly CutFace<FaceOwner>[])[], slices: Slices, bodyNodes?: readonly number[]): Promise<PlacedCutModel> {
  const groups: Map<OperandInstance, Map<THREE.Material, Part>>[] = [];
  const position = new THREE.Vector3(), normal = new THREE.Vector3();
  for (const faces of bodies) {
    const group = new Map<OperandInstance, Map<THREE.Material, Part>>();
    groups.push(group);
    for (const face of faces) {
      if (slices.due()) await slices.pause();
      const { instance, material } = face.source;
      const { object } = instance;
      let parts = group.get(instance);
      if (!parts) group.set(instance, (parts = new Map()));
      let part = parts.get(material);
      if (!part) {
        const attributes = new Map<string, { source: THREE.BufferAttribute | THREE.InterleavedBufferAttribute; data: number[] }>();
        for (const name of ATTRIBUTES) {
          const source = object.geometry.getAttribute(name);
          if (source) attributes.set(name, { source, data: [] });
        }
        parts.set(material, (part = { material, bounds: new THREE.Box3(), attributes, positions: [], normals: [] }));
      }
      const vertices = face.vertices;
      for (let index = 1; index + 1 < vertices.length; index++) {
        if (slices.due()) await slices.pause();
        const a = vertices[0]!, b = vertices[index]!, c = vertices[index + 1]!;
        appendVertex(part, a, face, position, normal);
        appendVertex(part, b, face, position, normal);
        appendVertex(part, c, face, position, normal);
      }
    }
  }
  const model = new THREE.Group(), geometries: THREE.BufferGeometry[] = [];
  model.userData[ICON_SOURCE_ROOT] = true;
  const dispose = () => { for (const geometry of geometries) geometry.dispose(); };
  try {
    for (const [body, group] of groups.entries()) for (const [{ object, cutterSource }, parts] of group) for (const part of parts.values()) {
      await slices.tick();
      const geometry = new THREE.BufferGeometry();
      geometries.push(geometry);
      const origin = part.bounds.getCenter(position);
      const vertices = new Float32Array(part.positions.length);
      for (let at = 0; at < vertices.length; at += 3) {
        if (slices.due()) await slices.pause();
        vertices[at] = part.positions[at]! - origin.x;
        vertices[at + 1] = part.positions[at + 1]! - origin.y;
        vertices[at + 2] = part.positions[at + 2]! - origin.z;
      }
      geometry.setAttribute("position", new THREE.BufferAttribute(vertices, 3));
      geometry.setAttribute("normal", new THREE.Float32BufferAttribute(part.normals, 3));
      for (const [name, { source, data }] of part.attributes) geometry.setAttribute(name, new THREE.Float32BufferAttribute(data, source.itemSize));
      const mesh = new THREE.Mesh(geometry, part.material);
      mesh.position.copy(origin);
      mesh.castShadow = object.castShadow;
      mesh.receiveShadow = object.receiveShadow;
      mesh.userData[ICON_SOURCE_LAYER] = object.userData[ICON_SOURCE_LAYER];
      mesh.userData[ICON_SOURCE_NODE] = bodyNodes?.[body] ?? body;
      if (cutterSource !== undefined) mesh.userData[ICON_CUTTER_SOURCE] = cutterSource;
      model.add(mesh);
    }
    return { model, dispose };
  } catch (error) {
    dispose();
    throw error;
  }
}

interface SphereTool {
  readonly source: PlacedCutModel;
  readonly sourceIndex: number;
}

const sphereDistance = (a: SphereCutSphere, b: SphereCutSphere) =>
  Math.hypot(a.center[0] - b.center[0], a.center[1] - b.center[1], a.center[2] - b.center[2]);

function transverseSphereCuts(stock: SphereCutSphere, cutters: readonly SphereCutSphere[], cavities: readonly SphereCutSphere[], options: SphereCutOptions, allowExternalIntersection = false) {
  if (cutters.length === 2) {
    const [first, second] = cutters.map(({ center }) => {
      const delta = center.map((value, axis) => value - stock.center[axis]!);
      const distance = Math.hypot(...delta);
      return delta.map(value => value / distance);
    });
    if (first!.every((value, axis) => value === -second![axis]!)) {
      return generateOpposedSphereCuts(stock, cutters, { ...options, maxAngle: Math.PI / 16 }, cavities);
    }
  }
  return generateMultiAxisSphereCuts(stock, cutters, { ...options, maxAngle: Math.PI / 8, maxChecks: 2_000_000, allowExternalIntersection }, cavities);
}

function* overlappingSphereCut(stock: SphereCutSphere, crossing: SphereCutSphere, enclosed: SphereCutSphere, options: SphereCutOptions, independent: readonly SphereCutSphere[] = []) {
  const { rims: [rim, cavityRim], cutterIndices: [cutterIndices, cavityIndices], ...mesh } = yield* generateInteractingSphereCut(
    stock, crossing, enclosed, { ...options, maxAngle: Math.PI / 12, offAxisMaxAngle: Math.PI / 8, maxChecks: 2_000_000 },
  );
  const extra = yield* (function* () {
    const scan = appendCutCavities(stock, [crossing, enclosed], independent, { ...options, maxAngle: Math.PI / 8 }, { ...mesh, cutterIndices: [cutterIndices, cavityIndices] }, 2_000_000);
    for (;;) {
      const step = scan.next();
      if (step.done === true) return step.value;
      yield { phase: "cavities" as const, completed: step.value, total: 1 };
    }
  })();
  return { ...mesh, rim, cavityRim, cutterIndices, cavityIndices: [cavityIndices, ...extra] };
}

const SPHERE_CUT_PROGRESS = {
  patches: [0, 0.07], cavities: [0.07, 0.07], sampling: [0.14, 0.08],
  hull: [0.22, 0.48], assembly: [0.70, 0.08], certification: [0.78, 0.18],
  stock: [0, 0.20], "union-patches": [0.20, 0.10], "union-certification": [0.30, 0.35],
  rims: [0, 0.04], "first-cutter": [0.50, 0.13], "second-cutter": [0.63, 0.13], cavity: [0.65, 0.05],
} as const;

const SPHERE_MULTI_AXIS_PROGRESS = {
  ...SPHERE_CUT_PROGRESS, patches: [0, 0.18], sampling: [0.18, 0.12], hull: [0.30, 0.42],
  assembly: [0.72, 0.08], certification: [0.80, 0.19], cavities: [0.92, 0.04],
} as const;

const SPHERE_OVERLAP_PROGRESS = {
  ...SPHERE_CUT_PROGRESS, stock: [0, 0.12], "union-patches": [0.12, 0.08],
  "union-certification": [0.20, 0.15], sampling: [0.35, 0.14], hull: [0.49, 0.20],
  assembly: [0.69, 0.09], certification: [0.78, 0.18],
} as const;

const SPHERE_TRANSVERSE_OVERLAP_PROGRESS = {
  ...SPHERE_CUT_PROGRESS, "union-patches": [0.04, 0.08], "union-certification": [0.12, 0.10],
  stock: [0.22, 0.28], assembly: [0.76, 0.03], certification: [0.79, 0.17],
} as const;

const SPHERE_TRIPLE_PROGRESS = {
  ...SPHERE_CUT_PROGRESS, stock: [0.04, 0.24], "first-cutter": [0.28, 0.23],
  "second-cutter": [0.51, 0.23], assembly: [0.74, 0.04],
} as const;

function sphereRimEdge(rim: SphereCutResult["rim"], owner: VerifiedSphereSource, id: string, range: [number, number] = [0, 2 * Math.PI]): Payload["edges"][number] {
  return {
    id, layer: owner.object.userData[ICON_SOURCE_LAYER],
    curve: {
      kind: "ellipse", center: [...rim.center],
      majorAxis: [rim.u[0] * rim.radius, rim.u[1] * rim.radius, rim.u[2] * rim.radius],
      minorAxis: [rim.v[0] * rim.radius, rim.v[1] * rim.radius, rim.v[2] * rim.radius],
      range,
    },
  };
}

async function sphereDifference(subject: PlacedCutModel, tools: readonly SphereTool[], slices: Slices, progress?: (completed: number) => void): Promise<PlacedCutModel | undefined> {
  const stock = await slices.drain(verifySphereSource(subject));
  if (!stock) return;
  const model = new THREE.Group();
  model.userData[ICON_SOURCE_ROOT] = true;
  const interacting: { sphere: VerifiedSphereSource; sourceIndex: number; enclosed: boolean; transverse: boolean }[] = [];
  for (const { source, sourceIndex } of tools) {
    const sphere = await slices.drain(verifySphereSource(source));
    if (!sphere) return;
    const distance = sphereDistance(stock, sphere);
    const tolerance = 64 * Number.EPSILON * Math.max(distance, stock.radius, sphere.radius);
    if (distance > stock.radius + sphere.radius + tolerance) continue;
    if ((distance === 0 && stock.radius === sphere.radius) || distance + stock.radius < sphere.radius - tolerance) {
      return { model, cutLinework: { version: 1, edges: [] } };
    }
    const enclosed = distance + sphere.radius < stock.radius - tolerance;
    const transverse = distance > Math.abs(stock.radius - sphere.radius) + tolerance && distance < stock.radius + sphere.radius - tolerance;
    if (!enclosed && !transverse) {
      const contact = exactSphereContact(stock, sphere);
      if (contact === "separated") continue;
      if (contact === "covered") return { model, cutLinework: { version: 1, edges: [] } };
    }
    interacting.push({ sphere, sourceIndex, enclosed, transverse });
  }
  const enclosed: typeof interacting = [];
  const crossing: typeof interacting = [];
  for (const tool of interacting) {
    let redundant = false;
    for (const other of interacting) {
      if (slices.due()) await slices.pause();
      if (tool === other || tool.sphere.radius > other.sphere.radius) continue;
      const distance = sphereDistance(tool.sphere, other.sphere);
      const tolerance = 64 * Number.EPSILON * other.sphere.radius;
      const reach = distance + tool.sphere.radius;
      if (reach < other.sphere.radius - tolerance
        || (tool.sphere.radius < other.sphere.radius && reach <= other.sphere.radius + tolerance && exactSphereContact(tool.sphere, other.sphere) === "covered")
        || (distance === 0 && tool.sphere.radius === other.sphere.radius && other.sourceIndex < tool.sourceIndex)) {
        redundant = true;
        break;
      }
    }
    if (redundant) continue;
    if (tool.enclosed) enclosed.push(tool);
    else if (tool.transverse) crossing.push(tool);
    else return;
  }
  if (!crossing.length && !enclosed.length) return subject;
  if (crossing.length > MULTI_AXIS_MAX_CUTTERS) return;
  const sample = { maxAngle: Math.PI / 40, maxTriangles: 40_000 };
  const cavities = enclosed.map(tool => tool.sphere);
  const crossingSpheres = crossing.map(tool => tool.sphere);
  const cutter = crossingSpheres[0];
  let overlap: readonly [SphereCutSphere, SphereCutSphere] | undefined;
  const first = cutter ?? cavities[0], second = crossingSpheres[1] ?? (cutter ? cavities[0] : cavities[1]);
  if ((crossing.length === 2 || crossing.length + cavities.length === 2) && first && second) {
    const distance = sphereDistance(first, second);
    const tolerance = 64 * Number.EPSILON * Math.max(distance, first.radius, second.radius);
    if (distance + tolerance < first.radius + second.radius) overlap = [first, second];
  }
  const separated = (a: SphereCutSphere, b: SphereCutSphere) => sphereDistance(a, b) > a.radius + b.radius + 64 * Number.EPSILON * Math.max(a.radius, b.radius);
  let mixedIndex = -1;
  if (crossing.length === 1 && enclosed.length > 1) {
    let valid = true;
    for (const [index, { sphere }] of enclosed.entries()) {
      if (slices.due()) await slices.pause();
      const distance = sphereDistance(cutter!, sphere);
      const tolerance = 64 * Number.EPSILON * Math.max(distance, cutter!.radius, sphere.radius);
      if (distance + tolerance < cutter!.radius + sphere.radius) {
        if (mixedIndex >= 0) valid = false;
        mixedIndex = index;
      } else if (!separated(cutter!, sphere)) valid = false;
      for (let other = 0; other < index; other++) {
        if (slices.due()) await slices.pause();
        if (!separated(sphere, enclosed[other]!.sphere)) valid = false;
      }
    }
    if (!valid) mixedIndex = -1;
  }
  if (mixedIndex >= 0) overlap = [cutter!, enclosed[mixedIndex]!.sphere];
  const disjointIndex = !crossing.length && enclosed.length === 3 ? enclosed.findIndex(({ sphere }, index) => {
    const [a, b] = enclosed.filter((_, other) => index !== other);
    return a && b && separated(sphere, a.sphere) && separated(sphere, b.sphere)
      && sphereDistance(a.sphere, b.sphere) + 64 * Number.EPSILON * Math.max(a.sphere.radius, b.sphere.radius) < a.sphere.radius + b.sphere.radius;
  }) : -1;
  const orderedEnclosed = mixedIndex >= 0 ? [enclosed[mixedIndex]!, ...enclosed.filter((_, index) => index !== mixedIndex)]
    : disjointIndex < 0 ? enclosed : [...enclosed.filter((_, index) => index !== disjointIndex), enclosed[disjointIndex]!];
  let transverseOverlap = crossing.length === 2 ? overlap : undefined;
  let externalOverlap = false;
  if (transverseOverlap) {
    const [a, b] = transverseOverlap;
    const relative = new THREE.Vector3(...a.center).sub(new THREE.Vector3(...stock.center));
    const axis = new THREE.Vector3(...b.center).sub(new THREE.Vector3(...a.center));
    const distance = axis.length();
    if (distance > Math.abs(a.radius - b.radius)) {
      axis.divideScalar(distance);
      const level = (distance + (a.radius - b.radius) * (a.radius + b.radius) / distance) / 2;
      const radius = Math.sqrt((a.radius - level) * (a.radius + level));
      const axial = relative.dot(axis);
      const radial = relative.addScaledVector(axis, -axial).length();
      const nearest = Math.hypot(axial + level, radial - radius);
      externalOverlap = nearest > stock.radius + 64 * Number.EPSILON * Math.max(nearest, stock.radius);
      if (externalOverlap) transverseOverlap = overlap = undefined;
    }
  }
  const triple = transverseOverlap && isTripleSphereCutApplicable(stock, transverseOverlap) ? transverseOverlap : undefined;
  const overlapSampling = { ...sample, maxAngle: Math.PI / 8, maxChecks: 2_000_000 };
  const scan = disjointIndex >= 0 ? generateOverlappingCavities(stock, orderedEnclosed.map(({ sphere }) => sphere), overlapSampling)
    : triple ? generateTripleSphereCut(stock, triple, overlapSampling)
    : transverseOverlap ? generateOverlappingTransverseCut(stock, transverseOverlap, overlapSampling)
    : crossing.length > 1 ? transverseSphereCuts(stock, crossingSpheres, cavities, sample, externalOverlap)
    : cutter ? overlap ? overlappingSphereCut(stock, overlap[0], overlap[1], sample, mixedIndex >= 0 ? orderedEnclosed.slice(1).map(({ sphere }) => sphere) : [])
      : cavities.length ? generateSphereCutWithCavities(stock, cutter, cavities, sample) : generateSphereCut(stock, cutter, sample)
    : overlap ? generateEnclosedSphereUnion(stock, overlap, { stockMaxAngle: sample.maxAngle, cavityMaxAngle: Math.PI / 12, maxTriangles: sample.maxTriangles }) : generateSphereCavities(stock, cavities, sample);
  const phases = triple ? SPHERE_TRIPLE_PROGRESS : transverseOverlap ? SPHERE_TRANSVERSE_OVERLAP_PROGRESS : crossing.length > 1 ? SPHERE_MULTI_AXIS_PROGRESS : cutter && overlap ? SPHERE_OVERLAP_PROGRESS : SPHERE_CUT_PROGRESS;
  let step = scan.next(), reported = 0;
  while (step.done !== true) {
    if (progress && slices.spent()) {
      const work = step.value;
      let fraction: number;
      if ("phase" in work) {
        const [start, width] = phases[work.phase];
        fraction = mixedIndex >= 0 && work.phase === "cavities" ? 0.96 + 0.03 * Math.min(1, work.completed / work.total)
          : start + width * Math.min(1, work.completed / work.total);
      } else {
        fraction = 0.96 * Math.min(1, work.completedRings / work.totalRings);
      }
      if (fraction > reported) {
        reported = fraction;
        progress(reported);
      }
    }
    await slices.tick();
    step = scan.next();
  }
  const result = step.value;
  const independentCavities = transverseOverlap && cavities.length && ("seams" in result || "mutualRim" in result)
    ? appendCutCavities(stock, crossingSpheres, cavities, overlapSampling, result, overlapSampling.maxChecks - result.sampling.checks)
    : undefined;
  let appended: number[][] | undefined;
  if (independentCavities) {
    let next = independentCavities.next();
    while (!next.done) {
      if (progress && slices.spent()) progress(Math.max(reported, 0.96 + 0.03 * next.value));
      await slices.tick();
      next = independentCavities.next();
    }
    appended = next.value;
  }
  const crossingIndices = "seams" in result || "rims" in result ? result.cutterIndices : "rim" in result ? [result.cutterIndices] : [];
  const rims = "rims" in result ? result.rims : "rim" in result ? [result.rim] : [];
  const edges = rims.map((rim, index) => sphereRimEdge(rim, crossing[index]!.sphere, index ? `sphere-cut-rim-${index}` : "sphere-cut-rim"));
  if ("cavityRim" in result && result.cavityRim) edges.push(sphereRimEdge(result.cavityRim, orderedEnclosed[0]!.sphere, "sphere-cavity-rim"));
  if ("mutualRim" in result) edges.push(sphereRimEdge(result.mutualRim, crossing[0]!.sphere, "sphere-cutter-junction"));
  if ("seams" in result) {
    const owners = [crossing[0]!.sphere, crossing[1]!.sphere, crossing[0]!.sphere];
    const names = ["sphere-cut-rim", "sphere-cut-rim-1", "sphere-cutter-junction"];
    for (const [index, seam] of result.seams.entries()) {
      edges.push(sphereRimEdge(seam, owners[index]!, names[index]!, [seam.startAngle, seam.endAngle]));
    }
  }
  if ("unionRim" in result) edges.push(sphereRimEdge(result.unionRim, orderedEnclosed[0]!.sphere, "sphere-cavity-rim"));
  const cutLinework: Payload = { version: 1, edges };

  const geometries: THREE.BufferGeometry[] = [];
  const dispose = () => { for (const geometry of geometries) geometry.dispose(); };
  model.position.set(...result.origin);
  const emit = async (source: VerifiedSphereSource, indices: readonly number[], sourceIndex?: number) => {
    const positions: number[] = [], normals: number[] = [], used = new Map<number, number>();
    const localIndices = new Uint32Array(indices.length);
    const center = source.center.map((value, axis) => value - result.origin[axis]!);
    const sign = sourceIndex === undefined ? 1 : -1;
    for (const [at, vertex] of indices.entries()) {
      if (slices.due()) await slices.pause();
      let local = used.get(vertex);
      if (local === undefined) {
        local = positions.length / 3;
        used.set(vertex, local);
        const first = vertex * 3;
        const a = result.positions[first]!, b = result.positions[first + 1]!, c = result.positions[first + 2]!;
        positions.push(a, b, c);
        const x = a - center[0]!, y = b - center[1]!, z = c - center[2]!, length = Math.hypot(x, y, z);
        normals.push(sign * x / length, sign * y / length, sign * z / length);
      }
      localIndices[at] = local;
    }
    const geometry = new THREE.BufferGeometry();
    geometries.push(geometry);
    geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
    geometry.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
    geometry.setIndex(new THREE.BufferAttribute(localIndices, 1));
    const mesh = new THREE.Mesh(geometry, source.material);
    mesh.castShadow = source.object.castShadow;
    mesh.receiveShadow = source.object.receiveShadow;
    mesh.userData[ICON_SOURCE_LAYER] = source.object.userData[ICON_SOURCE_LAYER];
    mesh.userData[ICON_SOURCE_NODE] = 0;
    if (sourceIndex !== undefined) mesh.userData[ICON_CUTTER_SOURCE] = sourceIndex;
    model.add(mesh);
  };
  try {
    await emit(stock, result.subjectIndices);
    for (const [index, indices] of crossingIndices.entries()) {
      const { sphere, sourceIndex } = crossing[index]!;
      await emit(sphere, indices, sourceIndex);
    }
    const cavityIndices = appended ?? ("cavityIndices" in result ? result.cavityIndices : "rim" in result || "rims" in result || "seams" in result ? [] : result.cutterIndices);
    for (const [index, tool] of orderedEnclosed.entries()) {
      await emit(tool.sphere, cavityIndices[index]!, tool.sourceIndex);
    }
    const sphereCavities = registerGeneratedSphereSection({
      shells: (mixedIndex >= 0 ? [stock, ...orderedEnclosed.slice(1).map(({ sphere }) => sphere)] : disjointIndex >= 0 ? [stock, orderedEnclosed[2]!.sphere] : overlap && !appended ? [stock] : [stock, ...cavities]).map(({ center, radius }) => ({ center, radius })),
      union: disjointIndex >= 0 ? [orderedEnclosed[0]!.sphere, orderedEnclosed[1]!.sphere] : cutter ? undefined : overlap,
      crossingUnion: cutter ? overlap : undefined,
      crossings: overlap ? [] : crossingSpheres.map(({ center, radius }) => ({ center, radius })),
      maxAngle: result.sampling.maxAngle,
    });
    return { model, dispose, cutLinework, sphereCavities, cutAccuracy: subject.hasBrep || tools.some(({ source }) => source.hasBrep) ? "mesh" : undefined };
  } catch (error) {
    dispose();
    throw error;
  }
}

function sourceRequiresCorroboration(model: PlacedCutModel): boolean {
  return model.hasBrep === true;
}

/** ➖️ Applies ordered cutters and returns only the remaining visible subjects. */
export async function prepareCutModels<Model extends PlacedCutModel>(models: readonly Model[], slices: Slices, progress?: (completed: number) => void, renderExactCut?: RenderExactCut, proveSeparation?: ProveExactSeparation, admitted?: (source: PlacedCutModel) => boolean): Promise<readonly Model[]> {
  const subjects = models.filter(({ role }) => role !== "cutter");
  const cutters: { source: Model; sourceIndex: number; bounds: THREE.Box3 | undefined }[] = [];
  const cutterSources = models.map((source, sourceIndex) => ({ source, sourceIndex })).filter(({ source }) => source.role === "cutter");
  let lastProgress = 0;
  const publish = (value: number) => { if (value > lastProgress) { lastProgress = value; progress?.(value); slices.signal?.throwIfAborted(); } };
  for (const [index, { source, sourceIndex }] of cutterSources.entries()) {
    const bounds = await operandBounds(source, slices, subjects.length ? value => publish(.05 * (index + value) / cutterSources.length) : undefined);
    cutters.push({ source, sourceIndex, bounds });
  }
  const inputs = new Map<PlacedCutModel, readonly CutFace<FaceOwner>[][]>();
  const results: Model[] = [];
  const owned: PlacedCutModel[] = [];
  try {
    for (const [index, subject] of subjects.entries()) {
      const start = index === 0 && cutters.length ? .05 : index;
      const span = index === 0 && cutters.length ? .95 : 1;
      let bounds = await operandBounds(subject, slices, value => publish(start + span * .1 * value));
      let touching = cutters.filter((cutter) => sourceRequiresCorroboration(subject) || sourceRequiresCorroboration(cutter.source) || overlaps(bounds, cutter.bounds));
      let reported = 0;
      const report = progress && ((completed: number) => {
        if (completed <= reported) return;
        reported = completed;
        publish(start + span * (.1 + .9 * completed));
      });
      const candidateBounds = bounds;
      const candidatesSeparated = proveSeparation && admitted && admitted(subject) && candidateBounds && !candidateBounds.isEmpty() && cutters.length > 0 && cutters.every(cutter => admitted(cutter.source) && cutter.bounds && !cutter.bounds.isEmpty() && !candidateBounds.intersectsBox(cutter.bounds));
      const cutterSources = cutters.map(cutter => cutter.source);
      const wholeAssembly = candidatesSeparated && subject.exactAssembly
        ? await proveWholeAssemblyParts(subject, cutterSources, slices, proveSeparation, admitted, report)
        : undefined;
      const separated = !!wholeAssembly || (candidatesSeparated && !subject.exactAssembly
        && await proveStandaloneSeparation(subject, cutterSources, slices, proveSeparation, admitted, report));
      const withVerifiedAnchors = (owners?: readonly SeparatedAssemblyPart[]): Model => {
        if (![subject, ...cutterSources].some(source => source.exactAssembly?.some(part => part.sourceBytes))) return subject;
        return {
          ...subject, pairedSourceVerified: true,
          ...(owners && subject.exactAssembly?.some(part => part.sourceBytes)
            ? { retainedAssemblyAnchors: owners.map(({ node, path, topology }) => ({ node, path, topology })) }
            : {}),
        };
      };
      if (candidatesSeparated && !separated) {
        const refreshStart = reported, refreshSpan = (1 - refreshStart) * .05;
        bounds = await operandBounds(subject, slices, value => report?.(refreshStart + refreshSpan * value / (cutters.length + 1)));
        for (const [index, cutter] of cutters.entries()) {
          cutter.bounds = await operandBounds(cutter.source, slices, value => report?.(refreshStart + refreshSpan * (index + 1 + value) / (cutters.length + 1)));
          inputs.delete(cutter.source);
        }
        touching = cutters.filter(cutter => sourceRequiresCorroboration(subject) || sourceRequiresCorroboration(cutter.source) || overlaps(bounds, cutter.bounds));
      }
      const analytic = separated ? subject : touching.length && subject.sphere && touching.every(({ source }) => source.sphere)
        ? (touching.length === 1 ? await nativeSphereDifference(subject, touching[0]!.source, touching[0]!.sourceIndex, slices, report, renderExactCut) : undefined) ?? await sphereDifference(subject, touching, slices, report)
        : hasExactBoxInputs(subject, touching)
          ? await boxDifference(subject, touching, slices, report, renderExactCut, admitted)
          : touching.length === 1 && subject.exactBox && touching[0]!.source.cylinder
          ? await boxBoreDifference(subject, touching[0]!.source, touching[0]!.sourceIndex, slices, report, renderExactCut)
          : touching.length > 1 && subject.exactBox && touching.every(({ source }) => source.cylinder)
          ? await multiBoreDifference(subject, touching, slices, report, renderExactCut)
          : undefined;
      if (!touching.length || analytic === subject) results.push(separated ? withVerifiedAnchors(wholeAssembly) : subject);
      else if (analytic) {
        owned.push(analytic);
        results.push({ ...subject, ...analytic, hasBrep: false, exactGlb: undefined, exactAssembly: undefined, retainedAssemblyAnchors: undefined, exactBox: undefined, polyhedron: undefined, cylinder: undefined, cone: undefined, torus: undefined, sphere: undefined });
      } else {
        if (!bounds) throw new Error("Exact B-rep cutter operations require native solid topology");
        let partial = subject.exactAssembly && proveSeparation && admitted
          ? await proveSeparatedAssemblyParts(subject, cutterSources, slices, proveSeparation, admitted, report && (completed => report(completed * .25)))
          : undefined;
        if (!partial?.retained.length) partial = undefined;
        const meshStart = reported;
        const reportMesh = report && ((completed: number) => report(meshStart + (1 - meshStart) * completed));
        const refresh = async () => {
          inputs.clear();
          const refreshStart = reported, refreshSpan = (1 - refreshStart) * .05;
          bounds = await operandBounds(subject, slices, value => report?.(refreshStart + refreshSpan * value / (cutters.length + 1)));
          for (const [index, cutter] of cutters.entries()) cutter.bounds = await operandBounds(cutter.source, slices, value => report?.(refreshStart + refreshSpan * (index + 1 + value) / (cutters.length + 1)));
          touching = cutters.filter(cutter => sourceRequiresCorroboration(subject) || sourceRequiresCorroboration(cutter.source) || overlaps(bounds, cutter.bounds));
        };
        for (;;) {
          const bodies = await collectOperandSolids(subject, slices);
          const nodes = assemblyBodyNodes(subject, bodies);
          if (partial && (!nodes || partial.retained.length > bodies.length || partial.retained.some(owner => {
            const index = nodes.indexOf(owner.node);
            return index < 0 || bodies[index]?.[0]?.source.instance.object !== owner.object;
          }) || new Set(partial.retained.map(owner => owner.node)).size !== partial.retained.length)) partial = undefined;
          if (partial && partial.retained.length === bodies.length) {
            if (await partial.current()) { results.push(withVerifiedAnchors(partial.retained)); break; }
            partial = undefined;
            await refresh();
            continue;
          }
          const retainedNodes = new Set(partial?.retained.map(owner => owner.node));
          const selected = bodies.map((body, index) => ({ body, node: nodes?.[index] })).filter(({ node }) => node === undefined || !retainedNodes.has(node));
          const operations = selected.map(({ body }) => new SolidSubtraction(body));
          const candidateBounds = new THREE.Box3();
          reportMesh?.(0.1);
          for (const [cutIndex, { source, sourceIndex, bounds: toolBounds }] of touching.entries()) {
            slices.signal?.throwIfAborted();
            const active = operations.filter(operation => operation.faces.length);
            if (!active.length) break;
            const candidates: SolidSubtraction<FaceOwner>[] = [];
            for (const operation of active) {
              if (sourceRequiresCorroboration(subject) || sourceRequiresCorroboration(source)) candidates.push(operation);
              else {
                const { min, max } = await slices.drain(operation.measureBounds());
                candidateBounds.min.set(...min);
                candidateBounds.max.set(...max);
                if (overlaps(candidateBounds, toolBounds)) candidates.push(operation);
              }
            }
            if (!candidates.length) continue;
            let tools = inputs.get(source);
            if (!tools) inputs.set(source, (tools = await collectOperandSolids(source, slices, sourceIndex)));
            for (const [partIndex, tool] of tools.entries()) {
              for (const [bodyIndex, operation] of candidates.entries()) {
                slices.signal?.throwIfAborted();
                await slices.drain(operation.apply(tool));
                const fraction = (partIndex + (bodyIndex + 1) / candidates.length) / tools.length;
                reportMesh?.(0.1 + 0.8 * (cutIndex + fraction) / touching.length);
              }
            }
          }
          slices.signal?.throwIfAborted();
          const cut = await reconstruct(operations.map(operation => operation.faces), slices, nodes && selected.map(({ node }) => node!));
          let retainedAssemblyAnchors: NonNullable<PlacedCutModel["retainedAssemblyAnchors"]> | undefined;
          if (partial) {
            let current: boolean;
            try { current = await partial.current(); } catch (error) { cut.dispose?.(); throw error; }
            if (!current) {
              cut.dispose?.();
              partial = undefined;
              await refresh();
              continue;
            }
            try {
              const retained: NonNullable<PlacedCutModel["retainedAssemblyAnchors"]>[number][] = [];
              for (const owner of partial.retained) {
                const wrapper = new THREE.Group(), leaf = owner.object.clone(false);
                wrapper.matrixAutoUpdate = false;
                wrapper.matrix.copy(owner.matrixWorld);
                leaf.matrixAutoUpdate = false;
                leaf.position.set(0, 0, 0);
                leaf.quaternion.identity();
                leaf.scale.set(1, 1, 1);
                leaf.matrix.identity();
                wrapper.add(leaf);
                const path = [cut.model.children.length, 0];
                cut.model.add(wrapper);
                retained.push({ node: owner.node, path, topology: owner.topology });
              }
              retainedAssemblyAnchors = retained;
            } catch (error) { cut.dispose?.(); throw error; }
          }
          owned.push(cut);
          results.push({ ...subject, ...cut, hasBrep: false, cutAccuracy: subject.hasBrep || touching.some(({ source }) => source.hasBrep) ? "mesh" : undefined, exactGlb: undefined, exactAssembly: undefined, retainedAssemblyAnchors, cutLinework: undefined, sphereCavities: undefined, boxBore: undefined, exactBox: undefined, polyhedron: undefined, cylinder: undefined, cone: undefined, torus: undefined, sphere: undefined });
          break;
        }
      }
      publish(index + 1);
    }
    return results;
  } catch (error) {
    for (const result of owned) result.dispose?.();
    throw error;
  }
}

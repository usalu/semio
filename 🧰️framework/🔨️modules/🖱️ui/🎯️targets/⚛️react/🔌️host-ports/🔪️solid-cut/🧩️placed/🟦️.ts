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
import { generateSphereCut } from "../🌐️sphere-cut/🟦️.ts";
import { solidFaces, SolidSubtraction, type CutFace, type CutPoint, type CutTriangle, type CutVertex } from "../🟦️.ts";
import { meshPrimitiveWorldMatrix, posedMeshPrimitive, type Primitive } from "../../🖋️drawing/🧊️model/🟦️.ts";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT } from "../../🖋️drawing/🗂️layers/🟦️.ts";

const ATTRIBUTES = ["uv", "uv1", "uv2", "uv3", "color"] as const;
const MAX_INPUT_FACES = 100_000;
const MAX_POSED_BOUND_VERTICES = 300_000;

export const ICON_CUTTER_SOURCE = "semioIconCutterSource";

export interface PlacedCutModel {
  readonly model: THREE.Group;
  readonly role?: "subject" | "cutter";
  readonly hasBrep?: boolean;
  readonly exactBox?: { readonly size: CutPoint; readonly frame: THREE.Object3D };
  readonly polyhedron?: { readonly band: ConvexBoundary; readonly frame: THREE.Object3D };
  readonly cylinder?: { readonly band: CylinderBand; readonly frame: THREE.Object3D };
  readonly cone?: { readonly band: ConeBand; readonly frame: THREE.Object3D };
  readonly torus?: { readonly band: TorusBand; readonly frame: THREE.Object3D };
  readonly sphere?: { readonly band: SphereBand; readonly frame: THREE.Object3D };
  readonly cutLinework?: Payload;
  readonly dispose?: () => void;
}

interface FaceOwner {
  readonly object: THREE.Mesh;
  readonly material: THREE.Material;
  readonly indices: readonly [number, number, number];
  readonly cutterSource?: number;
  readonly normal?: { readonly attribute: THREE.BufferAttribute | THREE.InterleavedBufferAttribute; readonly matrix: THREE.Matrix3 };
}

interface Part {
  readonly material: THREE.Material;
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

async function operandBounds({ model, hasBrep, exactBox, polyhedron, cylinder, cone, torus, sphere }: PlacedCutModel, slices: Slices): Promise<THREE.Box3 | undefined> {
  const solid = exactBox ?? polyhedron ?? cylinder ?? cone ?? torus ?? sphere;
  if (hasBrep && !solid) return undefined;
  model.updateWorldMatrix(true, false);
  const mesh = new THREE.Box3(), box = new THREE.Box3(), instance = new THREE.Matrix4(), matrix = new THREE.Matrix4();
  const pending: THREE.Object3D[] = [model], deformed: THREE.Mesh[] = [];
  while (pending.length) {
    if (slices.due()) await slices.pause();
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
      if (slices.due()) await slices.pause();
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
      if (!geometry.boundingBox) geometry.computeBoundingBox();
      if (!geometry.boundingBox || geometry.boundingBox.isEmpty()) continue;
      if (!Number.isSafeInteger(object.count) || object.count < 0 || object.count > object.instanceMatrix.count) throw new Error("Cutter instance count is invalid");
      for (let i = 0; i < object.count; i++) {
        if (slices.due()) await slices.pause();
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
        if (!geometry.boundingBox) geometry.computeBoundingBox();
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
      if (slices.due()) await slices.pause();
      const primitive: Primitive = { object, instance: i, layer: "" };
      const posed = posedMeshPrimitive(primitive);
      meshPrimitiveWorldMatrix(primitive, matrix);
      for (let j = 0; j < position.count; j++) {
        if (slices.due()) await slices.pause();
        mesh.expandByPoint(posed.getVertexPosition(j, vertex).applyMatrix4(matrix));
      }
    }
  }
  if (!finiteBounds(mesh) && !mesh.equals(new THREE.Box3())) throw new Error("Cutter operand bounds must be finite");
  if (!solid) return mesh;
  solid.frame.updateWorldMatrix(true, false);
  let local: THREE.Box3;
  if (exactBox) local = new THREE.Box3(new THREE.Vector3(), new THREE.Vector3(...exactBox.size));
  else if (polyhedron) local = new THREE.Box3(new THREE.Vector3(...polyhedron.band.min), new THREE.Vector3(...polyhedron.band.max));
  else if (cylinder) local = localRadialBounds(cylinder.band, cylinder.band.lower, cylinder.band.upper, cylinder.band.radius);
  else if (sphere) local = localRadialBounds(sphere.band, -sphere.band.radius, sphere.band.radius, sphere.band.radius);
  else if (cone) local = localRadialBounds(cone.band, 0, cone.band.height, 0);
  else {
    const { frame, majorRadius, minorRadius } = torus!.band;
    const radius = majorRadius + minorRadius;
    local = localRadialBounds({ frame, radius }, -minorRadius, minorRadius, radius);
  }
  const proven = local.applyMatrix4(solid.frame.matrixWorld);
  if (!finiteBounds(proven)) throw new Error("Analytic cutter operand bounds must be finite");
  return mesh.union(proven);
}

async function collectSolid({ model: root, hasBrep, exactBox, polyhedron }: PlacedCutModel, slices: Slices, cutterSource?: number): Promise<CutFace<FaceOwner>[]> {
  const planar = exactBox ?? polyhedron;
  if (hasBrep && !planar) throw new Error("Exact B-rep cutter operations require native solid topology");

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
          triangles.push({ points, source: { object, material, indices, normal, cutterSource } });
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
  return slices.drain(solidFaces(triangles));
}

function appendVertex(part: Part, vertex: CutVertex, face: CutFace<FaceOwner>, origin: THREE.Vector3, normal: THREE.Vector3): void {
  const [x, y, z] = vertex.point;
  part.positions.push(x - origin.x, y - origin.y, z - origin.z);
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

async function reconstruct(faces: readonly CutFace<FaceOwner>[], origin: THREE.Vector3, slices: Slices): Promise<PlacedCutModel> {
  const groups = new Map<THREE.Mesh, { readonly cutterSource?: number; readonly parts: Map<THREE.Material, Part> }>();
  const normal = new THREE.Vector3();
  for (const face of faces) {
    if (slices.due()) await slices.pause();
    const { object, material, cutterSource } = face.source;
    let group = groups.get(object);
    if (!group) groups.set(object, (group = { cutterSource, parts: new Map() }));
    const { parts } = group;
    let part = parts.get(material);
    if (!part) {
      const attributes = new Map<string, { source: THREE.BufferAttribute | THREE.InterleavedBufferAttribute; data: number[] }>();
      for (const name of ATTRIBUTES) {
        const source = object.geometry.getAttribute(name);
        if (source) attributes.set(name, { source, data: [] });
      }
      parts.set(material, (part = { material, attributes, positions: [], normals: [] }));
    }
    const vertices = face.vertices;
    for (let index = 1; index + 1 < vertices.length; index++) {
      if (slices.due()) await slices.pause();
      const a = vertices[0]!, b = vertices[index]!, c = vertices[index + 1]!;
      appendVertex(part, a, face, origin, normal);
      appendVertex(part, b, face, origin, normal);
      appendVertex(part, c, face, origin, normal);
    }
  }
  const model = new THREE.Group(), geometries: THREE.BufferGeometry[] = [];
  model.position.copy(origin);
  model.userData[ICON_SOURCE_ROOT] = true;
  const dispose = () => { for (const geometry of geometries) geometry.dispose(); };
  try {
    for (const [object, { parts, cutterSource }] of groups) for (const part of parts.values()) {
      await slices.tick();
      const geometry = new THREE.BufferGeometry();
      geometries.push(geometry);
      geometry.setAttribute("position", new THREE.Float32BufferAttribute(part.positions, 3));
      geometry.setAttribute("normal", new THREE.Float32BufferAttribute(part.normals, 3));
      for (const [name, { source, data }] of part.attributes) geometry.setAttribute(name, new THREE.Float32BufferAttribute(data, source.itemSize));
      const mesh = new THREE.Mesh(geometry, part.material);
      mesh.castShadow = object.castShadow;
      mesh.receiveShadow = object.receiveShadow;
      mesh.userData[ICON_SOURCE_LAYER] = object.userData[ICON_SOURCE_LAYER];
      mesh.userData[ICON_SOURCE_NODE] = 0;
      if (cutterSource !== undefined) mesh.userData[ICON_CUTTER_SOURCE] = cutterSource;
      model.add(mesh);
    }
    return { model, dispose };
  } catch (error) {
    dispose();
    throw error;
  }
}

async function sphereDifference(subject: PlacedCutModel, cutter: PlacedCutModel, cutterSource: number, slices: Slices): Promise<PlacedCutModel | undefined> {
  const stock = await slices.drain(verifySphereSource(subject)), tool = await slices.drain(verifySphereSource(cutter));
  if (!stock || !tool) return;
  const distance = Math.hypot(...stock.center.map((value, axis) => value - tool.center[axis]!));
  const tolerance = 64 * Number.EPSILON * Math.max(distance, stock.radius, tool.radius);
  if (distance > stock.radius + tool.radius + tolerance) return subject;
  const model = new THREE.Group();
  model.userData[ICON_SOURCE_ROOT] = true;
  if ((distance === 0 && stock.radius === tool.radius) || distance + stock.radius < tool.radius - tolerance) return { model };
  if (!(distance > Math.abs(stock.radius - tool.radius) + tolerance && distance < stock.radius + tool.radius - tolerance)) return;
  const scan = generateSphereCut(stock, tool, { maxAngle: Math.PI / 40, maxTriangles: 40_000 });
  let step = scan.next();
  while (!step.done) {
    await slices.tick();
    step = scan.next();
  }
  const result = step.value;
  const { rim } = result;
  const cutLinework: Payload = {
    version: 1,
    edges: [{
      id: "sphere-cut-rim", layer: tool.object.userData[ICON_SOURCE_LAYER],
      curve: {
        kind: "ellipse", center: [...rim.center],
        majorAxis: [rim.u[0] * rim.radius, rim.u[1] * rim.radius, rim.u[2] * rim.radius],
        minorAxis: [rim.v[0] * rim.radius, rim.v[1] * rim.radius, rim.v[2] * rim.radius],
        range: [0, 2 * Math.PI],
      },
    }],
  };

  const geometries: THREE.BufferGeometry[] = [];
  const dispose = () => { for (const geometry of geometries) geometry.dispose(); };
  model.position.set(...result.origin);
  const emit = async (source: VerifiedSphereSource, indices: ArrayLike<number>, cut: boolean) => {
    const positions = Float32Array.from(result.positions), normals = new Float32Array(positions.length);
    const center = source.center.map((value, axis) => value - result.origin[axis]!);
    const sign = cut ? -1 : 1;
    for (let i = 0; i < positions.length; i += 3) {
      if (slices.due()) await slices.pause();
      const x = result.positions[i]! - center[0]!, y = result.positions[i + 1]! - center[1]!, z = result.positions[i + 2]! - center[2]!;
      const length = Math.hypot(x, y, z);
      if (length) {
        normals[i] = sign * x / length;
        normals[i + 1] = sign * y / length;
        normals[i + 2] = sign * z / length;
      }
    }
    const geometry = new THREE.BufferGeometry();
    geometries.push(geometry);
    geometry.setAttribute("position", new THREE.BufferAttribute(positions, 3));
    geometry.setAttribute("normal", new THREE.BufferAttribute(normals, 3));
    geometry.setIndex(new THREE.Uint32BufferAttribute(Uint32Array.from(indices), 1));
    const mesh = new THREE.Mesh(geometry, source.material);
    mesh.castShadow = source.object.castShadow;
    mesh.receiveShadow = source.object.receiveShadow;
    mesh.userData[ICON_SOURCE_LAYER] = source.object.userData[ICON_SOURCE_LAYER];
    mesh.userData[ICON_SOURCE_NODE] = 0;
    if (cut) mesh.userData[ICON_CUTTER_SOURCE] = cutterSource;
    model.add(mesh);
  };
  try {
    await emit(stock, result.subjectIndices, false);
    await emit(tool, result.cutterIndices, true);
    return { model, dispose, cutLinework };
  } catch (error) {
    dispose();
    throw error;
  }
}

/** ➖️ Applies ordered cutters and returns only the remaining visible subjects. */
export async function prepareCutModels<Model extends PlacedCutModel>(models: readonly Model[], slices: Slices, progress?: (completed: number) => void): Promise<readonly Model[]> {
  const subjects = models.filter(({ role }) => role !== "cutter");
  const cutters: { source: Model; sourceIndex: number; bounds: THREE.Box3 | undefined }[] = [];
  for (const [sourceIndex, source] of models.entries()) if (source.role === "cutter") cutters.push({ source, sourceIndex, bounds: await operandBounds(source, slices) });
  const inputs = new Map<PlacedCutModel, CutFace<FaceOwner>[]>();
  const results: Model[] = [];
  const owned: PlacedCutModel[] = [];
  try {
    for (const [index, subject] of subjects.entries()) {
      const bounds = await operandBounds(subject, slices);
      const touching = cutters.filter((cutter) => overlaps(bounds, cutter.bounds));
      const pair = touching.length === 1 && subject.sphere && touching[0]!.source.sphere ? touching[0] : undefined;
      const spherical = pair && await sphereDifference(subject, pair.source, pair.sourceIndex, slices);
      if (!touching.length || spherical === subject) results.push(subject);
      else if (spherical) {
        owned.push(spherical);
        results.push({ ...subject, ...spherical, hasBrep: false, sphere: undefined });
      } else {
        if (!bounds) throw new Error("Exact B-rep cutter operations require native solid topology");
        const cutOperation = new SolidSubtraction(await collectSolid(subject, slices));
        for (const { source, sourceIndex, bounds: toolBounds } of touching) {
          if (!cutOperation.faces.length) break;
          if (!overlaps(bounds, toolBounds)) continue;
          let tool = inputs.get(source);
          if (!tool) inputs.set(source, (tool = await collectSolid(source, slices, sourceIndex)));
          await slices.drain(cutOperation.apply(tool));
          const remaining = cutOperation.bounds;
          if (remaining) {
            bounds.min.set(...remaining.min);
            bounds.max.set(...remaining.max);
          }
        }
        const cut = await reconstruct(cutOperation.faces, bounds.getCenter(new THREE.Vector3()), slices);
        owned.push(cut);
        results.push({ ...subject, ...cut, hasBrep: false, exactBox: undefined, polyhedron: undefined, cylinder: undefined, cone: undefined, torus: undefined, sphere: undefined });
      }
      progress?.(index + 1);
    }
    return results;
  } catch (error) {
    for (const result of owned) result.dispose?.();
    throw error;
  }
}

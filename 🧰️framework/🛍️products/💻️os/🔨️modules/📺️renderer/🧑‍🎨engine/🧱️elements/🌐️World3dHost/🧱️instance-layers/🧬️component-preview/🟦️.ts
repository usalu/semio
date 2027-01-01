/** 🧬️ Owns the geometry copies that draw a selected-vertex transform while an edit is in flight. */
import { Box3, BufferAttribute, BufferGeometry, ThreeSphere, type Group, type Object3D, Quaternion, Vector3 } from "@semio-tech/ui-react";
import { type WorldGumballLivePreviewDelta } from "../../🧮️gumball-math/🟦️.ts";

type Triple = readonly [number, number, number];
type GeometryNode = Object3D & { geometry: BufferGeometry };
type GeometryAttribute = ReturnType<BufferGeometry["getAttribute"]>;
type UploadBuffer = Exclude<GeometryAttribute, { data: unknown }> | Extract<GeometryAttribute, { data: unknown }>["data"];
type UploadRange = { start: number; count: number };
type GeometryUploads = Map<UploadBuffer, { ranges: UploadRange[]; covering: boolean }>;
const MAX_COMPONENT_UPLOAD_RANGES = 32;
type GeometryPreview = {
  readonly original: BufferGeometry;
  readonly preview: BufferGeometry;
  readonly source: BufferGeometry;
  readonly sourceCurrent: () => boolean;
  readonly world: Object3D["matrixWorld"];
  readonly bounds: Box3;
  readonly slots: readonly number[];
  readonly wide: boolean;
  readonly uploads: GeometryUploads;
  readonly normalFaces?: ReadonlyMap<number, readonly number[]>;
};

const vertexIdsByGeometry = new WeakMap<BufferGeometry, ArrayLike<number>>();

/** 🔗️ Binds draw positions to document vertex identities, including repeated corners and both ends of each edge. */
export function bindWorldComponentVertices(geometry: BufferGeometry, ids: ArrayLike<number> | undefined): void {
  if (ids && ids.length === geometry.getAttribute("position")?.count) vertexIdsByGeometry.set(geometry, ids);
  else vertexIdsByGeometry.delete(geometry);
}

function hasGeometry(node: Object3D): node is GeometryNode {
  return "geometry" in node && (node.geometry as BufferGeometry | undefined)?.isBufferGeometry === true;
}

function componentAttributeVersion(attribute: GeometryAttribute): number {
  return "data" in attribute ? attribute.data.version : attribute.version;
}

function worldComponentSourceCurrent(original: BufferGeometry, source: BufferGeometry): () => boolean {
  const ids = vertexIdsByGeometry.get(source);
  const position = source.getAttribute("position");
  const positionVersion = componentAttributeVersion(position);
  const index = original.getIndex();
  const indexVersion = index?.version;
  const attributes = Object.entries(original.attributes).map(([name, attribute]) => ({ name, attribute, version: componentAttributeVersion(attribute) }));
  return () => vertexIdsByGeometry.get(source) === ids && source.getAttribute("position") === position && componentAttributeVersion(position) === positionVersion
    && original.getIndex() === index && index?.version === indexVersion && Object.keys(original.attributes).length === attributes.length
    && attributes.every(({ name, attribute, version }) => original.getAttribute(name) === attribute && componentAttributeVersion(attribute) === version);
}

function restoreGeometry(node: GeometryNode, copy: GeometryPreview): void {
  if (node.geometry === copy.preview) node.geometry = copy.original;
  copy.preview.dispose();
}

function recordComponentUpload(uploads: GeometryUploads, attribute: GeometryAttribute, index: number): void {
  const interleaved = "data" in attribute;
  const buffer = interleaved ? attribute.data : attribute;
  const start = interleaved ? index * attribute.data.stride + attribute.offset : index * attribute.itemSize;
  const end = start + 3;
  const plan = uploads.get(buffer);
  if (!plan) {
    uploads.set(buffer, { ranges: [{ start, count: 3 }], covering: false });
    return;
  }
  const { ranges } = plan;
  if (plan.covering) {
    const range = ranges[0]!;
    const coveringEnd = Math.max(range.start + range.count, end);
    range.start = Math.min(range.start, start);
    range.count = coveringEnd - range.start;
    return;
  }
  let first = 0, mergedStart = start, mergedEnd = end;
  while (first < ranges.length && ranges[first]!.start + ranges[first]!.count < mergedStart) first += 1;
  let last = first;
  while (last < ranges.length && ranges[last]!.start <= mergedEnd) {
    mergedStart = Math.min(mergedStart, ranges[last]!.start);
    mergedEnd = Math.max(mergedEnd, ranges[last]!.start + ranges[last]!.count);
    last += 1;
  }
  ranges.splice(first, last - first, { start: mergedStart, count: mergedEnd - mergedStart });
  if (ranges.length > MAX_COMPONENT_UPLOAD_RANGES) {
    const firstRange = ranges[0]!, lastRange = ranges[ranges.length - 1]!;
    ranges.splice(0, ranges.length, { start: firstRange.start, count: lastRange.start + lastRange.count - firstRange.start });
    plan.covering = true;
  }
}

const COMPONENT_PREVIEW_SLICE = 128;

const COMPONENT_COPY_BYTES = 64 * 1024;

type InterleavedAttribute = Extract<GeometryAttribute, { data: unknown }>;
type GeometryCopyStorage = { interleavedBuffers: Record<string, InterleavedAttribute["data"]> };
type CopyArray = BufferAttribute["array"];

function* copyWorldComponentArray(values: CopyArray): Generator<void, CopyArray, void> {
  const ArrayType = values.constructor as new (length: number) => CopyArray;
  const copied = new ArrayType(values.length);
  const items = COMPONENT_COPY_BYTES / values.BYTES_PER_ELEMENT;
  for (let first = 0; first < values.length; first += items) {
    if (first > 0) yield;
    copied.set(values.subarray(first, Math.min(first + items, values.length)), first);
  }
  return copied;
}

function* copyWorldComponentAttribute(attribute: GeometryAttribute, storage: GeometryCopyStorage): Generator<void, GeometryAttribute, void> {
  if ("data" in attribute) {
    const source = attribute.data;
    if (!storage.interleavedBuffers[source.uuid]) {
      const Constructor = source.constructor as new (array: CopyArray, stride: number, instances?: number) => typeof source;
      const instances = "meshPerAttribute" in source && typeof source.meshPerAttribute === "number" ? source.meshPerAttribute : undefined;
      const array = yield* copyWorldComponentArray(source.array);
      storage.interleavedBuffers[source.uuid] = new Constructor(array, source.stride, instances).setUsage(source.usage);
    }
    return attribute.clone(storage);
  }
  return yield* copyWorldComponentBufferAttribute(attribute);
}

function* copyWorldComponentBufferAttribute(attribute: BufferAttribute): Generator<void, BufferAttribute, void> {
  if (attribute.constructor !== BufferAttribute) return attribute.clone();
  const copied = yield* copyWorldComponentArray(attribute.array);
  const output = new BufferAttribute(copied, attribute.itemSize, attribute.normalized);
  output.name = attribute.name;
  output.setUsage(attribute.usage);
  output.gpuType = attribute.gpuType;
  return output;
}

function* copyWorldComponentGeometry(source: BufferGeometry): Generator<void, BufferGeometry, void> {
  const wide = "isLineSegmentsGeometry" in source && source.isLineSegmentsGeometry === true && source.type === "LineSegmentsGeometry";
  if ((!wide && source.constructor !== BufferGeometry) || Object.keys(source.morphAttributes).length > 0) return source.clone();
  const index = source.getIndex(), names = Object.keys(source.attributes);
  const attributes = names.map(name => source.getAttribute(name));
  const copyable = (attribute: GeometryAttribute) => attribute.constructor === BufferAttribute || attribute.array.byteLength <= COMPONENT_COPY_BYTES || (wide && "data" in attribute);
  if (!attributes.every(copyable) || (index && !copyable(index))) return source.clone();
  let bytes = index?.array.byteLength ?? 0;
  for (const attribute of attributes) bytes += attribute.array.byteLength;
  if (bytes <= COMPONENT_COPY_BYTES) return source.clone();
  const Geometry = source.constructor as new () => BufferGeometry & { instanceCount?: number };
  const geometry = new Geometry();
  const storage: GeometryCopyStorage = { interleavedBuffers: Object.create(null) };
  let complete = false;
  try {
    geometry.name = source.name;
    if (wide && "instanceCount" in source && typeof source.instanceCount === "number") geometry.instanceCount = source.instanceCount;
    geometry.userData = source.userData;
    geometry.morphTargetsRelative = source.morphTargetsRelative;
    if (index) {
      geometry.setIndex(yield* copyWorldComponentBufferAttribute(index));
      yield;
    }
    for (let at = 0; at < attributes.length; at += 1) {
      geometry.setAttribute(names[at]!, yield* copyWorldComponentAttribute(attributes[at]!, storage));
      yield;
    }
    for (let at = 0; at < source.groups.length; at += 1) {
      if (at > 0 && at % COMPONENT_PREVIEW_SLICE === 0) yield;
      const group = source.groups[at]!;
      geometry.addGroup(group.start, group.count, group.materialIndex);
    }
    geometry.setDrawRange(source.drawRange.start, source.drawRange.count);
    complete = true;
    return geometry;
  } finally {
    if (!complete) geometry.dispose();
  }
}

function* worldComponentAttributeBounds(attribute: GeometryAttribute): Generator<void, Box3, void> {
  const box = new Box3(), point = new Vector3();
  for (let index = 0; index < attribute.count; index += 1) {
    if (index > 0 && index % COMPONENT_PREVIEW_SLICE === 0) yield;
    box.expandByPoint(point.fromBufferAttribute(attribute, index));
  }
  return box;
}

function* worldComponentBounds(geometry: BufferGeometry): Generator<void, Box3, void> {
  if (geometry.boundingBox) return geometry.boundingBox;
  const box = yield* worldComponentAttributeBounds(geometry.getAttribute("position"));
  const point = new Vector3();
  for (const attribute of geometry.morphAttributes.position ?? []) {
    const morph = yield* worldComponentAttributeBounds(attribute);
    if (geometry.morphTargetsRelative) {
      box.expandByPoint(point.addVectors(box.min, morph.min));
      box.expandByPoint(point.addVectors(box.max, morph.max));
    } else {
      box.union(morph);
    }
  }
  return box;
}

function* worldComponentUploads(geometry: BufferGeometry, slots: readonly number[], wide: boolean, normalFaces: GeometryPreview["normalFaces"]): Generator<void, GeometryUploads, void> {
  const uploads: GeometryUploads = new Map();
  const position = geometry.getAttribute("position");
  const starts = wide ? geometry.getAttribute("instanceStart") : undefined;
  const ends = wide ? geometry.getAttribute("instanceEnd") : undefined;
  for (let slot = 0; slot < slots.length; slot += 1) {
    if (slot > 0 && slot % COMPONENT_PREVIEW_SLICE === 0) yield;
    const index = slots[slot]!;
    if (starts && ends) recordComponentUpload(uploads, index % 2 === 0 ? starts : ends, Math.floor(index / 2));
    else recordComponentUpload(uploads, position, index);
  }
  if (normalFaces) {
    const normals = geometry.getAttribute("normal");
    for (let index = 0; index < normals.count; index += 1) {
      if (index > 0 && index % COMPONENT_PREVIEW_SLICE === 0) yield;
      if (normalFaces.has(index)) recordComponentUpload(uploads, normals, index);
    }
  }
  return uploads;
}

function flushWorldComponentUploads(uploads: GeometryUploads): void {
  for (const [buffer, { ranges }] of uploads) {
    buffer.clearUpdateRanges();
    for (const { start, count } of ranges) buffer.addUpdateRange(start, count);
    buffer.needsUpdate = true;
  }
}

function* worldComponentNormalFaces(geometry: BufferGeometry, slots: readonly number[]): Generator<void, GeometryPreview["normalFaces"], void> {
  const normals = geometry.getAttribute("normal");
  if (!normals) return undefined;
  const changed = new Set<number>(), faces = new Map<number, number[]>();
  for (let slot = 0; slot < slots.length; slot += 1) {
    if (slot > 0 && slot % COMPONENT_PREVIEW_SLICE === 0) yield;
    changed.add(slots[slot]!);
  }
  const index = geometry.getIndex(), length = index?.count ?? normals.count;
  const vertex = (at: number) => index?.getX(at) ?? at;
  for (let at = 0; at + 2 < length; at += 3) {
    if (at > 0 && at % (COMPONENT_PREVIEW_SLICE * 3) === 0) yield;
    const a = vertex(at), b = vertex(at + 1), c = vertex(at + 2);
    if (changed.has(a) || changed.has(b) || changed.has(c)) {
      if (!faces.has(a)) faces.set(a, []);
      if (!faces.has(b)) faces.set(b, []);
      if (!faces.has(c)) faces.set(c, []);
    }
  }
  for (let at = 0; at + 2 < length; at += 3) {
    if (at > 0 && at % (COMPONENT_PREVIEW_SLICE * 3) === 0) yield;
    const a = vertex(at), b = vertex(at + 1), c = vertex(at + 2);
    faces.get(a)?.push(at);
    if (b !== a) faces.get(b)?.push(at);
    if (c !== a && c !== b) faces.get(c)?.push(at);
  }
  return faces;
}

/** 🪄️ Owns visible and detached geometry for one instance's absolute component transforms. */
export function createWorldComponentPreview(vertexIds: readonly number[]) {
  const selected = new Set<number>();
  let captured = 0;
  let live = new Map<GeometryNode, GeometryPreview>();
  let spare = new Map<GeometryNode, GeometryPreview>();
  let ready: { root: Group; world: Group["matrixWorld"] } | null = null;
  let generation = 0;
  let stagingCursor: Generator<void, boolean, void> | null = null;

  function* selectedSlots(ids: ArrayLike<number>): Generator<void, readonly number[], void> {
    const slots: number[] = [];
    for (let index = 0; index < ids.length; index += 1) {
      if (index > 0 && index % COMPONENT_PREVIEW_SLICE === 0) yield;
      if (selected.has(ids[index]!)) slots.push(index);
    }
    return slots;
  }

  function* write(root: Group, world: Group["matrixWorld"], delta: WorldGumballLivePreviewDelta | null, pivot: Triple, targets: Map<GeometryNode, GeometryPreview>, frame?: readonly [number, number, number, number]): Generator<void, boolean, void> {
    if (!delta && targets.size === 0 && live.size === 0) return true;
    if (delta) {
      const determinant = world.determinant();
      if (!Number.isFinite(determinant) || determinant === 0 || !world.elements.every(Number.isFinite) || !pivot.every(Number.isFinite)) return false;
    }
    const local = world.clone();
    const point = new Vector3(), pivotPoint = new Vector3().fromArray(pivot);
    const factors = new Vector3(), translation = new Vector3(), rotation = new Quaternion();
    const orientation = new Quaternion(), inverseOrientation = new Quaternion();
    const a = new Vector3(), b = new Vector3(), c = new Vector3(), normal = new Vector3();
    if (delta?.kind === "rotate") {
      rotation.set(delta.qx, delta.qy, delta.qz, delta.qw);
      const length = rotation.lengthSq();
      if (!Number.isFinite(length) || length === 0) return false;
      rotation.normalize();
    }
    if (delta?.kind === "scale") {
      if (![delta.sx, delta.sy, delta.sz].every(Number.isFinite)) return false;
      factors.set(delta.sx, delta.sy, delta.sz);
      if (frame) {
        orientation.fromArray(frame);
        const length = orientation.lengthSq();
        if (!Number.isFinite(length) || length === 0) return false;
        orientation.normalize();
        inverseOrientation.copy(orientation).invert();
      }
    }
    if (delta?.kind === "translate") {
      if (![delta.dx, delta.dy, delta.dz].every(Number.isFinite)) return false;
      translation.set(delta.dx, delta.dy, delta.dz);
    }
    while (captured < vertexIds.length) {
      selected.add(vertexIds[captured++]!);
      if (captured % COMPONENT_PREVIEW_SLICE === 0) yield;
    }
    const seen = new Set<GeometryNode>();
    const pending: Object3D[] = [root];
    let visited = 0;
    while (pending.length > 0) {
      const node = pending.pop()!;
      for (let child = node.children.length - 1; child >= 0; child -= 1) pending.push(node.children[child]!);
      if (++visited % COMPONENT_PREVIEW_SLICE === 0) yield;
      if (!hasGeometry(node)) continue;
      seen.add(node);
      const displayed = live.get(node);
      if (displayed && node.geometry !== displayed.preview) return false;
      const original = displayed && node.geometry === displayed.preview ? displayed.original : node.geometry;
      let copy = targets.get(node);
      if (copy && (copy.original !== original || !copy.sourceCurrent())) return false;
      if (!copy) {
        if (!delta && !displayed) continue;
        const wideSource = node.userData.worldComponentLineSource as BufferGeometry | undefined;
        const source = wideSource ?? original;
        const ids = vertexIdsByGeometry.get(source);
        if (!ids) continue;
        if (displayed && (displayed.source !== source || !displayed.sourceCurrent())) return false;
        const sourceCurrent = displayed?.sourceCurrent ?? worldComponentSourceCurrent(original, source);
        const slots = displayed?.slots ?? (yield* selectedSlots(ids));
        if (slots.length === 0) continue;
        yield;
        const wide = wideSource !== undefined;
        const normalFaces = displayed ? displayed.normalFaces : wide ? undefined : yield* worldComponentNormalFaces(original, slots);
        const bounds = displayed?.bounds ?? (yield* worldComponentBounds(source));
        yield;
        const preview = yield* copyWorldComponentGeometry(original);
        preview.boundingBox = bounds.clone();
        preview.boundingSphere = bounds.getBoundingSphere(new ThreeSphere());
        try {
          const uploads = yield* worldComponentUploads(preview, slots, wide, normalFaces);
          copy = { original, preview, source, sourceCurrent, world: node.matrixWorld.clone(), bounds, slots, wide, normalFaces, uploads };
          targets.set(node, copy);
        } finally {
          if (!copy) preview.dispose();
        }
      }
      node.updateWorldMatrix(true, false);
      const drawWorld = copy.world.copy(node.matrixWorld);
      if (delta) {
        const determinant = drawWorld.determinant();
        if (!Number.isFinite(determinant) || determinant === 0 || !drawWorld.elements.every(Number.isFinite)) return false;
        local.copy(drawWorld).invert();
      }
      const source = copy.source.getAttribute("position");
      const target = copy.preview.getAttribute("position");
      const starts = copy.wide ? copy.preview.getAttribute("instanceStart") : undefined;
      const ends = copy.wide ? copy.preview.getAttribute("instanceEnd") : undefined;
      copy.preview.boundingBox?.copy(copy.bounds);
      for (let slot = 0; slot < copy.slots.length; slot += 1) {
        if (slot > 0 && slot % COMPONENT_PREVIEW_SLICE === 0) yield;
        const index = copy.slots[slot]!;
        point.fromBufferAttribute(source, index);
        if (delta) {
          point.applyMatrix4(drawWorld);
          if (delta.kind === "translate") point.add(translation);
          if (delta.kind === "rotate") point.sub(pivotPoint).applyQuaternion(rotation).add(pivotPoint);
          if (delta.kind === "scale") point.sub(pivotPoint).applyQuaternion(inverseOrientation).multiply(factors).applyQuaternion(orientation).add(pivotPoint);
          point.applyMatrix4(local);
        }
        if (starts && ends) {
          const endpoint = index % 2 === 0 ? starts : ends, offset = Math.floor(index / 2);
          endpoint.setXYZ(offset, point.x, point.y, point.z);
          point.fromBufferAttribute(endpoint, offset);
        } else {
          target.setXYZ(index, point.x, point.y, point.z);
          point.fromBufferAttribute(target, index);
        }
        copy.preview.boundingBox?.expandByPoint(point);
      }
      if (copy.normalFaces) {
        const original = copy.original.getAttribute("normal"), normals = copy.preview.getAttribute("normal"), index = copy.preview.getIndex();
        const vertex = (at: number) => index?.getX(at) ?? at;
        let normalSteps = 0;
        for (const [id, faces] of copy.normalFaces) {
          if (++normalSteps % COMPONENT_PREVIEW_SLICE === 0) yield;
          if (!delta) { normals.setXYZ(id, original.getX(id), original.getY(id), original.getZ(id)); continue; }
          normal.set(0, 0, 0);
          for (const at of faces) {
            if (++normalSteps % COMPONENT_PREVIEW_SLICE === 0) yield;
            a.fromBufferAttribute(target, vertex(at)); b.fromBufferAttribute(target, vertex(at + 1)); c.fromBufferAttribute(target, vertex(at + 2));
            normal.add(c.sub(b).cross(a.sub(b)));
          }
          normal.normalize();
          normals.setXYZ(id, normal.x, normal.y, normal.z);
        }
      }
      flushWorldComponentUploads(copy.uploads);
      if (copy.preview.boundingBox && copy.preview.boundingSphere) {
        copy.preview.boundingBox.getBoundingSphere(copy.preview.boundingSphere);
        copy.preview.boundingSphere.radius += Math.max(1, copy.preview.boundingSphere.radius) * 1e-12;
      }
    }
    for (const node of targets.keys()) if (!seen.has(node)) return false;
    return !delta || targets.size > 0;
  }

  function* stage(root: Group, delta: WorldGumballLivePreviewDelta | null, pivot: Triple, frame?: readonly [number, number, number, number]): Generator<void, boolean, void> {
    const ownGeneration = ++generation;
    ready = null;
    root.updateWorldMatrix(true, false);
    const world = root.matrixWorld.clone();
    stagingCursor?.return(false);
    const cursor = write(root, world, delta, pivot, spare, frame);
    stagingCursor = cursor;
    try {
      let next = cursor.next();
      while (!next.done) {
        yield;
        if (ownGeneration !== generation) return false;
        next = cursor.next();
      }
      if (next.value) ready = { root, world };
      return next.value;
    } finally {
      if (stagingCursor === cursor) stagingCursor = null;
      cursor.return(false);
    }
  }

  function canPresent(): boolean {
    if (!ready) return false;
    ready.root.updateWorldMatrix(true, false);
    if (!ready.world.equals(ready.root.matrixWorld)) return false;
    for (const [node, copy] of spare) {
      let parent: Object3D | null = node;
      while (parent && parent !== ready.root) parent = parent.parent;
      const source = node.userData.worldComponentLineSource ?? copy.original;
      if (!parent || source !== copy.source || node.geometry !== (live.get(node)?.preview ?? copy.original) || !copy.sourceCurrent()) return false;
      node.updateWorldMatrix(true, false);
      if (!copy.world.equals(node.matrixWorld)) return false;
    }
    for (const node of live.keys()) if (!spare.has(node)) return false;
    return true;
  }

  return {
    stage,
    canPresent,
    present(): void {
      if (!canPresent()) return;
      for (const [node, copy] of spare) node.geometry = copy.preview;
      [live, spare] = [spare, live];
      ready = null;
    },
    dispose(): void {
      generation += 1;
      ready = null;
      stagingCursor?.return(false);
      stagingCursor = null;
      for (const targets of [live, spare]) {
        for (const [node, copy] of targets) restoreGeometry(node, copy);
        targets.clear();
      }
    },
  };
}

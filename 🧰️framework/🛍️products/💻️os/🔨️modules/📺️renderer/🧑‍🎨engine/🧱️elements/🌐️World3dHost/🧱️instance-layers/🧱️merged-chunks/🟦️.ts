/** 🧱️ Merged drawing of many distinct meshes: elements baked in world space into chunks, one draw and one outline draw per chunk, with a range per element so that an edit, a tint or a hidden element touches that range only.
 *
 * 🧩️ Chunks share a material and render state and are filled in spatial order, so the renderer's frustum test drops whole chunks. Elements too small to see are left out of the draw through the chunk's box tree; picking walks the same tree.
 * @see https://threejs.org/docs/#api/en/core/BufferAttribute.addUpdateRange
 */
import { BufferAttribute, BufferGeometry, DoubleSide, LineBasicMaterial, LineSegments, Mesh, MeshStandardMaterial, Vector3, Box3, Group, Matrix4 } from "@semio-tech/ui-react";
import { type MeshStyleKind, type MeshStylePalette } from "../../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { type MeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldFaceOrientationMaterialV1 } from "../../🎨️mesh-render/🧭️face-orientation/🟦️.ts";
import { WORLD_SOLID_MESH_USER_DATA } from "../../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { applyWorldSurfaceTint, WORLD_BLENDED_GROUP, WORLD_SURFACE_DEPTH_OFFSET, worldInstanceTintV1, worldSurfaceCopy } from "../../🎨️mesh-render/🪟️surface-look/🟦️.ts";
import { worldShadingOpacityV1 } from "../../🔭️scene-schema/🟦️.ts";
import { buildWorldBoxTree, queryWorldBoxTreeRay, queryWorldBoxTreeSmall, type WorldBoxTreeNode, type WorldPixelScale } from "../🌳️box-tree/🟦️.ts";
import { WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET, writeWorldInstanceMatrix } from "../🧩️instance-batches/🟦️.ts";

//#region 🔖️World3dHost
/** 📦️ Vertices one chunk holds; it bounds what an upload, a tree rebuild or a pick of one chunk can cost. */
export const WORLD_MERGED_CHUNK_VERTICES = 65_536;
/** 🔬️ A part whose longest edge covers fewer pixels than this is left out of the draw. */
export const WORLD_MERGED_MINIMUM_PIXELS = 1.5;
const RESERVE = 1.25;
const CLOCK_STRIDE = 16;
const SECTION_TOLERANCE = 1e-6;

export type WorldMergedElement = {
  readonly id: string;
  readonly position: readonly number[];
  readonly rotation?: readonly number[];
  readonly scale: readonly number[];
  readonly visuals: MeshVisuals;
  readonly disabled: boolean;
  readonly flatShading: boolean;
  readonly tint?: string;
};

export type WorldMergedLook = {
  readonly palette: MeshStylePalette;
  readonly shading?: string;
  readonly showEdges: boolean;
  readonly kindOf: (id: string) => MeshStyleKind;
};

/** 🧮️ Bytes written into each kind of buffer since the set was made. */
export type WorldMergedStats = { geometry: number; tint: number; index: number; edge: number };

export type WorldMergedProgress = { readonly drawn: number; readonly total: number; readonly outlined: number; readonly outlinable: number };

type Part = {
  readonly key: string;
  readonly material: MeshStandardMaterial | null;
  readonly blended: boolean;
  readonly vertexColors: boolean;
  readonly vertices: Uint32Array;
  readonly corners: Uint32Array;
  readonly triangles: Uint32Array;
};

type Slot = {
  record: Record_ | null;
  part: Part;
  readonly chunk: Chunk;
  readonly at: number;
  readonly vStart: number;
  readonly vReserve: number;
  readonly iReserve: number;
  pending: boolean;
  indices: Uint32Array | null;
  triangles: Uint32Array | null;
  vCount: number;
  kind: MeshStyleKind | null;
  dirty: boolean;
  drawOffset: number;
  drawCount: number;
  eStart: number;
  eReserve: number;
  eCount: number;
  eWritten: boolean;
  lineOffset: number;
  lineCount: number;
};

type Record_ = { element: WorldMergedElement; readonly transform: number[]; slots: Slot[]; suppressed: boolean; unoutlined: boolean };

type WorldChunkMaterial = MeshStandardMaterial | ReturnType<typeof worldFaceOrientationMaterialV1>;

type Chunk = {
  readonly key: string;
  readonly sample: Part;
  readonly disabled: boolean;
  readonly flatShading: boolean;
  readonly slots: Slot[];
  readonly vCapacity: number;
  readonly iCapacity: number;
  vUsed: number;
  iUsed: number;
  dead: number;
  readonly boxes: number[];
  readonly geometry: BufferGeometry;
  readonly mesh: Mesh<BufferGeometry, WorldChunkMaterial>;
  lines: LineSegments | null;
  eUsed: number;
  tree: WorldBoxTreeNode | null | undefined;
  dropped: Set<number>;
  dirtyFrom: number;
};

const PARTS = new WeakMap<MeshVisuals, readonly Part[]>();

function materialKey(material: MeshStandardMaterial): string {
  return [material.color.getHexString(), material.emissive.getHexString(), material.metalness, material.roughness, material.opacity, material.transparent, material.alphaTest, material.side].join(",");
}

/** ✂️ Splits one mesh by material and render state, each part with its own vertex list and the source triangle of every triangle. */
export function worldMergedParts(visuals: MeshVisuals): readonly Part[] {
  const cached = PARTS.get(visuals);
  if (cached) return cached;
  const geometry = visuals.geometry!;
  const index = geometry.index;
  const corners = index?.count ?? geometry.getAttribute("position").count;
  const vertexColors = geometry.hasAttribute("color");
  const groups = geometry.groups.length > 0 ? geometry.groups : [{ start: 0, count: corners, materialIndex: 0 }];
  const found = new Map<string, { material: MeshStandardMaterial | null; blended: boolean; local: Map<number, number>; corners: number[]; triangles: number[] }>();
  for (const group of groups) {
    const source = visuals.appearance?.materials[group.materialIndex ?? 0];
    const material = source instanceof MeshStandardMaterial ? source : null;
    const blended = material ? material.transparent : geometry.userData.world3dBlended === true && group.materialIndex === WORLD_BLENDED_GROUP;
    const key = material ? `surface:${vertexColors}:${materialKey(material)}` : `plain:${vertexColors}:${blended}`;
    let entry = found.get(key);
    if (!entry) found.set(key, entry = { material, blended, local: new Map(), corners: [], triangles: [] });
    for (let corner = group.start; corner < group.start + group.count; corner += 1) {
      const vertex = index ? index.getX(corner) : corner;
      let local = entry.local.get(vertex);
      if (local === undefined) entry.local.set(vertex, local = entry.local.size);
      entry.corners.push(local);
      if (corner % 3 === 0) entry.triangles.push(corner / 3);
    }
  }
  const parts = [...found].map(([key, entry]): Part => ({ key, material: entry.material, blended: entry.blended, vertexColors, vertices: Uint32Array.from(entry.local.keys()), corners: Uint32Array.from(entry.corners), triangles: Uint32Array.from(entry.triangles) }));
  PARTS.set(visuals, parts);
  return parts;
}

function transformOf(element: WorldMergedElement): number[] {
  const rotation = element.rotation ?? [0, 0, 0, 1];
  return [element.position[0] ?? 0, element.position[1] ?? 0, element.position[2] ?? 0, rotation[0] ?? 0, rotation[1] ?? 0, rotation[2] ?? 0, rotation[3] ?? 1, element.scale[0] ?? 1, element.scale[1] ?? 1, element.scale[2] ?? 1];
}

const MATRIX = new Float32Array(16);
const LOCAL_BOX = new Box3();
const PLACEMENT = new Matrix4();

function placement(element: WorldMergedElement): Matrix4 {
  writeWorldInstanceMatrix(MATRIX, 0, element.position, element.rotation, element.scale);
  return PLACEMENT.fromArray(MATRIX);
}

function worldBox(element: WorldMergedElement): number[] {
  const geometry = element.visuals.geometry!;
  if (!geometry.boundingBox) geometry.computeBoundingBox();
  LOCAL_BOX.copy(geometry.boundingBox!).applyMatrix4(placement(element));
  return [LOCAL_BOX.min.x, LOCAL_BOX.min.y, LOCAL_BOX.min.z, LOCAL_BOX.max.x, LOCAL_BOX.max.y, LOCAL_BOX.max.z];
}

/** 🧭️ The Morton code of a point in a box, ten bits per axis: neighbours in code are neighbours in space. */
function mortonCode(point: readonly number[], box: readonly number[]): number {
  let code = 0;
  const cell = [0, 1, 2].map((axis) => Math.min(1023, Math.floor(((point[axis]! - box[axis]!) / Math.max(box[axis + 3]! - box[axis]!, 1e-9)) * 1023)));
  for (let bit = 9; bit >= 0; bit -= 1) for (let axis = 0; axis < 3; axis += 1) code = code * 2 + ((cell[axis]! >> bit) & 1);
  return code;
}

const reserved = (count: number, step: number): number => Math.ceil((count * RESERVE) / step) * step;

function touch(attribute: BufferAttribute, start: number, count: number): number {
  if (count <= 0) return 0;
  attribute.addUpdateRange(start, count);
  attribute.needsUpdate = true;
  return count * attribute.array.BYTES_PER_ELEMENT;
}

/** 🧱️ One pane's merged chunks. `sync` states what should be drawn, `fill` writes it in slices, everything else repaints, hides or picks. */
export class WorldMergedChunks {
  readonly root = new Group();
  readonly stats: WorldMergedStats = { geometry: 0, tint: 0, index: 0, edge: 0 };
  private readonly records = new Map<string, Record_>();
  private chunks: Chunk[] = [];
  private queue: Slot[] = [];
  private cursor = 0;
  private outlineVertices = 0;
  private look: WorldMergedLook | null = null;
  private lineMaterial = new LineBasicMaterial();

  /** 🧩️ The chunks in draw order. */
  get meshes(): readonly Mesh[] {
    return this.chunks.map((chunk) => chunk.mesh);
  }

  get outlines(): readonly LineSegments[] {
    return this.chunks.flatMap((chunk) => (chunk.lines ? [chunk.lines] : []));
  }

  get pending(): boolean {
    return this.cursor < this.queue.length;
  }

  get progress(): WorldMergedProgress {
    let drawn = 0, skipped = 0;
    for (const record of this.records.values()) {
      if (record.slots.every((slot) => !slot.pending)) drawn += 1;
      if (record.unoutlined) skipped += 1;
    }
    const outlinable = this.look?.showEdges ? this.records.size : 0;
    return { drawn, total: this.records.size, outlinable, outlined: outlinable - skipped };
  }

  setLook(look: WorldMergedLook): void {
    const before = this.look;
    this.look = look;
    this.lineMaterial.color.set(look.palette.neutral.lineColor);
    if (!before) return;
    if (before.palette !== look.palette || before.shading !== look.shading) {
      for (const chunk of this.chunks) {
        chunk.mesh.material.dispose();
        chunk.mesh.material = this.material(chunk);
        this.shade(chunk);
        for (const slot of chunk.slots) slot.kind = null;
      }
      this.paint();
    }
    for (const chunk of this.chunks) if (chunk.lines) chunk.lines.visible = look.showEdges;
    if (look.showEdges && !before.showEdges) this.requeue();
  }

  /** 🗺️ Takes the whole set of merged elements and replaces whatever was still waiting to be written. */
  sync(elements: readonly WorldMergedElement[], suppressed: ReadonlySet<string>): void {
    const seen = new Set<string>();
    const fresh: Record_[] = [];
    for (const element of elements) {
      seen.add(element.id);
      const transform = transformOf(element);
      let record = this.records.get(element.id);
      if (!record) {
        this.records.set(element.id, record = { element, transform, slots: [], suppressed: suppressed.has(element.id), unoutlined: false });
        fresh.push(record);
        continue;
      }
      const hidden = suppressed.has(element.id);
      if (record.suppressed !== hidden) {
        record.suppressed = hidden;
        for (const slot of record.slots) this.dirty(slot);
      }
      const previous = record.element;
      record.element = element;
      if (previous.tint !== element.tint) for (const slot of record.slots) slot.kind = null;
      if (previous.visuals === element.visuals && previous.disabled === element.disabled && previous.flatShading === element.flatShading && transform.every((value, at) => value === record.transform[at])) continue;
      record.transform.splice(0, transform.length, ...transform);
      if (!this.refit(record, previous)) {
        this.release(record);
        fresh.push(record);
      }
    }
    for (const [id, record] of this.records) {
      if (seen.has(id)) continue;
      this.release(record);
      this.records.delete(id);
    }
    this.compact(fresh);
    this.place(fresh);
    this.requeue();
    this.compose();
  }

  /** ⏳️ Writes waiting elements until the deadline, always at least one stride; `true` while elements remain. */
  fill(deadline: number, now: () => number = () => performance.now()): boolean {
    let written = 0;
    while (this.cursor < this.queue.length) {
      const slot = this.queue[this.cursor]!;
      this.cursor += 1;
      this.write(slot);
      written += 1;
      if (written % CLOCK_STRIDE === 0 && now() >= deadline) break;
    }
    this.compose();
    return this.pending;
  }

  /** 🎯️ Writes the tint of the named elements, or of all, where their style changed. */
  paint(ids?: Iterable<string>): void {
    if (ids === undefined) {
      for (const record of this.records.values()) for (const slot of record.slots) this.tint(slot);
      return;
    }
    for (const id of ids) for (const slot of this.records.get(id)?.slots ?? []) this.tint(slot);
  }

  /** 🔬️ Leaves out what is too small to see from `camera` in a viewport `height` pixels high, never the elements in `keep`; `true` when the draw changed. */
  cull(camera: { readonly isPerspectiveCamera?: boolean; readonly fov?: number; readonly zoom: number; readonly top?: number; readonly bottom?: number; readonly near: number; readonly position: Vector3 }, height: number, keep: ReadonlySet<string>): boolean {
    let changed = false;
    const perspective = camera.isPerspectiveCamera === true;
    const factor = perspective ? (height * camera.zoom) / (2 * Math.tan(((camera.fov ?? 50) * Math.PI) / 360)) : (height * camera.zoom) / ((camera.top ?? 1) - (camera.bottom ?? -1));
    const eye = [camera.position.x, camera.position.y, camera.position.z];
    const scale: WorldPixelScale = (box, at) => {
      if (!perspective) return [factor, factor];
      let near = 0, far = 0;
      for (let axis = 0; axis < 3; axis += 1) {
        const low = box[at + axis]! - eye[axis]!, high = eye[axis]! - box[at + axis + 3]!;
        near += Math.max(low, high, 0) ** 2;
        far += Math.max(Math.abs(low), Math.abs(high)) ** 2;
      }
      return [factor / Math.max(Math.sqrt(near), camera.near), factor / Math.max(Math.sqrt(far), camera.near)];
    };
    for (const chunk of this.chunks) {
      const dropped = new Set<number>();
      queryWorldBoxTreeSmall(this.tree(chunk), chunk.boxes, scale, WORLD_MERGED_MINIMUM_PIXELS, (at) => {
        const record = chunk.slots[at]?.record;
        if (record && !keep.has(record.element.id)) dropped.add(at);
      });
      const toggled = [...dropped].filter((at) => !chunk.dropped.has(at)).concat([...chunk.dropped].filter((at) => !dropped.has(at)));
      if (toggled.length === 0) continue;
      chunk.dropped = dropped;
      chunk.dirtyFrom = Math.min(chunk.dirtyFrom, ...toggled);
      changed = true;
    }
    this.compose();
    return changed;
  }

  /** 🪪️ The element a hit on a chunk names through its `instanceId`. */
  elementAt(mesh: unknown, at: number | undefined): string | null {
    const chunk = this.chunks.find((entry) => entry.mesh === mesh);
    return at === undefined ? null : chunk?.slots[at]?.record?.element.id ?? null;
  }

  /** 🔦️ World-space outline segments of the named elements, within the outline budget. */
  outlinePositions(ids: Iterable<string>): Float32Array {
    const spans: Float32Array[] = [];
    let length = 0;
    for (const id of ids) {
      const record = this.records.get(id);
      for (const slot of record && !record.suppressed ? record.slots : []) {
        if (!slot.eWritten || slot.eCount === 0 || length + slot.eCount * 3 > WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET * 3) continue;
        const positions = slot.chunk.lines!.geometry.getAttribute("position").array as Float32Array;
        spans.push(positions.subarray(slot.eStart * 3, (slot.eStart + slot.eCount) * 3));
        length += slot.eCount * 3;
      }
    }
    const merged = new Float32Array(length);
    let at = 0;
    for (const span of spans) {
      merged.set(span, at);
      at += span.length;
    }
    return merged;
  }

  dispose(): void {
    for (const chunk of this.chunks) this.retire(chunk);
    this.chunks = [];
    this.records.clear();
    this.queue = [];
    this.cursor = 0;
    this.outlineVertices = 0;
    this.lineMaterial.dispose();
    this.look = null;
  }

  private requeue(): void {
    const outlines = this.look?.showEdges === true;
    this.queue = [];
    this.cursor = 0;
    for (const chunk of this.chunks) for (const slot of chunk.slots) if (slot.record && (slot.pending || (outlines && !slot.eWritten))) this.queue.push(slot);
  }

  private dirty(slot: Slot): void {
    slot.dirty = true;
    slot.chunk.dirtyFrom = Math.min(slot.chunk.dirtyFrom, slot.at);
  }

  /** 🔁️ Keeps an edited element in its ranges when the new mesh has the same materials and fits. */
  private refit(record: Record_, previous: WorldMergedElement): boolean {
    const element = record.element;
    if (previous.disabled !== element.disabled || previous.flatShading !== element.flatShading) return false;
    const parts = worldMergedParts(element.visuals);
    if (parts.length !== record.slots.length || !parts.every((part, at) => part.key === record.slots[at]!.part.key && part.vertices.length <= record.slots[at]!.vReserve && part.corners.length <= record.slots[at]!.iReserve)) return false;
    const box = worldBox(element);
    record.slots.forEach((slot, at) => {
      slot.part = parts[at]!;
      slot.pending = true;
      slot.eWritten = false;
      slot.chunk.boxes.splice(slot.at * 6, 6, ...box);
      slot.chunk.tree = undefined;
      this.bound(slot.chunk);
    });
    return true;
  }

  private release(record: Record_): void {
    for (const slot of record.slots) {
      slot.record = null;
      slot.pending = false;
      slot.chunk.dead += slot.vReserve;
      slot.chunk.boxes.splice(slot.at * 6, 6, 0, 0, 0, -1, -1, -1);
      slot.chunk.tree = undefined;
      this.dirty(slot);
    }
    record.slots = [];
    record.unoutlined = false;
  }

  /** 🧹️ Retires chunks that are empty or mostly holes; their living elements are placed again. */
  private compact(fresh: Record_[]): void {
    const kept: Chunk[] = [];
    for (const chunk of this.chunks) {
      if (chunk.dead * 2 <= chunk.vCapacity && chunk.slots.some((slot) => slot.record)) {
        kept.push(chunk);
        continue;
      }
      for (const record of new Set(chunk.slots.flatMap((slot) => (slot.record ? [slot.record] : [])))) {
        this.release(record);
        fresh.push(record);
      }
      this.retire(chunk);
    }
    this.chunks = kept;
  }

  private retire(chunk: Chunk): void {
    this.root.remove(chunk.mesh);
    chunk.geometry.dispose();
    chunk.mesh.material.dispose();
    if (!chunk.lines) return;
    this.root.remove(chunk.lines);
    chunk.lines.geometry.dispose();
    this.outlineVertices -= chunk.eUsed;
  }

  /** 🗺️ Gives each new element a range: at the end of a chunk of its state with room, else in new chunks cut from the spatial order. */
  private place(fresh: readonly Record_[]): void {
    if (fresh.length === 0) return;
    const boxes = new Map(fresh.map((record) => [record, worldBox(record.element)]));
    const all = [...boxes.values()].reduce((sum, box) => [0, 1, 2, 3, 4, 5].map((at) => (at < 3 ? Math.min(sum[at]!, box[at]!) : Math.max(sum[at]!, box[at]!))), [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity]);
    const codes = new Map(fresh.map((record) => [record, mortonCode([0, 1, 2].map((axis) => (boxes.get(record)![axis]! + boxes.get(record)![axis + 3]!) / 2), all)]));
    const groups = new Map<string, { record: Record_; part: Part; order: number }[]>();
    fresh.forEach((record) => {
      worldMergedParts(record.element.visuals).forEach((part, order) => {
        const key = `${record.element.disabled ? 1 : 0}${record.element.flatShading ? 1 : 0}:${part.key}`;
        let group = groups.get(key);
        if (!group) groups.set(key, group = []);
        group.push({ record, part, order });
      });
    });
    const touched = new Set<Chunk>();
    for (const [key, group] of groups) {
      group.sort((a, b) => codes.get(a.record)! - codes.get(b.record)!);
      const open = this.chunks.filter((chunk) => chunk.key === key);
      let rest = 0;
      for (const chunk of open) {
        for (; rest < group.length; rest += 1) {
          const { part } = group[rest]!;
          if (chunk.vUsed + reserved(part.vertices.length, 4) > chunk.vCapacity || chunk.iUsed + reserved(part.corners.length, 3) > chunk.iCapacity) break;
          this.append(chunk, group[rest]!, boxes.get(group[rest]!.record)!);
          touched.add(chunk);
        }
      }
      while (rest < group.length) {
        let end = rest, vertices = 0, corners = 0;
        for (; end < group.length; end += 1) {
          const { part } = group[end]!;
          if (end > rest && vertices + reserved(part.vertices.length, 4) > WORLD_MERGED_CHUNK_VERTICES) break;
          vertices += reserved(part.vertices.length, 4);
          corners += reserved(part.corners.length, 3);
        }
        const spare = Math.max(0, Math.min(WORLD_MERGED_CHUNK_VERTICES - vertices, Math.max(256, vertices >> 4)));
        const chunk = this.chunk(key, group[rest]!.part, group[rest]!.record.element, vertices + spare, corners + Math.ceil((spare * corners) / Math.max(vertices, 1) / 3) * 3);
        for (; rest < end; rest += 1) this.append(chunk, group[rest]!, boxes.get(group[rest]!.record)!);
        touched.add(chunk);
      }
    }
    for (const chunk of touched) this.bound(chunk);
  }

  private append(chunk: Chunk, entry: { readonly record: Record_; readonly part: Part; readonly order: number }, box: readonly number[]): void {
    const vReserve = reserved(entry.part.vertices.length, 4), iReserve = reserved(entry.part.corners.length, 3);
    const slot: Slot = { record: entry.record, part: entry.part, chunk, at: chunk.slots.length, vStart: chunk.vUsed, vReserve, iReserve, pending: true, indices: null, triangles: null, vCount: 0, kind: null, dirty: false, drawOffset: 0, drawCount: 0, eStart: 0, eReserve: 0, eCount: 0, eWritten: false, lineOffset: 0, lineCount: 0 };
    chunk.vUsed += vReserve;
    chunk.iUsed += iReserve;
    chunk.slots.push(slot);
    chunk.boxes.push(...box);
    chunk.tree = undefined;
    entry.record.slots[entry.order] = slot;
    this.dirty(slot);
  }

  private chunk(key: string, sample: Part, element: WorldMergedElement, vCapacity: number, iCapacity: number): Chunk {
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(new Float32Array(vCapacity * 3), 3));
    geometry.setAttribute("normal", new BufferAttribute(new Float32Array(vCapacity * 3), 3));
    if (sample.vertexColors) geometry.setAttribute("color", new BufferAttribute(new Float32Array(vCapacity * 4), 4));
    geometry.setAttribute("world3dTint", new BufferAttribute(new Float32Array(vCapacity * 4), 4));
    geometry.setIndex(new BufferAttribute(new Uint32Array(iCapacity), 1));
    geometry.setDrawRange(0, 0);
    geometry.boundingBox = new Box3();
    geometry.computeBoundingSphere();
    const mesh = new Mesh<BufferGeometry, WorldChunkMaterial>(geometry);
    const chunk: Chunk = { key, sample, disabled: element.disabled, flatShading: element.flatShading, slots: [], vCapacity, iCapacity, vUsed: 0, iUsed: 0, dead: 0, boxes: [], geometry, mesh, lines: null, eUsed: 0, tree: undefined, dropped: new Set(), dirtyFrom: Infinity };
    mesh.material = this.material(chunk);
    mesh.userData = { ...WORLD_SOLID_MESH_USER_DATA };
    mesh.receiveShadow = true;
    this.shade(chunk);
    mesh.raycast = (raycaster, intersects) => this.raycast(chunk, raycaster, intersects);
    this.chunks.push(chunk);
    this.root.add(mesh);
    return chunk;
  }

  private shade(chunk: Chunk): void {
    chunk.mesh.castShadow = worldShadingOpacityV1(this.look?.shading) === 1 && !chunk.sample.blended;
  }

  private material(chunk: Chunk): WorldChunkMaterial {
    const look = this.look!;
    if (look.shading === "orientation") return worldFaceOrientationMaterialV1();
    const factor = worldShadingOpacityV1(look.shading);
    const { material: authored, blended, vertexColors } = chunk.sample;
    if (authored && factor === 1 && !chunk.disabled) return applyWorldSurfaceTint(worldSurfaceCopy(authored), "instance");
    const opacity = (chunk.disabled ? look.palette.disabled.opacity : 1) * factor;
    const material = new MeshStandardMaterial({ ...WORLD_SURFACE_DEPTH_OFFSET, vertexColors, side: DoubleSide, flatShading: chunk.flatShading, metalness: 0, roughness: 1, transparent: blended || opacity < 1, opacity, depthWrite: !blended && factor === 1 });
    material.color.set(vertexColors ? "#ffffff" : look.palette[chunk.disabled ? "disabled" : "neutral"].meshColor);
    return applyWorldSurfaceTint(material, "instance");
  }

  private bound(chunk: Chunk): void {
    const box = chunk.geometry.boundingBox!.makeEmpty();
    for (let at = 0; at < chunk.boxes.length; at += 6) {
      if (chunk.boxes[at + 3]! < chunk.boxes[at]!) continue;
      box.min.set(Math.min(box.min.x, chunk.boxes[at]!), Math.min(box.min.y, chunk.boxes[at + 1]!), Math.min(box.min.z, chunk.boxes[at + 2]!));
      box.max.set(Math.max(box.max.x, chunk.boxes[at + 3]!), Math.max(box.max.y, chunk.boxes[at + 4]!), Math.max(box.max.z, chunk.boxes[at + 5]!));
    }
    box.getBoundingSphere(chunk.geometry.boundingSphere!);
    if (!chunk.lines) return;
    chunk.lines.geometry.boundingBox = box;
    chunk.lines.geometry.boundingSphere = chunk.geometry.boundingSphere;
  }

  private write(slot: Slot): void {
    const record = slot.record;
    if (!record) return;
    if (slot.pending) this.writeSurface(slot, record);
    if (this.look!.showEdges && !slot.eWritten && record.slots[0] === slot) this.writeOutline(slot, record);
    if (this.look!.showEdges && record.slots[0] !== slot) slot.eWritten = true;
  }

  private writeSurface(slot: Slot, record: Record_): void {
    const { part, chunk, vStart } = slot;
    const source = record.element.visuals.geometry!;
    const matrix = placement(record.element).elements;
    const [sx, sy, sz] = [record.transform[7]!, record.transform[8]!, record.transform[9]!];
    const inverse = [1 / (sx * sx || 1), 1 / (sy * sy || 1), 1 / (sz * sz || 1)];
    const from = source.getAttribute("position").array as Float32Array;
    const fromNormal = source.getAttribute("normal").array as Float32Array;
    const fromColor = part.vertexColors ? source.getAttribute("color") : null;
    const position = chunk.geometry.getAttribute("position") as BufferAttribute;
    const normal = chunk.geometry.getAttribute("normal") as BufferAttribute;
    const color = chunk.geometry.getAttribute("color") as BufferAttribute | undefined;
    const positions = position.array as Float32Array, normals = normal.array as Float32Array;
    for (let at = 0; at < part.vertices.length; at += 1) {
      const vertex = part.vertices[at]!, to = (vStart + at) * 3;
      const x = from[vertex * 3]!, y = from[vertex * 3 + 1]!, z = from[vertex * 3 + 2]!;
      const nx = fromNormal[vertex * 3]! * inverse[0]!, ny = fromNormal[vertex * 3 + 1]! * inverse[1]!, nz = fromNormal[vertex * 3 + 2]! * inverse[2]!;
      let length = 0;
      for (let row = 0; row < 3; row += 1) {
        positions[to + row] = matrix[row]! * x + matrix[4 + row]! * y + matrix[8 + row]! * z + matrix[12 + row]!;
        const turned = matrix[row]! * nx + matrix[4 + row]! * ny + matrix[8 + row]! * nz;
        normals[to + row] = turned;
        length += turned * turned;
      }
      length = Math.sqrt(length) || 1;
      for (let row = 0; row < 3; row += 1) normals[to + row]! /= length;
      if (color && fromColor) color.array.set([fromColor.getX(vertex), fromColor.getY(vertex), fromColor.getZ(vertex), fromColor.getW(vertex)], (vStart + at) * 4);
    }
    const count = part.vertices.length;
    this.stats.geometry += touch(position, vStart * 3, count * 3) + touch(normal, vStart * 3, count * 3) + (color ? touch(color, vStart * 4, count * 4) : 0);
    const mirrored = sx * sy * sz < 0;
    const indices = new Uint32Array(part.corners.length);
    for (let at = 0; at < indices.length; at += 1) {
      const corner = mirrored && at % 3 !== 0 ? at + (at % 3 === 1 ? 1 : -1) : at;
      indices[at] = vStart + part.corners[corner]!;
    }
    const same = slot.indices !== null && slot.indices.length === indices.length && slot.indices.every((value, at) => value === indices[at]);
    slot.indices = indices;
    slot.triangles = part.triangles;
    slot.vCount = count;
    slot.pending = false;
    slot.kind = null;
    this.tint(slot);
    if (!same) this.dirty(slot);
  }

  private writeOutline(slot: Slot, record: Record_): void {
    const visuals = record.element.visuals;
    const source = (visuals.edge ?? visuals.border)?.getAttribute("position").array as Float32Array | undefined;
    const count = source ? source.length / 3 : 0;
    const chunk = slot.chunk;
    const fits = count <= slot.eReserve;
    record.unoutlined = !fits && this.outlineVertices + reserved(count, 2) > WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET;
    slot.eWritten = true;
    if (record.unoutlined || count === 0) {
      if (slot.eCount > 0) this.dirty(slot);
      slot.eCount = 0;
      return;
    }
    if (!fits) {
      slot.eStart = chunk.eUsed;
      slot.eReserve = reserved(count, 2);
      chunk.eUsed += slot.eReserve;
      this.outlineVertices += slot.eReserve;
      this.grow(chunk);
      this.dirty(slot);
    } else if (slot.eCount !== count) this.dirty(slot);
    slot.eCount = count;
    const position = chunk.lines!.geometry.getAttribute("position") as BufferAttribute;
    const positions = position.array as Float32Array;
    const matrix = placement(record.element).elements;
    for (let at = 0; at < count; at += 1) {
      const x = source![at * 3]!, y = source![at * 3 + 1]!, z = source![at * 3 + 2]!;
      for (let row = 0; row < 3; row += 1) positions[(slot.eStart + at) * 3 + row] = matrix[row]! * x + matrix[4 + row]! * y + matrix[8 + row]! * z + matrix[12 + row]!;
    }
    this.stats.edge += touch(position, slot.eStart * 3, count * 3);
  }

  /** 🪜️ Makes room for a chunk's outline; a larger buffer replaces the old one on the graphics card. */
  private grow(chunk: Chunk): void {
    const held = chunk.lines?.geometry.getAttribute("position") as BufferAttribute | undefined;
    if (held && held.count >= chunk.eUsed) return;
    const capacity = Math.max(chunk.eUsed, (held?.count ?? chunk.vCapacity) * 2);
    const positions = new Float32Array(capacity * 3);
    const index = new Uint32Array(capacity);
    if (held) positions.set(held.array as Float32Array);
    if (!chunk.lines) {
      chunk.lines = new LineSegments(new BufferGeometry(), this.lineMaterial);
      chunk.lines.renderOrder = 2;
      chunk.lines.raycast = () => {};
      this.root.add(chunk.lines);
    } else chunk.lines.geometry.dispose();
    chunk.lines.geometry.setAttribute("position", new BufferAttribute(positions, 3));
    chunk.lines.geometry.setIndex(new BufferAttribute(index, 1));
    chunk.lines.geometry.setDrawRange(0, 0);
    chunk.lines.geometry.boundingBox = chunk.geometry.boundingBox;
    chunk.lines.geometry.boundingSphere = chunk.geometry.boundingSphere;
    for (const slot of chunk.slots) slot.lineCount = 0;
    chunk.dirtyFrom = 0;
  }

  private tint(slot: Slot): void {
    const record = slot.record;
    if (!record || slot.vCount === 0) return;
    const kind = this.look!.kindOf(record.element.id);
    if (kind === slot.kind) return;
    slot.kind = kind;
    const attribute = slot.chunk.geometry.getAttribute("world3dTint") as BufferAttribute;
    const value = worldInstanceTintV1(kind, this.look!.palette, record.element.visuals.geometry!.userData.world3dHeatmap === true, record.element.tint, Boolean(record.element.visuals.appearance));
    for (let at = slot.vStart; at < slot.vStart + slot.vCount; at += 1) attribute.array.set(value, at * 4);
    this.stats.tint += touch(attribute, slot.vStart * 4, slot.vCount * 4);
  }

  /** 🧵️ Rewrites the draw indices of every chunk from its first changed element: what is waiting, hidden or too small is left out. */
  private compose(): void {
    for (const chunk of this.chunks) {
      if (chunk.dirtyFrom >= chunk.slots.length) continue;
      const surface = chunk.geometry.index!;
      const lines = chunk.lines?.geometry.index ?? null;
      const previous = chunk.slots[chunk.dirtyFrom - 1];
      let offset = previous ? previous.drawOffset + previous.drawCount : 0;
      let lineOffset = previous ? previous.lineOffset + previous.lineCount : 0;
      const changed = [Infinity, 0], changedLines = [Infinity, 0];
      for (let at = chunk.dirtyFrom; at < chunk.slots.length; at += 1) {
        const slot = chunk.slots[at]!;
        const shown = slot.record !== null && !slot.record.suppressed && !chunk.dropped.has(at) && slot.indices !== null;
        const count = shown ? slot.indices!.length : 0;
        if (count > 0 && (slot.dirty || slot.drawCount !== count || slot.drawOffset !== offset)) {
          surface.array.set(slot.indices!, offset);
          changed[0] = Math.min(changed[0]!, offset);
          changed[1] = Math.max(changed[1]!, offset + count);
        }
        slot.drawOffset = offset;
        slot.drawCount = count;
        offset += count;
        const lineCount = shown && lines ? slot.eCount : 0;
        if (lineCount > 0 && (slot.dirty || slot.lineCount !== lineCount || slot.lineOffset !== lineOffset)) {
          for (let vertex = 0; vertex < lineCount; vertex += 1) lines!.array[lineOffset + vertex] = slot.eStart + vertex;
          changedLines[0] = Math.min(changedLines[0]!, lineOffset);
          changedLines[1] = Math.max(changedLines[1]!, lineOffset + lineCount);
        }
        slot.lineOffset = lineOffset;
        slot.lineCount = lineCount;
        lineOffset += lineCount;
        slot.dirty = false;
      }
      chunk.geometry.setDrawRange(0, offset);
      chunk.mesh.visible = offset > 0;
      this.stats.index += touch(surface, changed[0]!, changed[1]! - changed[0]!);
      if (lines) {
        chunk.lines!.geometry.setDrawRange(0, lineOffset);
        chunk.lines!.visible = lineOffset > 0 && this.look!.showEdges;
        this.stats.index += touch(lines, changedLines[0]!, changedLines[1]! - changedLines[0]!);
      }
      chunk.dirtyFrom = Infinity;
    }
  }

  private tree(chunk: Chunk): WorldBoxTreeNode | null {
    if (chunk.tree === undefined) chunk.tree = buildWorldBoxTree(chunk.boxes, chunk.slots.map((slot) => slot.at));
    return chunk.tree;
  }

  /** 🎯️ Exact triangle hits, one per element: cut-away triangles of a section do not count, so what lies behind them is found. */
  private raycast(chunk: Chunk, raycaster: Parameters<Mesh["raycast"]>[0], intersects: Parameters<Mesh["raycast"]>[1]): void {
    const material = chunk.mesh.material;
    const inverse = chunk.mesh.matrixWorld.clone().invert();
    const ray = raycaster.ray.clone().applyMatrix4(inverse);
    const positions = chunk.geometry.getAttribute("position").array as Float32Array;
    const [a, b, c, target] = [new Vector3(), new Vector3(), new Vector3(), new Vector3()];
    queryWorldBoxTreeRay(this.tree(chunk), chunk.boxes, ray.origin.toArray(), ray.direction.toArray(), (at) => {
      const slot = chunk.slots[at]!;
      if (slot.drawCount === 0) return;
      let best: (typeof intersects)[number] | null = null;
      for (let corner = 0; corner < slot.indices!.length; corner += 3) {
        const [i, j, k] = [slot.indices![corner]!, slot.indices![corner + 1]!, slot.indices![corner + 2]!];
        a.fromArray(positions, i * 3);
        b.fromArray(positions, j * 3);
        c.fromArray(positions, k * 3);
        if (!ray.intersectTriangle(a, b, c, material.side !== DoubleSide, target)) continue;
        const point = target.clone().applyMatrix4(chunk.mesh.matrixWorld);
        const distance = raycaster.ray.origin.distanceTo(point);
        if (distance < raycaster.near || distance > raycaster.far || (best && distance >= best.distance)) continue;
        if (material.clippingPlanes?.some((plane) => plane.distanceToPoint(point) < -SECTION_TOLERANCE)) continue;
        const normal = new Vector3().crossVectors(c.clone().sub(b), a.clone().sub(b)).normalize();
        best = { distance, point, object: chunk.mesh, faceIndex: slot.triangles![corner / 3]!, instanceId: at, face: { a: i, b: j, c: k, normal, materialIndex: 0 } };
      }
      if (best) intersects.push(best);
    });
  }
}
//#endregion 🔖️World3dHost

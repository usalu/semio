/** 🎭️ Stage: many dynamic instances over one static library of geometry, without reloading a scene.
 *
 * {@link sceneOfGeometry} builds a {@link Scene} straight from raw triangle and line geometry, {@link mergeScenes} concatenates prepared scenes (posed models, generated meshes) into one library, and a {@link Stage} draws any number of instances of its primitives per frame:
 * rigid instances through a matrix slot, skinned instances through their own palette rows, each with a material slot of its own (a per-instance tint is a copied material slot), optionally only the first indices of a primitive (dynamic ribbons reserved at capacity).
 * Dynamic vertices are written into `scene.vertices` and announced to the backend with `updateVertices`. The per-frame path allocates nothing: draw objects, matrix slots, palette rows and material slots are preallocated by {@link StageOptions}.
 *
 * Domain-neutral: nothing here knows what a figure, a court or a ball is.
 * @see ../🧬️contract/🟦️.ts */
import type { ModelDocument } from "../../🧬️schema/🟦️.ts";
import { MATERIAL_STRIDE, SKIN_STRIDE, VERTEX_STRIDE, type Draw, type Frame, type Scene, type SceneMaterial, type ScenePrimitive, type SceneSkin } from "../🧬️contract/🟦️.ts";
import * as portable from "../../🧮️math/🎯️portable/🟦️.ts";

/** 🧱️ Raw geometry of one primitive: `positions` xyz, optional `normals` xyz (computed flat-smooth when absent for triangles) and `colors` rgba, `indices` into the vertices, `material` an index into the materials given with it. `capacityVertices` / `capacityIndices` reserve room for a dynamic primitive that grows in place. */
export type GeometryItem = {
  readonly id: string;
  readonly mode: "triangles" | "lines";
  readonly positions: ArrayLike<number>;
  readonly normals?: ArrayLike<number>;
  readonly colors?: ArrayLike<number>;
  readonly indices: ArrayLike<number>;
  readonly material: number;
  readonly capacityVertices?: number;
  readonly capacityIndices?: number;
};

const EMPTY: ModelDocument = { version: "semio.model/v1", id: "stage", title: { en: "Stage", de: "Bühne" }, nodes: [], solids: [], meshes: [], skins: [], materials: [], variants: [], poses: [], animations: [] };

const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** 🧱️ A {@link Scene} from raw geometry: one primitive per item (node index 0, no skin), the materials as given. Missing triangle normals are area-weighted vertex normals, missing colours white. */
export function sceneOfGeometry(items: readonly GeometryItem[], materials: readonly SceneMaterial[]): Scene {
  let vertexTotal = 0, indexTotal = 0;
  for (const item of items) {
    vertexTotal += Math.max(item.positions.length / 3, item.capacityVertices ?? 0);
    indexTotal += Math.max(item.indices.length, item.capacityIndices ?? 0);
  }
  const vertices = new Float32Array(vertexTotal * VERTEX_STRIDE), indices = new Uint32Array(indexTotal), primitives: ScenePrimitive[] = [];
  let vc = 0, ic = 0;
  for (const item of items) {
    const n = item.positions.length / 3, capV = Math.max(n, item.capacityVertices ?? 0), capI = Math.max(item.indices.length, item.capacityIndices ?? 0);
    const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
    const acc = item.normals || item.mode === "lines" ? null : new Float64Array(n * 3);
    if (acc) {
      for (let t = 0; t < item.indices.length; t += 3) {
        const a = item.indices[t]! * 3, b = item.indices[t + 1]! * 3, c = item.indices[t + 2]! * 3, p = item.positions;
        const ux = p[b]! - p[a]!, uy = p[b + 1]! - p[a + 1]!, uz = p[b + 2]! - p[a + 2]!, vx = p[c]! - p[a]!, vy = p[c + 1]! - p[a + 1]!, vz = p[c + 2]! - p[a + 2]!;
        const nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
        for (const i of [a, b, c]) { acc[i] += nx; acc[i + 1] += ny; acc[i + 2] += nz; }
      }
    }
    const given = item.colors ? item.colors.length / 4 : 0, normalsGiven = item.normals ? item.normals.length / 3 : 0;
    for (let v = 0; v < capV; v++) {
      const o = (vc + v) * VERTEX_STRIDE;
      if (v < n) {
        for (let k = 0; k < 3; k++) {
          const x = item.positions[v * 3 + k]!;
          vertices[o + k] = x;
          if (x < min[k]!) min[k] = x;
          if (x > max[k]!) max[k] = x;
        }
      }
      if (v < normalsGiven) for (let k = 0; k < 3; k++) vertices[o + 3 + k] = item.normals![v * 3 + k]!;
      else if (acc && v < n) {
        const l = portable.hypot(acc[v * 3]!, acc[v * 3 + 1]!, acc[v * 3 + 2]!) || 1;
        for (let k = 0; k < 3; k++) vertices[o + 3 + k] = acc[v * 3 + k]! / l;
      } else vertices[o + 4] = 1;
      for (let k = 0; k < 4; k++) vertices[o + 6 + k] = v < given ? item.colors![v * 4 + k]! : 1;
    }
    for (let k = 0; k < item.indices.length; k++) indices[ic + k] = item.indices[k]! + vc;
    primitives.push({
      index: primitives.length, node: item.id, nodeIndex: 0, mesh: item.id, primitive: 0, mode: item.mode, material: materials[item.material]!.id, materialIndex: item.material, skin: -1,
      vertexStart: vc, vertexCount: capV, indexStart: ic, indexCount: item.indices.length, bounds: n > 0 ? { min: [min[0]!, min[1]!, min[2]!], max: [max[0]!, max[1]!, max[2]!] } : { min: [0, 0, 0], max: [0, 0, 0] }, tags: [], solids: [], scenes: [],
    });
    vc += capV;
    ic += capI;
  }
  return { document: EMPTY, nodeIds: ["root"], nodeIndex: new Map([["root", 0]]), materials: [...materials], materialIndex: new Map(materials.map((m, i) => [m.id, i])), variants: new Map(), vertices, skinning: null, indices, primitives, skins: [], jointCount: 0, scenes: [] };
}

/** 📍️ Where the parts of a merged library start: add to a part's own primitive, material, skin or node indices. */
export type PartOffsets = { readonly primitive: number; readonly material: number; readonly skin: number; readonly node: number; readonly vertex: number };

/** 🧩️ Concatenates prepared scenes into one library (shared buffers, re-indexed primitives, skins and materials); variants and model scenes are dropped, the first part's document stands in. Part `k` is addressed with `offsets[k]`. */
export function mergeScenes(parts: readonly Scene[]): { readonly scene: Scene; readonly offsets: readonly PartOffsets[] } {
  const offsets: PartOffsets[] = [];
  let vertexTotal = 0, indexTotal = 0, nodeTotal = 0, materialTotal = 0, skinTotal = 0, jointTotal = 0, primitiveTotal = 0, anySkin = false;
  for (const s of parts) {
    offsets.push({ primitive: primitiveTotal, material: materialTotal, skin: skinTotal, node: nodeTotal, vertex: vertexTotal });
    vertexTotal += s.vertices.length / VERTEX_STRIDE;
    indexTotal += s.indices.length;
    nodeTotal += s.nodeIds.length;
    materialTotal += s.materials.length;
    skinTotal += s.skins.length;
    jointTotal += s.jointCount;
    primitiveTotal += s.primitives.length;
    anySkin ||= s.skinning !== null;
  }
  const vertices = new Float32Array(vertexTotal * VERTEX_STRIDE), indices = new Uint32Array(indexTotal), skinning = anySkin ? new Float32Array(vertexTotal * SKIN_STRIDE) : null;
  const primitives: ScenePrimitive[] = [], materials: SceneMaterial[] = [], skins: SceneSkin[] = [], nodeIds: string[] = [];
  let ic = 0, joints = 0;
  parts.forEach((s, k) => {
    const o = offsets[k]!;
    vertices.set(s.vertices, o.vertex * VERTEX_STRIDE);
    if (skinning && s.skinning) skinning.set(s.skinning, o.vertex * SKIN_STRIDE);
    for (let i = 0; i < s.indices.length; i++) indices[ic + i] = s.indices[i]! + o.vertex;
    for (const p of s.primitives) primitives.push({ ...p, index: p.index + o.primitive, nodeIndex: p.nodeIndex + o.node, materialIndex: p.materialIndex + o.material, skin: p.skin >= 0 ? p.skin + o.skin : -1, vertexStart: p.vertexStart + o.vertex, indexStart: p.indexStart + ic, scenes: [] });
    for (const m of s.materials) materials.push({ ...m, id: `${k}:${m.id}` });
    for (const sk of s.skins) skins.push({ ...sk, paletteOffset: sk.paletteOffset + joints });
    for (const id of s.nodeIds) nodeIds.push(`${k}:${id}`);
    ic += s.indices.length;
    joints += s.jointCount;
  });
  return { scene: { document: parts[0]?.document ?? EMPTY, nodeIds, nodeIndex: new Map(nodeIds.map((id, i) => [id, i])), materials, materialIndex: new Map(materials.map((m, i) => [m.id, i])), variants: new Map(), vertices, skinning, indices, primitives, skins, jointCount: jointTotal, scenes: [] }, offsets };
}

/** ⚙️ Capacities of a {@link Stage}: draws per pass, 4x4 matrix slots, palette rows (one per joint of every skinned instance) and material slots (the library's first, then copies). */
export type StageOptions = { readonly maxDraws: number; readonly maxMatrices: number; readonly paletteRows: number; readonly maxMaterials: number };

const newDraw = (): Draw => ({ primitive: 0, matrixOffset: 0, material: 0, paletteOffset: -1, pass: 0, depth: 0 });

/** 🎭️ The per-frame draw list of a library: `begin`, add instances, `end`, then `backend.render(stage.frame, style)`. Load `stage.scene` (the library with `jointCount` set to the palette rows) into the backend once. */
export class Stage {
  readonly scene: Scene;
  readonly frame: Frame;
  private readonly pools: [Draw[], Draw[], Draw[]];
  private readonly counts = [0, 0, 0];
  private matrixCursor = 0;
  private readonly matrixLimit: number;

  readonly options: StageOptions;
  constructor(library: Scene, options: StageOptions) {
    this.options = options;
    this.scene = { ...library, jointCount: Math.max(options.paletteRows, 1) };
    this.matrixLimit = options.maxMatrices;
    this.pools = [Array.from({ length: options.maxDraws }, newDraw), Array.from({ length: options.maxDraws }, newDraw), Array.from({ length: options.maxDraws }, newDraw)];
    const materials = new Float32Array(Math.max(options.maxMaterials, library.materials.length) * MATERIAL_STRIDE);
    library.materials.forEach((m, i) => this.setMaterial(i, m, materials));
    const matrices = new Float32Array((options.maxMatrices + 1) * 16);
    matrices.set(IDENTITY, options.maxMatrices * 16);
    this.frame = {
      view: new Float32Array(16), projection: new Float32Array(16), viewProjection: new Float32Array(16), eye: new Float32Array(3), matrices, palette: new Float32Array(Math.max(options.paletteRows, 1) * 16), materials,
      materialMap: Int32Array.from({ length: library.materials.length }, (_, i) => i), draws: new Array<Draw>(options.maxDraws * 3), drawCount: 0,
      light: { direction: Float32Array.of(0.4, 0.8, 0.45), color: Float32Array.of(0.8, 0.8, 0.8), sky: Float32Array.of(0.5, 0.5, 0.5), ground: Float32Array.of(0.3, 0.3, 0.3), shadows: false, sun: new Float32Array(16), overhead: new Float32Array(16) }, issues: [], sceneIndex: 0,
    };
  }

  /** 🪞️ The float offset of the always-identity matrix after the slots. */
  get identity(): number {
    return this.matrixLimit * 16;
  }

  /** 🎨️ Writes material `slot` (a library material or a copy with another colour); default target is the frame's own table. */
  setMaterial(slot: number, m: Pick<SceneMaterial, "baseColor" | "emissive" | "unlit" | "metallic" | "roughness" | "doubleSided" | "blend">, into: Float32Array = this.frame.materials): void {
    const o = slot * MATERIAL_STRIDE;
    into[o] = m.baseColor[0]; into[o + 1] = m.baseColor[1]; into[o + 2] = m.baseColor[2]; into[o + 3] = m.baseColor[3];
    into[o + 4] = m.emissive[0]; into[o + 5] = m.emissive[1]; into[o + 6] = m.emissive[2];
    into[o + 7] = m.unlit ? 1 : 0; into[o + 8] = m.metallic; into[o + 9] = m.roughness; into[o + 10] = m.doubleSided ? 1 : 0; into[o + 11] = m.blend ? 1 : 0;
  }

  /** 🖍️ Copies material `from` into slot `to` with a new base colour (a per-team or per-state tint). */
  tint(from: number, to: number, r: number, g: number, b: number, a?: number): void {
    const m = this.frame.materials, f = from * MATERIAL_STRIDE, t = to * MATERIAL_STRIDE;
    for (let i = 0; i < MATERIAL_STRIDE; i++) m[t + i] = m[f + i]!;
    m[t] = r; m[t + 1] = g; m[t + 2] = b;
    if (a !== undefined) m[t + 3] = a;
  }

  /** 🎬️ Starts a frame: copies the camera (column-major `view`, `projection`, world `eye`), computes `viewProjection` and empties the draw list and the matrix slots. */
  begin(view: ArrayLike<number>, projection: ArrayLike<number>, eye: ArrayLike<number>): void {
    const f = this.frame;
    for (let i = 0; i < 16; i++) { f.view[i] = view[i]!; f.projection[i] = projection[i]!; }
    for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) {
      let s = 0;
      for (let k = 0; k < 4; k++) s += f.projection[k * 4 + r]! * f.view[c * 4 + k]!;
      f.viewProjection[c * 4 + r] = s;
    }
    f.eye[0] = eye[0]!; f.eye[1] = eye[1]!; f.eye[2] = eye[2]!;
    this.counts[0] = this.counts[1] = this.counts[2] = 0;
    this.matrixCursor = 0;
    f.drawCount = 0;
  }

  /** 🧮️ Reserves `count` contiguous matrix slots and returns the float offset of the first into `frame.matrices`; write 16 column-major floats per slot. */
  matrix(count = 1): number {
    if (this.matrixCursor + count > this.matrixLimit) throw new RangeError("stage: matrix slots exhausted");
    const at = 16 * this.matrixCursor;
    this.matrixCursor += count;
    return at;
  }

  /** 🔲️ Adds a rigid instance of `primitive` at `matrixOffset` with material slot `material`; `indexCount` draws a prefix of the primitive. Blended draws are sorted back to front by the matrix origin. */
  rigid(primitive: number, matrixOffset: number, material: number, indexCount?: number): void {
    const p = this.scene.primitives[primitive]!;
    const pass = this.passOf(p, material);
    const d = this.next(pass);
    d.primitive = primitive; d.matrixOffset = matrixOffset; d.material = material; d.paletteOffset = -1; d.pass = pass; d.indexCount = indexCount;
    d.depth = pass === 1 ? this.depthAt(this.frame.matrices[matrixOffset + 12]!, this.frame.matrices[matrixOffset + 13]!, this.frame.matrices[matrixOffset + 14]!) : 0;
  }

  /** 🦴️ Adds a skinned instance of `primitive` whose joints are the palette rows from `paletteRow`; `depth` orders it among blended draws. */
  skinned(primitive: number, paletteRow: number, material: number, depth = 0): void {
    const p = this.scene.primitives[primitive]!;
    const pass = this.passOf(p, material);
    const d = this.next(pass);
    d.primitive = primitive; d.matrixOffset = this.matrixLimit * 16; d.material = material; d.paletteOffset = paletteRow; d.pass = pass; d.depth = depth; d.indexCount = undefined;
  }

  /** 🏁️ Ends the frame: opaque draws, blended draws back to front, lines; returns the frame to render. */
  end(): Frame {
    const f = this.frame, blended = this.pools[1], nb = this.counts[1];
    for (let i = 1; i < nb; i++) {
      const cur = blended[i]!;
      let j = i - 1;
      while (j >= 0 && blended[j]!.depth < cur.depth) { blended[j + 1] = blended[j]!; j--; }
      blended[j + 1] = cur;
    }
    let n = 0;
    for (let pass = 0; pass < 3; pass++) for (let i = 0; i < this.counts[pass]!; i++) f.draws[n++] = this.pools[pass]![i]!;
    f.drawCount = n;
    return f;
  }

  private passOf(p: ScenePrimitive, material: number): 0 | 1 | 2 {
    return p.mode === "lines" ? 2 : this.frame.materials[material * MATERIAL_STRIDE + 11] === 1 ? 1 : 0;
  }

  private next(pass: 0 | 1 | 2): Draw {
    const i = this.counts[pass]!++;
    if (i >= this.options.maxDraws) throw new RangeError("stage: draw list exhausted");
    return this.pools[pass]![i]!;
  }

  private depthAt(x: number, y: number, z: number): number {
    const v = this.frame.view;
    return -(v[2]! * x + v[6]! * y + v[10]! * z + v[14]!);
  }
}

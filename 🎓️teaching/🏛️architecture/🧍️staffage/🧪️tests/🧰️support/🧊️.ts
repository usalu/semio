/// <reference path="./gltf-validator.d.ts" />
/** 🧊️ Shared helpers of the 3D model tests: the sample figure, the catalog assets that already have a volume, GLB and FBX loading through three.js (tests only), the world extent of a loaded scene in staffage axes and the extent of the 2D shapes of an evaluated state.
 *
 * Third-party libraries here are test oracles only (three, gltf-validator); the production code depends on none of them.
 */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import validator from "gltf-validator";
import { Box3, Vector3, type Mesh, type Object3D } from "three";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { poseModel, tessellate, transformPoint, type ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { qualityOf } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import type { EvaluatedState } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { STAFFAGE_ROOT, fixture } from "./🧰️.ts";

/** 🧍️ The hand-authored sample figure with its authored volumes. */
export const sampleFigure = (): Asset => fixture<{ asset: Asset }>("👤️sample-figure").asset;

/** 🗂️ Every catalog asset (or only the folders named in `only`, the other documents stay unread) whose volume is authored at 1:50, read straight from the files (no catalog validation: that is another test's work); the assets that are not re-authored yet are the pending list of the catalog guard. */
export function catalogAssetsWithVolume(only?: readonly string[]): Asset[] {
  const root = join(STAFFAGE_ROOT, "🗂️catalog");
  const out: Asset[] = [];
  for (const category of readdirSync(root, { withFileTypes: true })) {
    if (!category.isDirectory() || category.name === "🎭️styles") continue;
    for (const slug of readdirSync(join(root, category.name), { withFileTypes: true })) {
      if (!slug.isDirectory() || (only !== undefined && !only.includes(slug.name))) continue;
      let text: string;
      try {
        text = readFileSync(join(root, category.name, slug.name, "🔣️.json"), "utf8");
      } catch {
        continue;
      }
      if (!text.includes('"volumes"')) continue;
      const asset = (JSON.parse(text) as { asset: Asset }).asset;
      if (asset.volumes?.["50"]?.status === "authored") out.push(asset);
    }
  }
  return out.sort((a, b) => a.id.localeCompare(b.id));
}

/** 🎯️ Exactly the named catalog assets, read alone: the other 150 documents (774 MB of JSON, parsed about 4 GB) are never opened, so a suite that needs three figures holds three; a name the catalog lacks is refused. */
export async function catalogAssetsById(ids: readonly string[]): Promise<ReadonlyMap<string, Asset>> {
  const { assets } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(ids));
  const found = new Map(assets.map((asset) => [asset.id, asset] as const));
  const missing = ids.filter((id) => !found.has(id));
  if (missing.length > 0) throw new Error(`the catalog lacks ${missing.join(", ")}`);
  return found;
}

/** 🧪️ The assets the model tests run over: the sample figure and every catalog asset with a volume. */
export const volumeAssets = (): Asset[] => [sampleFigure(), ...catalogAssetsWithVolume()];

const arrayBuffer = (bytes: Uint8Array): ArrayBuffer => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;

/** 📥️ A GLB read by three's `GLTFLoader`. */
export const loadGlb = (bytes: Uint8Array): Promise<{ readonly scene: Object3D; readonly scenes: readonly Object3D[]; readonly animations: readonly unknown[]; readonly parser: { readonly json: any } }> => new Promise((resolve, reject) => new GLTFLoader().parse(arrayBuffer(bytes), "", resolve as never, reject));

/** 📤️ An FBX read by three's `FBXLoader`. */
export const loadFbx = (bytes: Uint8Array): Object3D & { animations: any[] } => new FBXLoader().parse(arrayBuffer(bytes), "") as never;

/** 🔍️ The Khronos validation of GLB bytes: the counts and the messages of severity error or warning. */
export async function validateGlb(bytes: Uint8Array, uri = "model.glb"): Promise<{ readonly errors: number; readonly warnings: number; readonly messages: readonly { readonly code: string; readonly message: string; readonly pointer?: string; readonly severity: number }[] }> {
  const report = await validator.validateBytes(bytes, { uri, maxIssues: 50 });
  return { errors: report.issues.numErrors, warnings: report.issues.numWarnings, messages: report.issues.messages.filter((m: { severity: number }) => m.severity <= 1) };
}

/** 🪧️ Whether an object or one of its ancestors is a glyph node (tagged `glyph` in the node extras). */
export function isGlyph(object: Object3D): boolean {
  for (let o: Object3D | null = object; o !== null; o = o.parent) if (Array.isArray(o.userData?.tags) && (o.userData.tags as string[]).includes("glyph")) return true;
  return false;
}

/** 📐️ A world extent in the staffage axes: ahead (x), up (y), left (z). */
export type Extent = { readonly min: readonly [number, number, number]; readonly max: readonly [number, number, number] };

/** 📦️ The extent of a loaded three scene (skinning applied, `precise`) converted from the neutral frame (X left, Y up, Z ahead) to the staffage axes (ahead, up, left). The solids named in `outside` are left out: a mesh that holds one of them is measured triangle by triangle through the solid ranges of its primitive (`extras.solids`), every other mesh as a whole. */
export function sceneExtent(scene: Object3D, include: (object: Object3D) => boolean = (object) => !isGlyph(object), outside: ReadonlySet<string> = new Set()): Extent {
  scene.updateMatrixWorld(true);
  const box = new Box3();
  const point = new Vector3();
  scene.traverse((object) => {
    if (!(object as { isMesh?: boolean }).isMesh && !(object as { isLineSegments?: boolean }).isLineSegments) return;
    if ((object as { isLineSegments?: boolean }).isLineSegments || !include(object)) return;
    const mesh = object as Mesh;
    const ranges = mesh.geometry.userData?.solids as readonly { readonly id: string; readonly first: number; readonly count: number }[] | undefined;
    if (ranges === undefined || !ranges.some((range) => outside.has(range.id))) return void box.expandByObject(object, true);
    const index = mesh.geometry.getIndex();
    for (const range of ranges) {
      if (outside.has(range.id)) continue;
      for (let i = range.first; i < range.first + range.count; i++) box.expandByPoint(mesh.getVertexPosition(index === null ? i : index.getX(i), point).applyMatrix4(mesh.matrixWorld));
    }
  });
  const lo: Vector3 = box.min;
  const hi: Vector3 = box.max;
  return { min: [lo.z, lo.y, lo.x], max: [hi.z, hi.y, hi.x] };
}

/** 🖼️ The extent `[min, max]` per staffage axis of the closed shapes of one viewpoint of an evaluated state: elevation `(x, y)`, front `(z, y)`, plan `(x, z)`. */
export function shapeExtent(state: EvaluatedState, viewpoint: "elevation" | "front" | "plan"): { readonly horizontal: readonly [number, number]; readonly vertical: readonly [number, number] } {
  const points = state.shapes[viewpoint].filter((s) => s.shape.role === "body" || s.shape.role === "detail").flatMap((s) => (s.closed ? s.rings.flat() : []));
  const xs = points.map((p) => p.x);
  const ys = points.map((p) => p.y);
  return { horizontal: [Math.min(...xs), Math.max(...xs)], vertical: [Math.min(...ys), Math.max(...ys)] };
}

/** 📏️ The extent tolerance of the catalog (decision D18): the larger of 2 % and 15 mm. */
export const extentTolerance = (length: number): number => Math.max(0.02 * length, 0.015);

/** 🔺️ The rest extent in the staffage axes of a procedural model: tessellated by the kernel, rigid meshes carried by the kernel's rest world matrices, skinned meshes already in model space at rest (the extent of the solids at rest, glyphs excluded). */
export async function restExtent(asset: Asset, document: ModelDocument): Promise<Extent> {
  const resolved = await tessellate({ ...document, solids: document.solids.filter((s) => !s.tags?.includes("glyph")) }, qualityOf(asset));
  const world = poseModel(resolved).world;
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  for (const node of resolved.nodes) {
    if (node.mesh === undefined) continue;
    const matrix = node.skin === undefined ? world[node.id]! : undefined;
    for (const primitive of resolved.meshes.find((m) => m.id === node.mesh)!.primitives) {
      for (let i = 0; i < primitive.positions.length; i += 3) {
        const p = [primitive.positions[i]!, primitive.positions[i + 1]!, primitive.positions[i + 2]!];
        const q = matrix === undefined ? p : transformPoint(matrix, p);
        for (let k = 0; k < 3; k++) {
          lo[k] = Math.min(lo[k]!, q[k]!);
          hi[k] = Math.max(hi[k]!, q[k]!);
        }
      }
    }
  }
  return { min: [lo[2]!, lo[1]!, lo[0]!], max: [hi[2]!, hi[1]!, hi[0]!] };
}

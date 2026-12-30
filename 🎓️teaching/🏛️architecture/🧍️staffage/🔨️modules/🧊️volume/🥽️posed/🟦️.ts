/** 🥽️ The meshes of the solids of a volume and the frames that pose them: one tessellation per distinct geometry, the copies of a `repeat` and the frame a solid is carried by in a pose (its bone, or the blend of its skin weights). The silhouette guard, the catalog rules and the drawing of a `body` shape read the same meshes in the same frames, so a drawing derived from the body and the body it is compared with are one geometry.
 *
 * @see ../../🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts — `worldSolids`
 * @see ../../🧮️evaluation/🟦️.ts — the outline of a `body` shape */
import { compose, invert4, multiply4, tessellateSolid, transformPoint, type M4 } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { determinant3 } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🟦️.ts";
import type { Asset, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { BoneFrame, Vec3 } from "../../🔗️contracts/🟦️.ts";
import { restFrames } from "../../🦴️rig/🟦️.ts";
import { worldFrameOf, type FrameLike } from "../🦴️skeleton/🟦️.ts";

type CopyMesh = { readonly positions: Float64Array; readonly indices: Uint32Array };
const MESHES = new Map<string, CopyMesh>();
const MESH_CACHE_BYTES = 32 * 1024 * 1024;
let retainedMeshBytes = 0;
const meshBytes = (key: string, mesh: CopyMesh): number => 192 + key.length * 2 + mesh.positions.byteLength + mesh.indices.byteLength;
const BY_SOLID = new WeakMap<VolumeSolid, { readonly quality: string; readonly mesh: CopyMesh }>();
const UNPLACED = new WeakMap<VolumeSolid, { readonly quality: string; readonly mesh: CopyMesh }>();
const TWINS = new WeakMap<VolumeSolid, VolumeSolid>();
const SHAPED = new WeakMap<VolumeSolid, VolumeSolid>();

/** 🫂️ The solid that stands for the geometry and placement of a solid: itself, or the one it was repainted from. Everything derived from geometry alone (meshes, measures, outlines) is kept per this object. */
export const geometryOf = <S extends VolumeSolid>(solid: S): S => (TWINS.get(solid) as S | undefined) ?? solid;

/** 🖍️ Declares that `to` is `from` in another paint: same geometry, placement and bone. */
export function repaintedFrom(from: VolumeSolid, to: VolumeSolid): void {
  if (from !== to) TWINS.set(to, geometryOf(from));
}

/** 📌️ Declares that `to` is `from` placed otherwise: the same geometry before `transform`, so they share one tessellation. */
export function replacedFrom(from: VolumeSolid, to: VolumeSolid): void {
  if (from !== to) SHAPED.set(to, SHAPED.get(geometryOf(from)) ?? geometryOf(from));
}

/** 🚚️ A mesh carried by the `transform` of a solid, as the kernel places it; the triangles of a mirroring one are wound the other way. */
function placed(mesh: CopyMesh, { translation = [0, 0, 0], rotation = [0, 0, 0, 1], scale = [1, 1, 1] }: NonNullable<VolumeSolid["transform"]>): CopyMesh {
  const m = compose(translation, rotation, scale);
  const positions = new Float64Array(mesh.positions.length);
  for (let i = 0; i < positions.length; i += 3) positions.set(transformPoint(m, [mesh.positions[i]!, mesh.positions[i + 1]!, mesh.positions[i + 2]!]), i);
  return { positions, indices: determinant3(m) < 0 ? mesh.indices.map((index, i) => mesh.indices[i % 3 === 0 ? i : i % 3 === 1 ? i + 1 : i - 1]!) : mesh.indices };
}

/** 🧊️ The mesh of one copy of a solid in its bone frame after `transform` (without `repeat`), tessellated once by the kernel per distinct geometry and quality and cached. */
export function copyMesh(solid: VolumeSolid, quality: { readonly chordM: number; readonly minSegments: number; readonly maxSegments: number }): { readonly positions: Float64Array; readonly indices: Uint32Array } {
  const settings = `${quality.chordM} ${quality.minSegments} ${quality.maxSegments}`;
  const twin = geometryOf(solid);
  const own = BY_SOLID.get(twin);
  if (own !== undefined && own.quality === settings) return own.mesh;
  const { transform } = twin;
  const mesh = transform === undefined ? unplacedMesh(twin, quality) : placed(unplacedMesh(twin, quality), transform);
  BY_SOLID.set(twin, { quality: settings, mesh });
  return mesh;
}

/** 🧉️ The mesh of the geometry of a solid before its `transform` and `repeat`, the same object for every solid placed or painted from one. */
export function unplacedMesh(solid: VolumeSolid, quality: { readonly chordM: number; readonly minSegments: number; readonly maxSegments: number }): { readonly positions: Float64Array; readonly indices: Uint32Array } {
  const source = SHAPED.get(geometryOf(solid)) ?? geometryOf(solid);
  const settings = `${quality.chordM} ${quality.minSegments} ${quality.maxSegments}`;
  const hit = UNPLACED.get(source);
  if (hit !== undefined && hit.quality === settings) return hit.mesh;
  const mesh = tessellated(source, quality);
  UNPLACED.set(source, { quality: settings, mesh });
  return mesh;
}

/** 🏺️ The mesh of the geometry of a solid before its `transform`, so solids that differ by their placement or size alone are tessellated once. */
function tessellated(solid: VolumeSolid, quality: { readonly chordM: number; readonly minSegments: number; readonly maxSegments: number }): CopyMesh {
  const { id: _id, bone, material: _material, role: _role, tone: _tone, weights: _weights, tags: _tags, repeat: _repeat, transform: _transform, slender: _slender, sheet: _sheet, envelope: _envelope, texture: _texture, sectionFaces: _sectionFaces, ...geometry } = solid as VolumeSolid & Record<string, unknown>;
  const key = JSON.stringify([geometry, quality]);
  const hit = MESHES.get(key);
  if (hit) {
    MESHES.delete(key);
    MESHES.set(key, hit);
    return hit;
  }
  const g = tessellateSolid({ ...(geometry as object), id: "mesh", bone, material: "m", role: "body", tone: 0.5, node: bone } as never, quality);
  const mesh = { positions: Float64Array.from(g.positions), indices: Uint32Array.from(g.indices) };
  const bytes = meshBytes(key, mesh);
  if (bytes <= MESH_CACHE_BYTES) {
    for (const [oldKey, oldMesh] of MESHES) {
      if (retainedMeshBytes + bytes <= MESH_CACHE_BYTES) break;
      MESHES.delete(oldKey);
      retainedMeshBytes -= meshBytes(oldKey, oldMesh);
    }
    MESHES.set(key, mesh);
    retainedMeshBytes += bytes;
  }
  return mesh;
}

/** 🕰️ The affine maps of the copies of a `repeat`: copy k is p -> A_k p + b_k, the step (a rotation of `rotationRad` about the axis through `origin`, then `translation`) applied k times; the same placement as the kernel's. */
export function repeatMaps(repeat: NonNullable<VolumeSolid["repeat"]>): readonly { readonly a: readonly number[]; readonly b: readonly number[] }[] {
  const [t, o] = [repeat.translation ?? [0, 0, 0], repeat.origin ?? [0, 0, 0]];
  const axis = repeat.rotationAxis ?? [0, 1, 0];
  const n = Math.hypot(axis[0]!, axis[1]!, axis[2]!) || 1;
  const [x, y, z] = [axis[0]! / n, axis[1]! / n, axis[2]! / n];
  const [c, s] = [Math.cos(repeat.rotationRad ?? 0), Math.sin(repeat.rotationRad ?? 0)];
  const R = [c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s, y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s, z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)];
  const mul = (m: readonly number[], v: readonly number[]): number[] => [m[0]! * v[0]! + m[1]! * v[1]! + m[2]! * v[2]!, m[3]! * v[0]! + m[4]! * v[1]! + m[5]! * v[2]!, m[6]! * v[0]! + m[7]! * v[1]! + m[8]! * v[2]!];
  const Ro = mul(R, o);
  const shift = [o[0]! - Ro[0]! + t[0]!, o[1]! - Ro[1]! + t[1]!, o[2]! - Ro[2]! + t[2]!];
  const out: { a: number[]; b: number[] }[] = [];
  let A = [1, 0, 0, 0, 1, 0, 0, 0, 1];
  let b = [0, 0, 0];
  for (let k = 0; k < repeat.count; k++) {
    out.push({ a: A, b });
    const cols = [0, 1, 2].map((j) => mul(R, [A[j]!, A[3 + j]!, A[6 + j]!]));
    A = [cols[0]![0]!, cols[1]![0]!, cols[2]![0]!, cols[0]![1]!, cols[1]![1]!, cols[2]![1]!, cols[0]![2]!, cols[1]![2]!, cols[2]![2]!];
    const rb = mul(R, b);
    b = [rb[0]! + shift[0]!, rb[1]! + shift[1]!, rb[2]! + shift[2]!];
  }
  return out;
}

const frameMatrix = (frame: FrameLike): M4 => {
  const { o, u, v, w } = worldFrameOf(frame);
  return [...u, 0, ...v, 0, ...w, 0, ...o, 1];
};

const REST_FRAME_MATRICES = new WeakMap<Asset["rig"], Record<string, M4>>();

/** 🧶 Poses uniformly weighted solids with the same rest-to-pose joint transforms as the exported skin. */
export function posedFrames(asset: Asset, bones: Readonly<Record<string, { readonly frame: BoneFrame }>>) {
  const palette = new Map<string, M4>();
  return (solid: VolumeSolid): BoneFrame => {
    const joints = solid.weights?.filter(w => w.weight > 0).slice(0, 4);
    if (!joints?.length) return bones[solid.bone]!.frame;
    let rest = REST_FRAME_MATRICES.get(asset.rig);
    if (!rest) {
      rest = Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, solved]) => [id, frameMatrix(solved.frame)]));
      REST_FRAME_MATRICES.set(asset.rig, rest);
    }
    const blend = Array<number>(16).fill(0);
    const sum = joints.reduce((total, joint) => total + joint.weight, 0);
    for (const joint of joints) {
      let delta = palette.get(joint.bone);
      if (!delta) {
        delta = multiply4(frameMatrix(bones[joint.bone]!.frame), invert4(rest[joint.bone]!));
        palette.set(joint.bone, delta);
      }
      for (let i = 0; i < 16; i++) blend[i]! += delta[i]! * joint.weight / sum;
    }
    const matrix = multiply4(blend, rest[solid.bone]!);
    const column = (i: number): Vec3 => ({ x: matrix[i]!, y: matrix[i + 1]!, z: matrix[i + 2]! });
    return { o: column(12), u: column(0), v: column(4), w: column(8) };
  };
}

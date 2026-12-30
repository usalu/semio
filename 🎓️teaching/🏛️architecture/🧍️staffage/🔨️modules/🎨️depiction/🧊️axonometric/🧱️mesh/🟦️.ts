/** 🧱️ The posed triangle soup of one evaluated instant: the solids of the list that the view's mode draws from (`body` for the tone views, `thermal`, `structure`) in the authored volume of the scale, tessellated by the neutral kernel within a deviation of the paper (every solid with as few triangles as its curvature and the scale allow), carried by the evaluated bone frames (rigid per bone, uniformly blended for weighted solids exactly as the kernel skins them), plus the glyph solids of the analytic view.
 *
 * Nothing about posing is solved here: the bone frames come from `evaluate` (placements as in `modelOf`, see ../../../🧊️volume/🧷️frames), the node hierarchy from `skeletonOf`, the geometry from `tessellateWithin` (the kernel tessellator the model, GLB and FBX use, except for ellipsoids), the glyphs from `glyphOf`. The soup is in the neutral frame (right-handed, +Y up, +Z ahead, +X the asset's left, metres) with counter-clockwise outward triangles.
 * The rest geometry of an asset at a scale and deviation is tessellated once and cached, so the frames of a clip only pay for posing.
 *
 * @see ../../../🧊️volume/🟦️.ts — `modelOf`, the same pipeline as a model document
 * @see ../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🧱️solid/🟦️.ts — `tessellateSolid`
 * @see ../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🎯️deviation/🟦️.ts — `tessellateWithin`
 */
import type { Asset, AuthoredVolume, ShapeRole, Slug } from "../../../../🧬️schema/🟦️.ts";
import { invert4, multiply4, restWorldMatrices, transformPoint, type M4, type Node, type Quality } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { tessellateWithin } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🎯️deviation/🟦️.ts";
import { type FrameData, type Slot, glyphOf } from "../../../🧊️volume/🧷️frames/🟦️.ts";
import { paperSizing } from "../../../🧊️volume/🪧️glyphs/🟦️.ts";
import { type Surface, surfacesOf } from "../../../🧊️volume/🎨️looks/🟦️.ts";
import { skeletonOf } from "../../../🧊️volume/🦴️skeleton/🟦️.ts";
import { type ListSolid, authoredAt, listOf, solidOf } from "../../../🧊️volume/🧊️solids/🟦️.ts";
import type { Mode } from "../../../🔗️contracts/🟦️.ts";

/** 🧩️ One drawn body: a volume solid or a glyph solid, its triangle range in the soup and what the views paint it by. */
export type Part = {
  readonly id: Slug;
  readonly kind: "solid" | "glyph";
  readonly bone: Slug | null;
  readonly role: ShapeRole;
  readonly tone: number;
  readonly regions: readonly Slug[];
  readonly surface: Surface | null;
  readonly material: Slug;
  readonly solid: ListSolid | null;
  readonly first: number;
  readonly count: number;
};

/** 🦄 The posed triangles: `vertices` are `x, y, z` in the neutral frame, `indices` three per triangle, `part` the owner of every triangle. */
export type Soup = { readonly vertices: Float64Array; readonly indices: Uint32Array; readonly part: Uint32Array; readonly parts: readonly Part[] };

/** 🎚️ The paper deviation in millimetres the tessellation of a drawing may have from the true surface. */
export const CHORD_PAPER_MM = 0.02;

/** 🐙 The tolerance of a drawing at a scale denominator: {@link CHORD_PAPER_MM} paper millimetres in metres, at 4 to 256 segments per circle. A solid takes as few triangles within it as {@link tessellateWithin} finds. */
export const qualityAt = (denominator: number): Quality => ({ chordM: (CHORD_PAPER_MM * denominator) / 1000, minSegments: 4, maxSegments: 256 });

type Rest = { readonly solid: ListSolid; readonly surface: Surface; readonly positions: Float64Array; readonly indices: Uint32Array; readonly joints: readonly { readonly bone: Slug; readonly weight: number }[] };
type Cache = { readonly shown: readonly ListSolid[]; readonly surfaces: readonly Surface[]; readonly of: ReadonlyMap<Slug, Surface>; readonly world: Map<Slug, M4>; readonly inverse: Map<Slug, M4>; readonly nodes: readonly Node[]; readonly meshes: Map<number, readonly Rest[]> };

const RESTS = new WeakMap<AuthoredVolume, Map<Mode, Cache>>();
const GLYPHS = new Map<string, { readonly positions: Float64Array; readonly indices: Uint32Array }>();
const GLYPH_CACHE_LIMIT = 1024;

const IDENTITY: M4 = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

function jointsOf(solid: ListSolid): readonly { readonly bone: Slug; readonly weight: number }[] {
  const live = (solid.weights ?? []).filter((w) => w.weight > 0).slice(0, 4);
  const total = live.reduce((sum, w) => sum + w.weight, 0);
  return live.map((w) => ({ bone: w.bone, weight: w.weight / total }));
}

/** 🦋 The list of one mode of an asset's authored volume at a denominator with its surfaces and rest frames, cached per volume and mode. Throws `ModelRequestError` for a scale that is not authored. */
function listedOf(asset: Asset, denominator: number, mode: Mode): Cache {
  const volume = authoredAt(asset.volumes, denominator, asset.id);
  const byScale = RESTS.get(volume) ?? RESTS.set(volume, new Map()).get(volume)!;
  const known = byScale.get(mode);
  if (known !== undefined) return known;
  const nodes = skeletonOf(asset);
  const world = restWorldMatrices(nodes);
  const inverse = new Map([...world].map(([id, m]) => [id, invert4(m)]));
  const shown = listOf(volume, mode);
  const { surfaces, of } = surfacesOf(shown);
  const made: Cache = { shown, surfaces, of, world, inverse, nodes, meshes: new Map() };
  byScale.set(mode, made);
  return made;
}

/** 🏺️ The rest tessellation of a listed volume within a deviation in metres. */
function restOf(cache: Cache, chordM: number): readonly Rest[] {
  const known = cache.meshes.get(chordM);
  if (known !== undefined) return known;
  const made = cache.shown.map((solid): Rest => {
    const joints = jointsOf(solid);
    const kernel = solidOf(solid, cache.of.get(solid.id)!.id);
    const geometry = tessellateWithin(kernel, chordM, joints.length > 0 ? cache.world.get(solid.bone)! : IDENTITY);
    return { solid, surface: cache.of.get(solid.id)!, positions: Float64Array.from(geometry.positions), indices: Uint32Array.from(geometry.indices), joints };
  });
  cache.meshes.set(chordM, made);
  return made;
}

/** 🐝 The surfaces of the list of a mode at a denominator, in order of first use (the base surfaces of the looks). */
export const surfacesAt = (asset: Asset, denominator: number, mode: Mode = "body"): readonly Surface[] => listedOf(asset, denominator, mode).surfaces;

/** 🧊️ The solids of the list of a mode at a denominator. */
export const solidsAt = (asset: Asset, denominator: number, mode: Mode = "body"): readonly ListSolid[] => listedOf(asset, denominator, mode).shown;

const GLYPH_HIDDEN = 1e-4;

/** 🦉 Poses the volume of an asset by the bone placements of one frame (and the glyph slots of that frame) into one soup. `denominator` names the authored scale whose list of `mode` is drawn and sets the tessellation; `enlargement` is how much the projection stretches a length onto the paper at most (the camera's normalisation). */
export function poseSoup(asset: Asset, frame: FrameData, slots: ReadonlyMap<Slug, Slot>, denominator: number, mode: Mode = "body", enlargement = 1): Soup {
  const cache = listedOf(asset, denominator, mode);
  const chordM = qualityAt(denominator).chordM / enlargement;
  const posed: Node[] = cache.nodes.map((node) => {
    const local = frame.locals[node.id]!;
    return { ...node, translation: [...local.translation], rotation: [...local.rotation] };
  });
  const world = restWorldMatrices(posed);
  const mm = denominator / 1000;
  const pieces: { id: Slug; part: Omit<Part, "first" | "count">; positions: Float64Array; indices: Uint32Array; move: (out: Float64Array) => void }[] = [];
  for (const rest of restOf(cache, chordM)) {
    const { solid, surface, positions, indices, joints } = rest;
    let blend: M4;
    if (joints.length > 0) {
      blend = new Array<number>(16).fill(0);
      for (const joint of joints) {
        const m = multiply4(world.get(joint.bone)!, cache.inverse.get(joint.bone)!);
        for (let i = 0; i < 16; i++) blend[i]! += joint.weight * m[i]!;
      }
    } else blend = world.get(solid.bone)!;
    const matrix = blend;
    pieces.push({
      id: solid.id,
      part: { id: solid.id, kind: "solid", bone: solid.bone, role: solid.role, tone: solid.tone, regions: surface.regions, surface, material: surface.id, solid },
      positions,
      indices,
      move: (out) => {
        for (let i = 0; i < positions.length; i += 3) {
          const p = transformPoint(matrix, [positions[i]!, positions[i + 1]!, positions[i + 2]!]);
          out[i] = p[0];
          out[i + 1] = p[1];
          out[i + 2] = p[2];
        }
      },
    });
  }
  for (const [root, slot] of slots) {
    const made = glyphOf(root, slot, paperSizing(mm), frame.glyphs);
    const rootNode = made.nodes.find((n) => n.id === root)!;
    if (rootNode.scale[0]! < GLYPH_HIDDEN) continue;
    const glyphWorld = restWorldMatrices(made.nodes);
    for (const solid of made.solids) {
      const node = made.nodes.find((n) => n.id === solid.node)!;
      if (node.scale[0]! < GLYPH_HIDDEN || node.scale[1]! < GLYPH_HIDDEN || node.scale[2]! < GLYPH_HIDDEN) continue;
      const key = `${solid.id}|${mm}|${chordM}`;
      let geometry = GLYPHS.get(key);
      if (geometry === undefined) {
        const g = tessellateWithin(solid, chordM);
        geometry = { positions: Float64Array.from(g.positions), indices: Uint32Array.from(g.indices) };
        if (GLYPHS.size >= GLYPH_CACHE_LIMIT) GLYPHS.delete(GLYPHS.keys().next().value!);
        GLYPHS.set(key, geometry);
      }
      const matrix = glyphWorld.get(solid.node)!;
      const positions = geometry.positions;
      pieces.push({
        id: solid.id,
        part: { id: solid.id, kind: "glyph", bone: null, role: "detail", tone: 0, regions: [], surface: null, material: solid.material, solid: null },
        positions,
        indices: geometry.indices,
        move: (out) => {
          for (let i = 0; i < positions.length; i += 3) {
            const p = transformPoint(matrix, [positions[i]!, positions[i + 1]!, positions[i + 2]!]);
            out[i] = p[0];
            out[i + 1] = p[1];
            out[i + 2] = p[2];
          }
        },
      });
    }
  }
  let vertexCount = 0;
  let indexCount = 0;
  for (const p of pieces) {
    vertexCount += p.positions.length / 3;
    indexCount += p.indices.length;
  }
  const vertices = new Float64Array(vertexCount * 3);
  const indices = new Uint32Array(indexCount);
  const part = new Uint32Array(indexCount / 3);
  const parts: Part[] = [];
  let vertexAt = 0;
  let indexAt = 0;
  for (const piece of pieces) {
    const count = piece.indices.length;
    const out = new Float64Array(piece.positions.length);
    piece.move(out);
    vertices.set(out, vertexAt * 3);
    for (let i = 0; i < count; i++) indices[indexAt + i] = piece.indices[i]! + vertexAt;
    part.fill(parts.length, indexAt / 3, (indexAt + count) / 3);
    parts.push({ ...piece.part, first: indexAt / 3, count: count / 3 });
    vertexAt += piece.positions.length / 3;
    indexAt += count;
  }
  return { vertices, indices, part, parts };
}

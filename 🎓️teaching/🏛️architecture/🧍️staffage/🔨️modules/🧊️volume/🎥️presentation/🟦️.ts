/** 🎥️ How an asset on a site presents itself in 3D, like an architectural model: the camera frames what is built and lets the site run out of the picture, looks at the most glazed side turned a little towards the next one (or at `presentation.viewAzimuthDeg`), and the sun stands high at the upper left of that first view, fixed in the model. An asset without a solid of the role `ground` has no site and keeps the viewer's defaults.
 *
 * Azimuths are degrees from straight ahead (+Z) towards the asset's left (+X), the yaw of the viewer's orbit camera.
 * @see ../../../🧬️schema/🟦️.ts — `Presentation` */
import type { Asset, Slug, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { ModelDocument } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { poseModel } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🦴️mechanism/🟦️.ts";
import { MODES, sceneIdOf, type Styling, type Vec3 } from "../../🔗️contracts/🟦️.ts";
import { authoredScales, listOf, styledAt } from "../🧊️solids/🟦️.ts";
import { scopedId } from "../🪪️ids/🟦️.ts";

/** 📦️ The world box of one built solid. */
export type BuiltBox = { readonly min: readonly [number, number, number]; readonly max: readonly [number, number, number]; readonly glazing: boolean };

/** 🧭️ The first view of a site: the solids of the site (not framed), the camera direction in radians and the direction towards the sun. */
export type SitePresentation = { readonly site: ReadonlySet<Slug>; readonly yawRad: number; readonly pitchRad: number; readonly sun: Vec3 };

/** 📐️ The camera pitch of the first view, the turn of the camera off the most glazed side towards the next one, and the azimuth of an unglazed building, all in degrees. */
export const PRESENTATION = { pitchDeg: 27, turnDeg: 35, plainAzimuthDeg: 35 } as const;

/** 🪟️ The azimuth that shows the best front: of the four sides, the one that carries most upright glazing towards the outside, turned by {@link PRESENTATION.turnDeg} towards the more glazed neighbour side. */
export function frontAzimuthDeg(boxes: readonly BuiltBox[]): number {
  const low = [0, 1, 2].map((k) => Math.min(...boxes.map((b) => b.min[k]!))), high = [0, 1, 2].map((k) => Math.max(...boxes.map((b) => b.max[k]!)));
  const sides = [0, 0, 0, 0];
  for (const box of boxes) {
    if (!box.glazing) continue;
    const [dx, dy, dz] = [0, 1, 2].map((k) => box.max[k]! - box.min[k]!) as [number, number, number];
    const axis = dx < dz ? 0 : 2;
    if (dy <= Math.min(dx, dz)) continue;
    const half = (high[axis]! - low[axis]!) / 2;
    const offset = half > 0 ? ((box.min[axis]! + box.max[axis]!) - (low[axis]! + high[axis]!)) / 2 / half : 0;
    const side = axis === 2 ? (offset >= 0 ? 0 : 2) : offset >= 0 ? 1 : 3;
    sides[side]! += dy * Math.max(dx, dz) * offset * offset;
  }
  const main = sides.indexOf(Math.max(...sides));
  if (!(sides[main]! > 0)) return PRESENTATION.plainAzimuthDeg;
  const next = sides[(main + 1) % 4]! >= sides[(main + 3) % 4]! ? 1 : -1;
  const azimuth = main * 90 + next * PRESENTATION.turnDeg;
  return ((azimuth + 540) % 360) - 180;
}

/** ☀️ The direction towards the sun of a first view from `yawRad`: high, at the left of the viewer and on the viewer's side. */
export function sunOf(yawRad: number): Vec3 {
  const back = [Math.sin(yawRad), Math.cos(yawRad)], right = [Math.cos(yawRad), -Math.sin(yawRad)];
  const v = [0.35 * back[0]! - 0.6 * right[0]!, 0.72, 0.35 * back[1]! - 0.6 * right[1]!];
  const length = Math.hypot(v[0]!, v[1]!, v[2]!);
  return { x: v[0]! / length, y: v[1]! / length, z: v[2]! / length };
}

/** 🏷️ The ids, in the multi-scene model of an asset, of the solids of one role in every scene. */
function idsOfRole(asset: Asset, role: VolumeSolid["role"], styling: Styling | undefined): Set<Slug> {
  const ids = new Set<Slug>();
  for (const scale of authoredScales(asset.volumes)) {
    const real = asset.volumes[`${scale}` as "50"];
    if (real.status !== "authored") continue;
    for (const mode of MODES) {
      const styled = mode === "body" && styling !== undefined && authoredScales(styling.rendition.volumes).includes(scale);
      for (const solid of listOf(styled ? styledAt(styling!, scale, asset.id) : real, mode)) if (solid.role === role) ids.add(scopedId(sceneIdOf(scale, mode), solid.id));
    }
  }
  return ids;
}

/** 🏛️ The {@link SitePresentation} of a resolved multi-scene model of an asset, measured on the body scene of `scale`; null when the asset has no site or nothing built. */
export function sitePresentationOf(asset: Asset, document: ModelDocument, scale: number, styling?: Styling): SitePresentation | null {
  const site = idsOfRole(asset, "ground", styling);
  if (site.size === 0) return null;
  const glazing = idsOfRole(asset, "glazing", styling);
  const prefix = `${sceneIdOf(scale, "body")}-`;
  const world = poseModel(document).world;
  const meshes = new Map(document.meshes.map((mesh) => [mesh.id, mesh]));
  const boxes = new Map<Slug, { min: [number, number, number]; max: [number, number, number]; glazing: boolean }>();
  for (const node of document.nodes) {
    const mesh = node.mesh === undefined ? undefined : meshes.get(node.mesh);
    if (mesh === undefined) continue;
    const m = world[node.id]! as ArrayLike<number>;
    for (const primitive of mesh.primitives) {
      if (primitive.mode !== "triangles") continue;
      for (const range of primitive.solids ?? []) {
        if (!range.id.startsWith(prefix) || site.has(range.id)) continue;
        let box = boxes.get(range.id);
        if (box === undefined) boxes.set(range.id, (box = { min: [Infinity, Infinity, Infinity], max: [-Infinity, -Infinity, -Infinity], glazing: glazing.has(range.id) }));
        for (let i = range.first; i < range.first + range.count; i++) {
          const v = primitive.indices[i]! * 3;
          const [x, y, z] = [primitive.positions[v]!, primitive.positions[v + 1]!, primitive.positions[v + 2]!];
          for (let k = 0; k < 3; k++) {
            const at = m[k]! * x + m[4 + k]! * y + m[8 + k]! * z + m[12 + k]!;
            box.min[k] = Math.min(box.min[k]!, at);
            box.max[k] = Math.max(box.max[k]!, at);
          }
        }
      }
    }
  }
  if (boxes.size === 0) return null;
  const yawRad = ((asset.presentation.viewAzimuthDeg ?? frontAzimuthDeg([...boxes.values()])) * Math.PI) / 180;
  return { site, yawRad, pitchRad: (PRESENTATION.pitchDeg * Math.PI) / 180, sun: sunOf(yawRad) };
}

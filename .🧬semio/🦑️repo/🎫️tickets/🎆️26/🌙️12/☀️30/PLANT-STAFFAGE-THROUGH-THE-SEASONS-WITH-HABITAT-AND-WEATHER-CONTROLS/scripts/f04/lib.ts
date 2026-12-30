/** 🧺️ Shared pieces of the finisher f04: tissues picked solid by solid, and young foliage as small bodies at the shoots.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Tissue } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { Text, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, cross, depthIn, GOLDEN, mul, rnd, SCALES, stepped, UP, type Dress, type Plant, type Scale, type Site, type Vec } from "../kit/🟦️.ts";

/** 🧫️ A tissue of the solids of the given materials that `pick` chooses by id, named whole (`id$`) over all scales, so that parts of one crown can colour and fall at their own pace. A material the asset itself has no solid of (the shade foliage only style renditions draw) is looked up in the renditions, whose solids the engine could not relate to an asset solid otherwise. */
export function tissueOf(plant: Plant, id: string, title: Text, materials: readonly string[], pick: (solid: string) => boolean, pivot: "centre" | "base" = "centre"): Tissue {
  const ids = new Set<string>();
  const own = new Set<string>();
  for (const s of SCALES) {
    const volume = plant.asset.volumes[`${s}`];
    if (volume.status !== "authored") continue;
    for (const solid of volume.body) {
      own.add(solid.material);
      if (materials.includes(solid.material) && pick(solid.id)) ids.add(`${solid.id}$`);
    }
  }
  const styles = join(plant.folder, "🎭️styles");
  if (materials.some((material) => !own.has(material)) && existsSync(styles)) for (const style of readdirSync(styles)) {
    const file = join(styles, style, "🔣️.json");
    if (!existsSync(file)) continue;
    const volumes = (JSON.parse(readFileSync(file, "utf8")) as { rendition: { volumes: Record<string, { body?: { id: string; material: string }[] }> } }).rendition.volumes;
    for (const volume of Object.values(volumes)) for (const solid of volume.body ?? []) if (!own.has(solid.material) && materials.includes(solid.material) && pick(solid.id)) ids.add(`${solid.id}$`);
  }
  return { id, title, materials: [...materials], ids: [...ids].sort(), pivot };
}

/** 🖌️ The drawn marks of the asset that carry neither region nor material (leaf marks, strand lines) and that `pick` chooses by id, named whole (`id$`) over all scales and views: the `strokes` of a tissue, so that the marks go with its solids. */
export function marksOf(plant: Plant, pick: (shape: string) => boolean): string[] {
  const ids = new Set<string>();
  for (const s of SCALES) {
    const drawing = plant.asset.representations[`${s}`];
    if (drawing.status === "authored") for (const view of Object.values(drawing.geometry)) for (const shape of view) if (shape.region === undefined && shape.material === undefined && pick(shape.id)) ids.add(`${shape.id}$`);
  }
  return [...ids].sort();
}

/** 🎲️ The group 0 to `groups` − 1 a solid id falls in by chance, the same at every scale. */
export const lot = (seed: string, id: string, groups: number): number => Math.min(groups - 1, Math.floor(rnd(`${seed}/${id}`) * groups));

/** 🥬️ Tufts of young foliage: one flattened body of `lengthM` by `widthM` a place, its foot sunk in the shoot and its length along the direction the place points, hanging by `hang` (0 as it points, 1 plumb); the single leaf of a tree is below what its drawing shows, the tuft is what reads. */
export function tufts(plant: Plant, _scale: Scale, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly widthM: number; readonly hang?: number; readonly flat?: number }): VolumeSolid[] {
  return sites.map((site, i) => {
    const vary = 0.8 + 0.4 * rnd(`${site.key}/tuft`);
    const hang = spec.hang ?? 0;
    const along = add(mul(site.out, 1 - hang), mul([0, -1, 0], hang));
    const size = Math.hypot(along[0], along[1], along[2]) || 1;
    const d = mul(along, 1 / size);
    return blob(plant, site.bone, add(site.p, mul(d, spec.lengthM * vary * 0.42)), d, UP, [(spec.lengthM * vary) / 2, (spec.widthM * vary) / 2, (spec.widthM * vary * (spec.flat ?? 0.7)) / 2], spec, i + 1);
  });
}

/** 🍂️ Fallen leaves as they lie: `handfuls` loose groups of two to five flat leaves of `leafM` by `widthM` spread by chance over the disc of `radiusM` about `centre` (default the foot of the crown axis), thinner towards its rim; the leaves of a handful lie about a point of their own, turned by the golden angle from one to the next, so that neither rings nor rows show. One solid a handful, of the role `ground`, on the root bone. */
export function scatter(plant: Plant, scale: Scale, spec: Dress & { readonly radiusM: number; readonly handfuls: number; readonly leafM: number; readonly widthM: number; readonly centre?: Vec; readonly thicknessM?: number }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  const frame = plant.frames[bone]!;
  const centre: Vec = spec.centre ?? [plant.crown.centre[0], 0, plant.crown.centre[2]];
  const thick = spec.thicknessM ?? 0.002;
  const leaf = Math.max(spec.leafM, 0.24 * scale / 1000);
  const wide = Math.max(spec.widthM, 0.24 * scale / 1000) * (spec.leafM >= leaf ? 1 : leaf / spec.leafM);
  return Array.from({ length: spec.handfuls }, (_, i) => {
    const key = `${spec.prefix}/handful/${i}`;
    const [reach, about] = [spec.radiusM * ((i + rnd(`${key}/reach`)) / spec.handfuls) ** 0.62, i * GOLDEN + 2 * rnd(`${key}/about`)];
    const heart = add(centre, [reach * Math.cos(about), thick / 2, reach * Math.sin(about)]);
    const yaw = rnd(`${key}/yaw`) * 6.283;
    const lay: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    const off = leaf * (0.45 + 0.7 * rnd(`${key}/off`));
    const at = add(heart, [off * Math.cos(yaw * 2.3), 0, off * Math.sin(yaw * 2.3)]);
    return { ...blob(plant, bone, at, lay, cross(lay, UP), [leaf / 2, Math.min(wide, leaf) / 2, thick / 2], { ...spec, role: spec.role ?? "ground" }, i + 1), repeat: stepped(frame, 2 + Math.floor(3.99 * rnd(`${key}/count`)), heart, UP, GOLDEN * (0.8 + 0.4 * rnd(`${key}/turn`))) };
  });
}

/** 🫀️ The crown masses that hold wood at the finest scale: the ids of the masses of 1:50 that have a point of the axes `wood` (limbs of the asset and grown twigs) inside them. Such a mass hangs on the plant by itself; the others only lean on their neighbours and must leave before them and come after them, or they hang in the air. Coarser scales, with fewer twigs, follow the finest. */
export function held(plant: Plant, wood: readonly { readonly path: readonly Vec[] }[]): Set<string> {
  const points = wood.flatMap((axis) => axis.path.flatMap((p, i) => (i === 0 ? [p] : [mul(add(axis.path[i - 1]!, p), 0.5), p])));
  return new Set(plant.levels[50].masses.filter((mass) => points.some((p) => depthIn(mass, p) <= 0.92)).map((mass) => mass.id));
}

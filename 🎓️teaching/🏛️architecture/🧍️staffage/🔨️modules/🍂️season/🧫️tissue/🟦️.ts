/** 🧫️ Which tissue a solid or a drawn shape belongs to, and the rank that decides which solids of a thinned tissue stay.
 *
 * @see ../../../🧬️schema/🍂️season/🟦️.ts — `Tissue`
 */
import type { Shape, Slug, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { Tissue } from "../../../🧬️schema/🍂️season/🟦️.ts";

const starts = (id: string, prefixes: readonly string[] | undefined): boolean => prefixes !== undefined && prefixes.some((prefix) => (prefix.endsWith("$") ? id === prefix.slice(0, -1) : id.startsWith(prefix)));

/** 🧪️ Whether a solid belongs to a tissue: its material is one of the tissue's and, when the tissue names `ids`, its id starts with one of them. */
export const holdsSolid = (tissue: Tissue, solid: Pick<VolumeSolid, "id" | "material">): boolean => tissue.materials.includes(solid.material) && (tissue.ids === undefined || starts(solid.id, tissue.ids));

/** 🔎️ The tissue of a solid; tissues are disjoint, so the first is the only one. */
export const tissueOfSolid = (tissues: readonly Tissue[], solid: Pick<VolumeSolid, "id" | "material">): Tissue | undefined => tissues.find((tissue) => holdsSolid(tissue, solid));

/** 👪️ A solid of the asset a stand-in can take after: its material, the middle of its extent in the world and its tissue. */
export type Kin = { readonly material: Slug; readonly bone: Slug; readonly at: readonly [number, number, number]; readonly size: number; readonly tissue?: Tissue };

/** 📐️ How many times larger or smaller a solid may be than the one it takes after. */
export const KIN_SIZES = 3;

/** 👪️ The tissue of a rendition solid that no tissue names, though one claims its material: that of the nearest solid of the asset in that material and of a comparable size (a stem takes after no twig), sought on its own bone first. A solid lying on wood of no tissue at least as large as itself on its bone is of none (bark marks stay with their stem); where every solid of the material is of a tissue, one of no comparable size takes after the nearest of any size, so no mass outlives the foliage it stands for. */
export function kinOf(kin: readonly Kin[], { material, bone }: { readonly material: Slug; readonly bone: Slug }, at: readonly [number, number, number], size: number): Tissue | undefined {
  const same = kin.filter((entry) => entry.material === material);
  const near = same.filter((entry) => entry.bone === bone);
  if (near.some((entry) => entry.tissue === undefined && entry.size >= size)) return undefined;
  const far = (entry: Kin): number => Math.hypot(entry.at[0] - at[0], entry.at[1] - at[1], entry.at[2] - at[2]);
  const nearest = (entries: readonly Kin[]): Kin | undefined => entries.reduce<Kin | undefined>((found, entry) => (found === undefined || far(entry) < far(found) ? entry : found), undefined);
  const alike = (entries: readonly Kin[]): Kin | undefined => nearest(entries.filter((entry) => entry.size <= size * KIN_SIZES && entry.size * KIN_SIZES >= size));
  const found = alike(near) ?? alike(same) ?? (same.every((entry) => entry.tissue !== undefined) ? (nearest(near) ?? nearest(same)) : undefined);
  return found?.tissue;
}

/** 🍃️ The solids a rendition solid of a material can take after: those of the asset as they are, or, for a leaf or flower material no solid of the asset wears, all its foliage as if in that material, so a rendition painted in a second leaf tone still follows the crown. */
export const standingFor = <Entry extends { readonly material: Slug }>(kin: readonly Entry[], material: Slug, leafy: ReadonlySet<Slug>): readonly (Omit<Entry, "material"> & { readonly material: Slug })[] => (!leafy.has(material) || kin.some((entry) => entry.material === material) ? kin : kin.filter((entry) => leafy.has(entry.material)).map((entry) => ({ ...entry, material })));

/** ✏️ The tissue of a drawn shape whose material is `material`: first by the `strokes` prefixes, then by material or region. Where several tissues share the material, the one whose `ids` prefix the shape id wins, else the one without `ids`; a tissue with `ids` alone claims a shape of another id only when `whole` says no solid of its material lies outside it. */
export function tissueOfShape(tissues: readonly Tissue[], shape: Pick<Shape, "id" | "region" | "regions">, material: Slug | undefined, whole: (tissue: Tissue) => boolean = () => false): Tissue | undefined {
  const stroked = tissues.find((tissue) => starts(shape.id, tissue.strokes));
  if (stroked !== undefined) return stroked;
  const regions = [...(shape.region === undefined ? [] : [shape.region]), ...(shape.regions ?? [])];
  const byMaterial = material === undefined ? [] : tissues.filter((tissue) => tissue.materials.includes(material));
  const bound = byMaterial.length > 0 ? byMaterial : tissues.filter((tissue) => tissue.regions?.some((region) => regions.includes(region)));
  return bound.find((tissue) => starts(shape.id, tissue.ids)) ?? bound.find((tissue) => tissue.ids === undefined) ?? bound.find(whole);
}

/** 🫀️ The key of the organ a solid or stroke is a piece of, within its bone and its tissue or part: the name of an `organ-<name>` tag, else its id after the first word (`spike-27` and `stalk-27` are organ `27`), the whole id when it has one word only. */
export function organKeyOf({ id, tags }: { readonly id: Slug; readonly tags?: readonly Slug[] }): string {
  const tag = tags?.find((entry) => entry.startsWith("organ-"));
  return tag === undefined ? id.slice(id.indexOf("-") + 1) : `#${tag.slice("organ-".length)}`;
}

/** 🦴️ The key of the organ of a solid in a tissue: {@link organKeyOf}, without a trailing segment number when the organs of the tissue are segmented. */
const keyIn = (solid: { readonly id: Slug; readonly tags?: readonly Slug[] }, segmented: boolean): string => (segmented ? organKeyOf(solid).replace(/-\d+$/u, "") : organKeyOf(solid));

/** 🫁️ One organ: the solids of a tissue or part that keep, leave and scale together. `name` ranks it (the id of a lone solid, else bone and key). */
export type Organ<S> = { readonly name: string; readonly bone: Slug; readonly key: string; readonly solids: readonly S[] };

/** 🧺️ The organs of the solids of one tissue or part, in the order of their first solid; `segmented` as in {@link Tissue}. */
export function organsOf<S extends Pick<VolumeSolid, "id" | "bone" | "tags">>(solids: readonly S[], segmented = false): readonly Organ<S>[] {
  const groups = new Map<string, S[]>();
  for (const solid of solids) {
    const at = `${solid.bone}\n${keyIn(solid, segmented)}`;
    const group = groups.get(at);
    if (group === undefined) groups.set(at, [solid]);
    else group.push(solid);
  }
  return [...groups].map(([at, group]) => ({ name: group.length === 1 ? group[0]!.id : at, bone: group[0]!.bone, key: keyIn(group[0]!, segmented), solids: group }));
}

/** #️⃣ FNV-1a over the UTF-16 units of a text, finished with an avalanche, as an unsigned 32-bit number. */
export function hashOf(text: string): number {
  let hash = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 0x01000193);
  hash = Math.imul(hash ^ (hash >>> 16), 0x85ebca6b);
  hash = Math.imul(hash ^ (hash >>> 13), 0xc2b2ae35);
  return (hash ^ (hash >>> 16)) >>> 0;
}

/** 🎲️ The rank of every id of a group, evenly spread over 0..1 in the order of the hashes: of `n` ids the rank of the k-th is `(k + ½) / n`, so the ids below a share are `share · n` of them, rounded, and a falling share drops a nested set. */
export function ranksOf(ids: readonly string[]): ReadonlyMap<string, number> {
  const ordered = ids.map((id) => [hashOf(id), id] as const).sort((a, b) => a[0] - b[0] || (a[1] < b[1] ? -1 : 1));
  return new Map(ordered.map(([, id], k) => [id, (k + 0.5) / ordered.length]));
}

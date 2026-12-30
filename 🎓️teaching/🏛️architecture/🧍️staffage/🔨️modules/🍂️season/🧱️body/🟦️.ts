/** 🧱️ The body of one scale in a season: the organs of every tissue thinned, resized and dressed, and the organs of the parts the state shows. An organ keeps, leaves and scales as one about one pivot.
 *
 * @see ../🧫️tissue/🟦️.ts — membership and rank
 * @see ../🧊️solids/🟦️.ts — resizing about a pivot
 */
import type { Slug, Vector3, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { Part, Tissue } from "../../../🧬️schema/🍂️season/🟦️.ts";
import type { qualityOf } from "../../🧊️volume/⏱️job/🟦️.ts";
import { repaintedFrom } from "../../🧊️volume/🥽️posed/🟦️.ts";
import type { Appearance } from "../🎚️state/🟦️.ts";
import { axisOf, girthed, inherit, measureOf, resized, type Axis } from "../🧊️solids/🟦️.ts";
import { organKeyOf, organsOf, ranksOf, tissueOfSolid, type Organ } from "../🧫️tissue/🟦️.ts";

/** 👕️ A solid with its own material replaced; a rendition also repaints the swatch. */
export type Redress<S extends VolumeSolid> = (solid: S, material: Slug) => S;

/** 🌳️ The body of a scale in a state: its solids, the authored ids that are gone, the tissue of every authored solid, the part of every added one, and whether anything differs from the authored body. */
export type SeasonedBody<S extends VolumeSolid = VolumeSolid> = {
  readonly body: readonly S[];
  readonly solids: ReadonlyMap<Slug, S>;
  readonly removed: ReadonlySet<Slug>;
  readonly tissueOf: ReadonlyMap<Slug, Tissue>;
  readonly added: readonly { readonly part: Part; readonly solid: S }[];
  readonly changed: boolean;
  readonly organs: ReadonlyMap<string, KeptOrgan>;
};

/** 🌿️ An organ that stays: its factor of size, the pivot it is scaled about in the frame of its bone, its factor of girth with the line it keeps, and the ids of its solids. */
export type KeptOrgan = { readonly size: number; readonly pivot: Vector3; readonly girth: number; readonly axis: Axis; readonly ids: readonly Slug[] };

/** 🔑️ The key of an organ in {@link SeasonedBody.organs}: its tissue or part, its bone and its key. */
export const organAt = (owner: Slug, bone: Slug, key: string): string => `${owner}\n${bone}\n${key}`;

type Members<S> = { readonly tissueOf: ReadonlyMap<Slug, Tissue>; readonly organOf: ReadonlyMap<Slug, Organ<S>>; readonly ranks: ReadonlyMap<string, number> };

const PARTS = new WeakMap<readonly VolumeSolid[], Members<VolumeSolid>>();
const MEMBERS = new WeakMap<readonly VolumeSolid[], WeakMap<readonly Tissue[], Members<VolumeSolid>>>();
const PIVOTS = new WeakMap<Organ<VolumeSolid>, Partial<Record<"centre" | "base", Vector3>>>();

function grouped<S extends VolumeSolid>(groups: Iterable<readonly [Tissue | undefined, readonly S[]]>, organOf: Map<Slug, Organ<S>>, ranks: Map<string, number>): void {
  for (const [tissue, solids] of groups) {
    const organs = organsOf(solids, tissue?.segmented);
    for (const organ of organs) for (const solid of organ.solids) organOf.set(solid.id, organ);
    for (const [name, rank] of ranksOf(organs.map((organ) => organ.name))) ranks.set(name, rank);
  }
}

/** 🧫️ The tissue and the organ of every solid of a body, with the rank of every organ within its tissue. */
export function membersOf<S extends VolumeSolid>(solids: readonly S[], tissues: readonly Tissue[], kin: (solid: S) => Tissue | undefined = () => undefined): Members<S> {
  let by = MEMBERS.get(solids);
  if (by === undefined) MEMBERS.set(solids, (by = new WeakMap()));
  let members = by.get(tissues) as Members<S> | undefined;
  if (members === undefined) {
    const tissueOf = new Map<Slug, Tissue>();
    const groups = new Map<Tissue, S[]>();
    for (const solid of solids) {
      const tissue = tissueOfSolid(tissues, solid) ?? kin(solid);
      if (tissue === undefined) continue;
      tissueOf.set(solid.id, tissue);
      const group = groups.get(tissue);
      if (group === undefined) groups.set(tissue, [solid]);
      else group.push(solid);
    }
    const organOf = new Map<Slug, Organ<S>>();
    const ranks = new Map<string, number>();
    grouped(groups, organOf, ranks);
    by.set(tissues, (members = { tissueOf, organOf, ranks }) as Members<VolumeSolid>);
  }
  return members;
}

/** 🌼️ The organs of the solids of one part at one scale, with their ranks. */
export function partMembersOf<S extends VolumeSolid>(solids: readonly S[]): Members<S> {
  let members = PARTS.get(solids) as Members<S> | undefined;
  if (members === undefined) {
    const organOf = new Map<Slug, Organ<S>>();
    const ranks = new Map<string, number>();
    grouped([[undefined, solids]], organOf, ranks);
    PARTS.set(solids, (members = { tissueOf: new Map(), organOf, ranks }) as Members<VolumeSolid>);
  }
  return members;
}

/** 📍️ The pivot of an organ: `centre` the centroid of the surfaces of its solids, `base` its point nearest the bone axis. */
export function pivotOf<S extends VolumeSolid>(organ: Organ<S>, pivot: "centre" | "base", quality: ReturnType<typeof qualityOf>): Vector3 {
  let made = PIVOTS.get(organ);
  if (made === undefined) PIVOTS.set(organ, (made = {}));
  const hit = made[pivot];
  if (hit !== undefined) return hit;
  const measures = organ.solids.map((solid) => measureOf(solid, quality));
  if (pivot === "base") return (made.base = measures.map((m) => m.base).sort((a, b) => a[1] * a[1] + a[2] * a[2] - (b[1] * b[1] + b[2] * b[2]) || a[0] - b[0])[0]!);
  const area = measures.reduce((sum, m) => sum + m.area, 0);
  if (!(area > 0) || measures.length === 1) return (made.centre = measures[0]!.centre);
  return (made.centre = [0, 1, 2].map((d) => measures.reduce((sum, m) => sum + m.centre[d]! * m.area, 0) / area) as unknown as Vector3);
}

const AXES = new WeakMap<Organ<VolumeSolid>, Axis>();
const ON_AXIS: Axis = [0, 0];

/** 🧭️ The line the girth of an organ keeps in an appearance, after its size has moved it about its pivot. */
function lineOf<S extends VolumeSolid>(organ: Organ<S>, look: Appearance, pivot: Vector3, quality: ReturnType<typeof qualityOf>): Axis {
  if (look.girth === 1) return ON_AXIS;
  let own = AXES.get(organ);
  if (own === undefined) AXES.set(organ, (own = axisOf(organ.solids.map((solid) => measureOf(solid, quality)))));
  return look.size === 1 || own === ON_AXIS || (own[0] === 0 && own[1] === 0) ? own : [pivot[1] + look.size * (own[0] - pivot[1]), pivot[2] + look.size * (own[1] - pivot[2])];
}

/** 🗄️ How many forms of one solid are kept in each of the two ways it varies (size and girth; paint). */
export const KEPT_FORMS = 12;

const SIZED = new WeakMap<VolumeSolid, Map<string, VolumeSolid>>();
const PAINTED = new WeakMap<VolumeSolid, Map<string, VolumeSolid>>();

function formOf<S extends VolumeSolid>(forms: WeakMap<VolumeSolid, Map<string, VolumeSolid>>, solid: S, key: string, make: () => S): S {
  let kept = forms.get(solid);
  if (kept === undefined) forms.set(solid, (kept = new Map()));
  let form = kept.get(key) as S | undefined;
  if (form !== undefined) kept.delete(key);
  else form = make();
  kept.set(key, form);
  if (kept.size > KEPT_FORMS) kept.delete(kept.keys().next().value!);
  return form;
}

/** 🎨️ A solid in the paint another one of the same source wears: the same object for the same paint, sharing the geometry of the source. */
export function paintedAs<S extends VolumeSolid>(source: S, painted: S): S {
  return formOf(PAINTED, source, `${painted.material}|${painted.swatch ?? ""}`, () => {
    repaintedFrom(source, painted);
    return painted;
  });
}

/** 👗️ One solid of an organ in an appearance: resized about the pivot of the organ, thickened across the line of the organ and dressed, the same object when none of it changes it and for the same appearance again. */
function worn<S extends VolumeSolid>(solid: S, look: Appearance, pivot: Vector3, line: Axis, quality: ReturnType<typeof qualityOf>, redress: Redress<S>): S {
  const formed =
    look.size === 1 && look.girth === 1
      ? solid
      : formOf(SIZED, solid, `${look.size} ${look.size === 1 ? "" : pivot.join(" ")} ${look.girth} ${look.girth === 1 ? "" : line.join(" ")}`, () => {
          if (look.size !== 1) measureOf(solid, quality);
          const sized = look.size === 1 ? solid : resized(solid, look.size, pivot);
          if (sized !== solid) inherit(solid, sized, look.size, pivot);
          return look.girth === 1 ? sized : girthed(sized, look.girth, line, quality);
        });
  const material = look.dress(solid.material);
  return material === solid.material ? formed : paintedAs(formed, redress(formed, material));
}

/** 🚮️ The smallest size a solid is kept at. */
export const SMALLEST_SIZE = 0.02;

const ORIGIN: Vector3 = [0, 0, 0];

/** 🌱️ The body of a scale in a state. `solids` are the authored ones, `parts` the parts of the season with their solids at this scale; `attached` gives the point a part organ hangs at, its `base` pivot when it has one; `floating` names those of the parts only the weather adds that reach nothing of the rest, which are left out (snow lies on what is there). */
export function seasonBody<S extends VolumeSolid>(solids: readonly S[], parts: readonly { readonly part: Part; readonly solids: readonly S[] }[], tissues: readonly Tissue[], looks: { readonly tissues: ReadonlyMap<Slug, Appearance>; readonly parts: ReadonlyMap<Slug, Appearance> }, quality: ReturnType<typeof qualityOf>, redress: Redress<S>, attached: (organ: Organ<S>) => Vector3 | undefined = () => undefined, kin?: (solid: S) => Tissue | undefined, floating?: (firm: readonly S[], loose: readonly S[]) => ReadonlySet<Slug>): SeasonedBody<S> {
  const { tissueOf, organOf, ranks } = membersOf(solids, tissues, kin);
  const body: S[] = [];
  const kept = new Map<Slug, S>();
  const removed = new Set<Slug>();
  const organs = new Map<string, KeptOrgan>();
  let changed = false;
  for (const solid of solids) {
    const tissue = tissueOf.get(solid.id);
    if (tissue === undefined) {
      body.push(solid);
      kept.set(solid.id, solid);
      continue;
    }
    const look = looks.tissues.get(tissue.id)!;
    const organ = organOf.get(solid.id)!;
    if (look.size < SMALLEST_SIZE || ranks.get(organ.name)! >= look.share) {
      removed.add(solid.id);
      changed = true;
      continue;
    }
    const pivot = look.size === 1 ? ORIGIN : pivotOf(organ, tissue.pivot, quality);
    const line = lineOf(organ, look, pivot, quality);
    const now = worn(solid, look, pivot, line, quality, redress);
    changed ||= now !== solid;
    body.push(now);
    kept.set(now.id, now);
    if (organ.solids[0] === solid) {
      const entry = { size: look.size, pivot, girth: look.girth, axis: line, ids: organ.solids.map((member) => member.id) };
      for (const member of organ.solids) organs.set(organAt(tissue.id, organ.bone, organKeyOf(member)), entry);
    }
  }
  const added: { part: Part; solid: S }[] = [];
  for (const { part, solids: own } of parts) {
    const look = looks.parts.get(part.id);
    if (look === undefined || look.share <= 0 || look.size < SMALLEST_SIZE) continue;
    const members = partMembersOf(own);
    for (const solid of own) {
      const organ = members.organOf.get(solid.id)!;
      if (members.ranks.get(organ.name)! >= look.share) continue;
      const pivot = look.size === 1 ? ORIGIN : ((part.pivot === "base" ? attached(organ) : undefined) ?? pivotOf(organ, part.pivot, quality));
      const line = lineOf(organ, look, pivot, quality);
      const now = worn(solid, look, pivot, line, quality, redress);
      body.push(now);
      kept.set(now.id, now);
      added.push({ part, solid: now });
      if (organ.solids[0] === solid) organs.set(organAt(part.id, organ.bone, organ.key), { size: look.size, pivot, girth: look.girth, axis: line, ids: organ.solids.map((entry) => entry.id) });
      changed = true;
    }
  }
  const snowed = new Set(added.flatMap(({ part, solid }) => (looks.parts.get(part.id)?.weather === true ? [solid.id] : [])));
  if (floating === undefined || snowed.size === 0) return { body: changed ? body : solids, solids: kept, removed, tissueOf, added, changed, organs };
  const loose = floating(body.filter((solid) => !snowed.has(solid.id)), body.filter((solid) => snowed.has(solid.id)));
  for (const [key, organ] of organs) if (organ.ids.some((id) => loose.has(id))) organs.delete(key);
  for (const id of loose) kept.delete(id);
  return { body: body.filter((solid) => !loose.has(solid.id)), solids: kept, removed, tissueOf, added: added.filter(({ solid }) => !loose.has(solid.id)), changed, organs };
}

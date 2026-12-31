/** ✏️ The drawings of a seasoned scale. A shape of an unchanged tissue stays as authored, a dressed one takes the new paint, a `body` shape names the solids that are left, and what an authored outline cannot follow (a thinned, resized or absent tissue, the parts) is drawn from the body itself: `body` shapes per bone, paint and depth, set between the authored shapes by the true depth of their solids.
 *
 * @see ../🧱️body/🟦️.ts — the solids drawn
 * @see ../../🧮️evaluation/🟦️.ts — `restShapeDepth`
 */
import type { Asset, PlanarViewpoint, Shape, Slug, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { PartStrokes, Tissue } from "../../../🧬️schema/🍂️season/🟦️.ts";
import { flattenGeometry, restShapeDepth } from "../../🧮️evaluation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE } from "../../🖨️representation/🧾️profiles/🟦️.ts";
import type { qualityOf } from "../../🧊️volume/⏱️job/🟦️.ts";
import type { Frame3 } from "../../🦴️rig/🟦️.ts";
import type { Appearance } from "../🎚️state/🟦️.ts";
import { organAt, type KeptOrgan, type SeasonedBody } from "../🧱️body/🟦️.ts";
import { measureOf } from "../🧊️solids/🟦️.ts";
import { Stack, sceneIn, type Layer, type Scene } from "../🔭️standing/🟦️.ts";
import { hashOf, organKeyOf, tissueOfShape } from "../🧫️tissue/🟦️.ts";

/** 🖌️ The fields of a shape that say what it is painted with. */
export type ShapePaint = Partial<Pick<Shape, "material" | "swatch">>;

/** 🗺️ How the drawings of an asset or a rendition are read and painted. */
export type Painting<S extends VolumeSolid> = {
  readonly materialOf: (shape: Shape) => Slug | undefined;
  readonly paintOf: (solid: S) => ShapePaint;
  readonly repaint: (shape: Shape, material: Slug) => ShapePaint;
  readonly fallbackOf?: (shape: Shape, claimed: Tissue | undefined, gone?: ReadonlySet<Slug>) => Slug | undefined;
};

/** 📦️ What the drawings of one scale are made from. */
export type DrawingContext<S extends VolumeSolid> = {
  readonly asset: Asset;
  readonly denominator: 50 | 100 | 200 | 500;
  readonly quality: ReturnType<typeof qualityOf>;
  readonly frames: Readonly<Record<Slug, Frame3>>;
  readonly authored: readonly S[];
  readonly tissues: readonly Tissue[];
  readonly looks: ReadonlyMap<Slug, Appearance>;
  readonly body: SeasonedBody<S>;
  readonly strokes: (part: Slug) => PartStrokes | undefined;
  readonly painting: Painting<S>;
  readonly leafy: ReadonlySet<Slug>;
  readonly blades?: ReadonlySet<Slug>;
};

/** 🌾️ How wide a leaf or petal of a rendition must be on paper, in millimetres, to be a surface with an outline; the pens along both edges of a narrower one would fill it. */
export const BLADE_MM = 0.8;

/** 🌾️ The width of a leaf however it lies and bends: half its surface over the diagonal of its box, in metres. */
export function bladeWidth(solid: VolumeSolid, quality: ReturnType<typeof qualityOf>): number {
  const { lo, hi, area } = measureOf(solid, quality);
  return area / (2 * Math.max(Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]), 1e-9));
}

/** 🧵️ Whether a solid is too thin to print as a filled feature at a scale: a declared slender one, or one whose second largest extent lies below the smallest feature of the print profile. Such a solid is drawn as its outline. */
function thin(solid: VolumeSolid, denominator: number, quality: ReturnType<typeof qualityOf>): boolean {
  if (solid.slender === true) return true;
  const { lo, hi } = measureOf(solid, quality);
  const extents = [0, 1, 2].map((d) => hi[d]! - lo[d]!).sort((a, b) => b - a);
  const second = solid.kind === "capsule" ? 2 * Math.max(solid.r0, solid.r1) * Math.max(...(solid.transform?.scale ?? [1, 1, 1])) : extents[1]!;
  return second * 1000 < DEFAULT_PRINT_PROFILE.minFeatureMm * denominator;
}

/** 🪜️ The number of depth slices the added shapes of a bone and paint are sorted into. */
export const DEPTH_SLICES = 12;

type Ranked = { readonly shape: Shape; readonly depth: number; readonly of: readonly Slug[] };

const AUTHORED_DEPTHS = new WeakMap<Shape, Partial<Record<PlanarViewpoint, number>>>();

function authoredDepth<S extends VolumeSolid>(context: DrawingContext<S>, shape: Shape, viewpoint: PlanarViewpoint): number {
  let depths = AUTHORED_DEPTHS.get(shape);
  if (depths === undefined) AUTHORED_DEPTHS.set(shape, (depths = {}));
  return (depths[viewpoint] ??= restShapeDepth(context.asset, shape, viewpoint, { kind: "scale", denominator: context.denominator, requested: context.denominator, exact: true }));
}

const slugOf = (prefix: string, parts: readonly (string | number)[]): Slug => {
  const plain = [prefix, ...parts].join("-");
  return plain.length <= 64 ? plain : `${prefix}-${hashOf(plain).toString(16)}`;
};

const paintKey = (paint: ShapePaint): string => `${paint.material ?? ""}|${paint.swatch ?? ""}`;

const layerOf = (scene: Scene, { shape, depth, of }: Ranked, mark = false): Layer => ({ footprint: scene.footprint(of), depth, ...(shape.role === "ground" ? { floor: true } : {}), ...(mark ? { mark } : {}) });

const byZ = (entries: readonly Ranked[]): Ranked[] => [...entries].sort((a, b) => a.shape.z - b.shape.z);

/** 🧩️ The kept shapes in their order with the added ones set in by what covers what ({@link Stack}), the marks (the new strokes, and the authored lines of the `redrawn` bones) after the surfaces they are drawn on; an added shape takes a `z` between its neighbours. */
function interleave(scene: () => Scene, kept: readonly Ranked[], added: readonly Ranked[], marks: readonly Ranked[], redrawn: ReadonlySet<Slug>): Shape[] {
  const lifted = (entry: Ranked): boolean => !entry.shape.filled && entry.shape.role !== "ground" && entry.shape.kind !== "body" && redrawn.has(entry.shape.bone);
  const below = byZ(kept.filter((entry) => !lifted(entry)));
  const lines = [...byZ(kept.filter(lifted)), ...marks];
  if (added.length + lines.length === 0) return below.map((entry) => entry.shape);
  const stack = new Stack(below.map((entry) => layerOf(scene(), entry)));
  const all = [...below];
  for (const [phase, mark] of [[added, false], [lines, true]] as const)
    for (const entry of [...phase].sort((a, b) => a.depth - b.depth)) {
      stack.add(layerOf(scene(), entry, mark));
      all.push(entry);
    }
  const out: Shape[] = [];
  let under = (below[0]?.shape.z ?? 1) - 1;
  let waiting: Shape[] = [];
  const flush = (over: number): void => {
    waiting.forEach((shape, i) => out.push({ ...shape, z: under + ((over - under) * (i + 1)) / (waiting.length + 1) }));
    waiting = [];
  };
  for (const index of stack.order) {
    const { shape } = all[index]!;
    if (index >= below.length) {
      waiting.push(shape);
      continue;
    }
    flush(shape.z);
    out.push(shape);
    under = shape.z;
  }
  flush(under + 1);
  return out;
}

/** 🖊️ A stroke scaled with its organ. Size is taken about the pivot as the viewpoint sees it: the side elevation draws in the frame of the bone, the front (lateral, up) and the plan (ahead, lateral) in the rest frame of the world. Girth widens the distance from the line the organ keeps as it appears in the view (from its foot when the bone points at the viewer). A stroke of full size and girth is itself; a changed one becomes one polyline per subpath. */
export function scaled(shape: Shape, organ: Pick<KeptOrgan, "size" | "pivot" | "girth" | "axis">, viewpoint: PlanarViewpoint, frames: Readonly<Record<Slug, Frame3>>): Shape[] {
  const { size, girth } = organ;
  if ((size === 1 && girth === 1) || shape.kind === "body" || shape.kind === "member" || shape.kind === "loft") return [shape];
  const { o, u, v, w } = frames[shape.bone]!;
  const paper = (point: readonly number[]): readonly [number, number] => (viewpoint === "front" ? [point[2]!, point[1]!] : [point[0]!, point[2]!]);
  const world = (a: number, b: number, c: number): number[] => [0, 1, 2].map((d) => o[d]! + a * u[d]! + b * v[d]! + c * w[d]!);
  const side = viewpoint === "elevation";
  const [x, y] = side ? [organ.pivot[0], organ.pivot[1]] : paper(world(organ.pivot[0], organ.pivot[1], organ.pivot[2]));
  const foot = side ? ([0, organ.axis[0]] as const) : paper(world(0, organ.axis[0], organ.axis[1]));
  const along = side ? ([1, 0] as const) : paper([u[0]!, u[1]!, u[2]!]);
  const length = Math.hypot(along[0], along[1]);
  const [ax, ay] = length > 1e-6 ? [along[0] / length, along[1] / length] : [0, 0];
  const moved = (point: { readonly x: number; readonly y: number }): readonly [number, number] => {
    const [px, py] = [x + size * (point.x - x), y + size * (point.y - y)];
    if (girth === 1) return [px, py];
    const t = (px - foot[0]) * ax + (py - foot[1]) * ay;
    const [qx, qy] = [foot[0] + t * ax, foot[1] + t * ay];
    return [qx + girth * (px - qx), qy + girth * (py - qy)];
  };
  const { rings, closed } = flattenGeometry(shape);
  const { id, bone, role, z, filled, tone, material, swatch, region, penMm } = shape;
  return rings.map((ring, i): Shape => ({
    id: rings.length === 1 ? id : slugOf(id, [i + 1]),
    bone,
    role,
    z,
    filled,
    tone,
    ...(material === undefined ? {} : { material }),
    ...(swatch === undefined ? {} : { swatch }),
    ...(region === undefined ? {} : { region }),
    ...(penMm === undefined ? {} : { penMm }),
    kind: "poly",
    points: ring.map(moved),
    closed,
  }));
}

/** 🩹️ The material a filled shape without one is painted with, `undefined` where the drawing needs none or has its own. */
function fallbackFor<S extends VolumeSolid>({ painting, body }: DrawingContext<S>, shape: Shape, claimed: Tissue | undefined): Slug | undefined {
  return shape.filled && shape.mask !== true && painting.materialOf(shape) === undefined ? painting.fallbackOf?.(shape, claimed, body.removed) : undefined;
}

/** 🪣️ A shape outside every reshaped tissue in the paint of the state: dressed by the tissue that claims it, else, when it names no material, by the tissue of the material it falls back to; an outline of a material that no tissue claims alone wears what most of the solids it depicts wear. The shape itself when nothing changes. */
function painted<S extends VolumeSolid>(context: DrawingContext<S>, shape: Shape, claimed: Tissue | undefined): Shape {
  const { painting, tissues, looks } = context;
  const own = painting.materialOf(shape);
  const fallback = fallbackFor(context, shape, claimed);
  const material = own ?? fallback;
  if (material === undefined) return shape;
  const dresser = claimed ?? (fallback === undefined ? undefined : (tissues.find((tissue) => tissue.ids === undefined && tissue.materials.includes(fallback)) ?? tissues.find((tissue) => tissue.materials.includes(fallback))));
  const wear = (solid: S): Slug => {
    const tissue = context.body.tissueOf.get(solid.id);
    return tissue === undefined ? solid.material : looks.get(tissue.id)!.dress(solid.material);
  };
  const depictedBy = dresser === undefined && own !== undefined && shape.filled && shape.role !== "ground" ? surfaceOf(context.authored, shape, own).filter((solid) => solid.material === own) : [];
  const worn = dresser !== undefined ? looks.get(dresser.id)!.dress(material) : (mostWorn(depictedBy, context.quality, wear) ?? material);
  return fallback === undefined && worn === material ? shape : { ...shape, ...painting.repaint(shape, worn) };
}

/** 📍️ The coordinates of a point of a view in the plane of a bone: `(a, b)` with `o + a · u + b · v = point`, all four as the view sees them; `undefined` where the plane is seen edge-on. */
export function onPlane(o: readonly [number, number], u: readonly [number, number], v: readonly [number, number], point: readonly [number, number]): readonly [number, number] | undefined {
  const det = u[0] * v[1] - u[1] * v[0];
  if (Math.abs(det) < 1e-6) return undefined;
  const [x, y] = [point[0] - o[0], point[1] - o[1]];
  return [(x * v[1] - y * v[0]) / det, (u[0] * y - u[1] * x) / det];
}

/** 📏️ How many times larger than the solids it depicts an outline without a solid of its own may be before it counts as an under-layer: a silhouette drawn beneath a crown, showing only in its gaps. */
export const UNDERLAYER = 2;

/** 🪨️ The area an outline encloses, holes counted out, in the square of its units. */
function areaOf(shape: Shape): number {
  let area = 0;
  for (const ring of flattenGeometry(shape).rings) for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) area += ring[j]!.x * ring[i]!.y - ring[i]!.x * ring[j]!.y;
  return Math.abs(area) / 2;
}

/** 🧥️ The material that covers most of the surface of solids in what each of them wears, `undefined` for none. */
export function mostWorn<S extends VolumeSolid>(solids: readonly S[], quality: ReturnType<typeof qualityOf>, wear: (solid: S) => Slug = (solid) => solid.material): Slug | undefined {
  const areas = new Map<Slug, number>();
  for (const solid of solids) {
    const material = wear(solid);
    areas.set(material, (areas.get(material) ?? 0) + measureOf(solid, quality).area);
  }
  return [...areas].sort((a, b) => b[1] - a[1])[0]?.[0];
}

/** 🫙️ A `body` shape without a material in the material most of its surface wears, the shape itself otherwise. */
function solidPainted<S extends VolumeSolid>(context: DrawingContext<S>, shape: Shape & { readonly kind: "body" }): Shape {
  if (fallbackFor(context, shape, undefined) === undefined) return shape;
  const material = mostWorn(shape.of.flatMap((id) => context.body.solids.get(id) ?? []), context.quality) ?? context.painting.fallbackOf!(shape, undefined, context.body.removed);
  return material === undefined ? shape : { ...shape, ...context.painting.repaint(shape, material) };
}

type Filed<S> = { readonly bound: ReadonlyMap<string, readonly S[]>; readonly named: ReadonlyMap<Slug, readonly S[]>; readonly onBone: ReadonlyMap<Slug, readonly S[]>; readonly worn: ReadonlyMap<Slug | undefined, readonly S[]> };

const FILED = new WeakMap<object, Filed<VolumeSolid>>();

function grouped<K, V>(entries: Iterable<V>, keyOf: (entry: V) => K): Map<K, V[]> {
  const groups = new Map<K, V[]>();
  for (const entry of entries) {
    const key = keyOf(entry);
    const group = groups.get(key);
    if (group === undefined) groups.set(key, [entry]);
    else group.push(entry);
  }
  return groups;
}

/** 🗂️ The solids of an array by bone and material, by id, by bone and by material, each in their order, filed once. */
function filed<S extends VolumeSolid>(solids: readonly S[]): Filed<S> {
  let found = FILED.get(solids) as Filed<S> | undefined;
  if (found === undefined) FILED.set(solids, (found = { bound: grouped(solids, (solid) => `${solid.bone}\n${solid.material}`), named: grouped(solids, (solid) => solid.id), onBone: grouped(solids, (solid) => solid.bone), worn: grouped(solids, (solid): Slug | undefined => solid.material) }) as Filed<VolumeSolid>);
  return found;
}

/** 🧷️ The solids a drawn shape depicts: those of its material on its bone together with the one of its name and material, which may sit on a child bone; without the former, the one of its name. */
export function depicted<S extends VolumeSolid>(solids: readonly S[], shape: Pick<Shape, "id" | "bone">, material: Slug | undefined): readonly S[] {
  const { bound, named } = filed(solids);
  const own = bound.get(`${shape.bone}\n${material}`);
  const namesakes = named.get(shape.id) ?? [];
  if (own === undefined) return namesakes;
  const elsewhere = namesakes.filter((solid) => solid.material === material && solid.bone !== shape.bone);
  return elsewhere.length === 0 ? own : [...own, ...elsewhere];
}

/** 🌿️ The solids whose state a drawn shape follows: those it {@link depicted}, and where it depicts none, every solid of its material. */
export function bearersOf<S extends VolumeSolid>(solids: readonly S[], shape: Pick<Shape, "id" | "bone">, material: Slug | undefined): readonly S[] {
  const own = depicted(solids, shape, material);
  return own.length > 0 || material === undefined ? own : (filed(solids).worn.get(material) ?? []);
}

/** 🖋️ The solids a drawn shape lies on in the draw order: the one of its name, else those it {@link depicted}; a line that names none lies on the solids of its bone, so what covers them covers it. */
export function surfaceOf<S extends VolumeSolid>(solids: readonly S[], shape: Pick<Shape, "id" | "bone" | "filled">, material: Slug | undefined): readonly S[] {
  const named = (filed(solids).named.get(shape.id) ?? []).filter((solid) => material === undefined || solid.material === material);
  if (named.length > 0) return named;
  const own = depicted(solids, shape, material);
  return own.length > 0 || shape.filled ? own : (filed(solids).onBone.get(shape.bone) ?? []);
}

/** 🗃️ Ids grouped by the material of their solid, in the order each material first comes; ids without a solid are left out. */
export function materialGroups(ids: readonly Slug[], materialOf: (id: Slug) => Slug | undefined): readonly (readonly Slug[])[] {
  return [...grouped(ids.filter((id) => materialOf(id) !== undefined), materialOf).values()];
}

/** 🎨️ The drawing of one viewpoint of a seasoned scale; the authored array itself when nothing in it changes. */
export function seasonShapes<S extends VolumeSolid>(context: DrawingContext<S>, shapes: readonly Shape[], viewpoint: PlanarViewpoint): readonly Shape[] {
  const { body, painting, tissues, looks, authored, frames, quality } = context;
  const wholes = new Map<Tissue, boolean>();
  const whole = (tissue: Tissue): boolean => {
    let found = wholes.get(tissue);
    if (found === undefined) wholes.set(tissue, (found = authored.every((solid) => !tissue.materials.includes(solid.material) || body.tissueOf.get(solid.id) === tissue)));
    return found;
  };
  const reshaped = new Set<Slug>();
  for (const tissue of tissues) {
    const look = looks.get(tissue.id)!;
    if (look.share < 1 || look.size !== 1 || look.girth !== 1) reshaped.add(tissue.id);
  }
  const solidById = new Map(authored.map((solid) => [solid.id, solid]));
  let seen: Scene | undefined;
  const arrived = new Set(body.added.map((entry) => entry.solid.id));
  const scene = (): Scene => (seen ??= sceneIn(context.asset, body.solids.values(), viewpoint, (solid) => thin(solid, context.denominator, quality), (id) => arrived.has(id) || reshaped.has(body.tissueOf.get(id)?.id ?? ""), (id) => arrived.has(id)));
  const nearest = (ids: readonly Slug[]): number => ids.reduce((depth, id) => Math.max(depth, scene().front(id)), -Infinity);
  const drawnOf = (shape: Shape, material: Slug | undefined): readonly Slug[] => surfaceOf(authored, shape, material).flatMap((solid) => (body.solids.has(solid.id) ? [solid.id] : []));
  const covering = (entries: readonly Ranked[]): Ranked[] => {
    const stack = new Stack([]);
    const farthest = [...entries].sort((a, b) => a.depth - b.depth);
    for (const entry of farthest) stack.add(layerOf(scene(), entry));
    return stack.order.map((index) => farthest[index]!);
  };
  if (!body.changed) {
    const worn = shapes.flatMap((shape) => {
      if (shape.kind !== "body") return [painted(context, shape, shape.role === "ground" ? undefined : tissueOfShape(tissues, shape, painting.materialOf(shape), whole))];
      const groups = fallbackFor(context, shape, undefined) === undefined ? [] : materialGroups(shape.of, (id) => body.solids.get(id)?.material);
      if (groups.length < 2) return [solidPainted(context, shape)];
      const split = groups.map((of, i): Ranked => ({ shape: { ...shape, ...painting.paintOf(body.solids.get(of[0]!)!), of, id: slugOf(shape.id, [i + 1]) }, depth: nearest(of), of }));
      return covering(split).map((entry) => entry.shape);
    });
    return worn.length !== shapes.length || worn.some((shape, i) => shape !== shapes[i]) ? worn : shapes;
  }
  const massesInDepth = (entries: readonly Ranked[]): readonly Ranked[] => {
    const masses = byZ(entries.filter((entry) => entry.shape.filled && entry.shape.role !== "ground" && entry.of.length === 1 && context.leafy.has((solidById.get(entry.of[0]!) ?? body.solids.get(entry.of[0]!)!).material)));
    if (masses.length < 2) return entries;
    const ordered = covering(masses);
    const moved = new Map(ordered.map((entry, i) => [entry, { ...entry, shape: { ...entry.shape, z: masses[i]!.shape.z } }]));
    return entries.map((entry) => moved.get(entry) ?? entry);
  };
  const paperOf = (bone: Slug, x: number, y: number): readonly [number, number] => {
    const [px, py, pz] = scene().world(x, y, 0);
    if (viewpoint === "front") return [pz, py];
    if (viewpoint === "plan") return [px, pz];
    const { o, u, v } = frames[bone]!;
    const origin = scene().view(o);
    const along = (axis: readonly number[]): readonly [number, number] => {
      const [ax, ay] = scene().view([o[0]! + axis[0]!, o[1]! + axis[1]!, o[2]! + axis[2]!]);
      return [ax - origin[0], ay - origin[1]];
    };
    return onPlane(origin, along(u), along(v), [x, y]) ?? [(px - o[0]!) * u[0]! + (py - o[1]!) * u[1]! + (pz - o[2]!) * u[2]!, (px - o[0]!) * v[0]! + (py - o[1]!) * v[1]! + (pz - o[2]!) * v[2]!];
  };
  const viewOf = (bone: Slug, [a, b]: readonly [number, number]): readonly [number, number] => {
    if (viewpoint === "front") return scene().view([0, b, a]);
    if (viewpoint === "plan") return scene().view([a, 0, b]);
    const { o, u, v } = frames[bone]!;
    return scene().view([0, 1, 2].map((d) => o[d]! + a * u[d]! + b * v[d]!));
  };
  const clipped = (stroke: Shape, ids: readonly Slug[]): Shape[] => {
    if (stroke.filled || stroke.kind === "body" || stroke.kind === "member" || stroke.kind === "loft" || ids.length === 0) return [stroke];
    const { rings, closed } = flattenGeometry(stroke);
    const lines = rings.map((ring) => [...ring, ...(closed && ring.length > 0 ? [ring[0]!] : [])].map((point) => viewOf(stroke.bone, [point.x, point.y])));
    const left = lines.map((line) => scene().clip(line, ids));
    const { id, bone, role, z, filled, tone, material, swatch, region, penMm } = stroke;
    return left
      .flat()
      .map((run, i): Shape => ({ id: slugOf(id, ["run", i + 1]), bone, role, z, filled, tone, ...(material === undefined ? {} : { material }), ...(swatch === undefined ? {} : { swatch }), ...(region === undefined ? {} : { region }), ...(penMm === undefined ? {} : { penMm }), kind: "poly", points: run.map(([x, y]) => paperOf(bone, x, y)), closed: false }));
  };
  const kept: Ranked[] = [];
  const marks: Ranked[] = [];
  const covered = new Set<Slug>();
  let all: S[] | undefined;
  const templates = new Map<Slug, Shape[]>();
  let changed = false;
  const organOf = (owner: Slug, shape: Shape): KeptOrgan | undefined => body.organs.get(organAt(owner, shape.bone, organKeyOf(shape)));
  const largestOn = (tissue: Tissue, bone: Slug): KeptOrgan | undefined => {
    let [found, most]: [KeptOrgan | undefined, number] = [undefined, 0];
    for (const solid of filed(authored).onBone.get(bone) ?? []) {
      if (body.tissueOf.get(solid.id) !== tissue || body.removed.has(solid.id)) continue;
      const { lo, hi } = measureOf(solid, quality);
      const span = Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]);
      if (span > most) [found, most] = [organOf(tissue.id, { id: solid.id, bone } as Shape), span];
    }
    return found;
  };
  const replaced: { readonly solid: S; readonly template: Shape }[] = [];
  for (const shape of shapes) {
    if (shape.kind === "body") {
      const there = shape.of.filter((id) => !body.removed.has(id));
      const left = there.filter((id) => (!arrived.has(id) && !body.tissueOf.has(id)) || scene().shown(id) !== "none");
      for (const id of there) covered.add(id);
      const tissue = shape.of.map((id) => body.tissueOf.get(id)).find((found) => found !== undefined && reshaped.has(found.id));
      if (tissue !== undefined) templates.set(tissue.id, [...(templates.get(tissue.id) ?? []), shape]);
      const groups = new Map<string, { paint: ShapePaint; of: Slug[] }>();
      for (const id of left) {
        const now = body.solids.get(id)!;
        const before = solidById.get(id);
        const paint: ShapePaint = (before !== undefined && before.material !== now.material) || fallbackFor(context, shape, undefined) !== undefined ? painting.paintOf(now) : {};
        const key = paintKey(paint);
        const group = groups.get(key);
        if (group === undefined) groups.set(key, { paint, of: [id] });
        else group.of.push(id);
      }
      const whole = left.length === shape.of.length && groups.size === 1 && groups.has(paintKey({}));
      changed ||= !whole;
      if (whole) kept.push({ shape, depth: nearest(shape.of), of: shape.of });
      else if (left.length === 0) continue;
      else {
        const painted = [...groups.values()].map((group, i): Ranked => ({ shape: { ...shape, ...group.paint, of: group.of, id: groups.size === 1 ? shape.id : slugOf(shape.id, [i + 1]) }, depth: nearest(group.of), of: group.of }));
        kept.push(...(painted.length === 1 ? painted : covering(painted)));
      }
      continue;
    }
    const material = painting.materialOf(shape);
    const tissue = shape.role === "ground" ? undefined : tissueOfShape(tissues, shape, material, whole);
    if (shape.role !== "ground" && tissue === undefined && depicted(authored, shape, material).length === 0) {
      const bearers = bearersOf(authored, shape, material);
      const owners = bearers.map((solid) => body.tissueOf.get(solid.id));
      if (bearers.length > 0 && owners.every((owner) => owner !== undefined && reshaped.has(owner.id))) {
        changed = true;
        if (shape.filled) for (const owner of new Set(owners)) templates.set(owner!.id, [...(templates.get(owner!.id) ?? []), shape]);
        continue;
      }
    }
    if (shape.filled && shape.role !== "ground") {
      const under = depicted(authored, shape, material ?? fallbackFor(context, shape, tissue));
      const owners = new Set([...under.flatMap((solid) => body.tissueOf.get(solid.id) ?? []), ...(tissue === undefined ? [] : [tissue])]);
      const beneath = (): boolean => body.removed.size > 0 && shape.kind !== "loft" && shape.kind !== "member" && !body.solids.has(shape.id) && areaOf(shape) > UNDERLAYER * scene().footprint(under.flatMap((solid) => (body.solids.has(solid.id) ? [solid.id] : []))).cells.size * scene().cell() ** 2;
      const worn = (solid: S): Slug => looks.get(body.tissueOf.get(solid.id)?.id ?? "")?.dress(solid.material) ?? solid.material;
      const mixed = (): boolean => new Set(under.map(worn)).size > 1 && under.some((solid) => worn(solid) !== solid.material);
      if (under.length > 0 && ([...owners].some((owner) => reshaped.has(owner.id)) || beneath())) {
        changed = true;
        for (const owner of owners) templates.set(owner.id, [...(templates.get(owner.id) ?? []), shape]);
        for (const solid of under) if (!body.removed.has(solid.id)) replaced.push({ solid: body.solids.get(solid.id)! as S, template: shape });
        continue;
      }
      if (under.length > 1 && mixed()) {
        changed = true;
        for (const solid of under) if (!body.removed.has(solid.id)) replaced.push({ solid: body.solids.get(solid.id)! as S, template: shape });
        continue;
      }
    }
    if (tissue !== undefined && reshaped.has(tissue.id)) {
      changed = true;
      const look = looks.get(tissue.id)!;
      let organ = shape.filled ? undefined : organOf(tissue.id, shape);
      if (organ === undefined && !shape.filled && look.share >= 1 && look.size !== 1) organ = largestOn(tissue, shape.bone);
      if (organ !== undefined) {
        const worn = material === undefined ? undefined : looks.get(tissue.id)!.dress(material);
        const painted = worn === material || worn === undefined ? shape : { ...shape, ...painting.repaint(shape, worn) };
        if (organ.ids.includes(shape.id)) covered.add(shape.id);
        if (organ.ids.every((id) => scene().shown(id) === "none")) continue;
        const depth = nearest(organ.ids);
        for (const stroke of scaled(painted, organ, viewpoint, frames)) for (const run of clipped(stroke, organ.ids)) marks.push({ shape: run, depth, of: organ.ids });
        continue;
      }
      if (shape.filled) templates.set(tissue.id, [...(templates.get(tissue.id) ?? []), shape]);
      else if (look.share >= 1 && look.size === 1) {
        const stroke = painted(context, shape, tissue);
        const surface = (filed(authored).onBone.get(shape.bone) ?? []).filter((solid) => body.tissueOf.get(solid.id) === tissue && !body.removed.has(solid.id)).map((solid) => solid.id);
        const depth = look.girth === 1 || surface.length === 0 ? authoredDepth(context, shape, viewpoint) : nearest(surface);
        for (const widened of scaled(stroke, { size: 1, pivot: [0, 0, 0], girth: look.girth, axis: largestOn(tissue, shape.bone)?.axis ?? [0, 0] }, viewpoint, frames)) for (const run of clipped(widened, surface)) marks.push({ shape: run, depth, of: surface });
      }
      continue;
    }
    const next = painted(context, shape, tissue);
    if (!shape.filled && shape.role !== "ground") {
      const under = depicted((all ??= [...body.solids.values()]), shape, material ?? next.material).filter((solid) => body.tissueOf.get(solid.id) === tissue && !arrived.has(solid.id));
      if (under.some((solid) => scene().covered(solid.id))) {
        changed = true;
        const of = under.map((solid) => solid.id);
        for (const run of clipped(next, of)) kept.push({ shape: run, depth: authoredDepth(context, shape, viewpoint), of });
        continue;
      }
    }
    changed ||= next !== shape;
    kept.push({ shape: next, depth: authoredDepth(context, shape, viewpoint), of: shape.role === "ground" ? [] : drawnOf(shape, material ?? next.material) });
  }
  const groups = new Map<string, { readonly solids: S[]; readonly line: boolean; readonly template: Shape | undefined; readonly region: Slug | undefined; readonly name: readonly (string | number)[] }>();
  let surfaces: Stack | undefined;
  const slots = new Map<Slug, number>();
  const slotOf = (ids: readonly Slug[]): number => {
    let slot = slots.get(ids[0]!);
    if (slot === undefined) {
      surfaces ??= new Stack(byZ(kept).map((entry) => layerOf(scene(), entry)));
      slots.set(ids[0]!, (slot = surfaces.slot({ footprint: scene().footprint(ids), depth: nearest(ids) })));
    }
    return slot;
  };
  let [first, last] = [Infinity, -Infinity];
  for (const id of body.solids.keys()) {
    const depth = scene().front(id);
    if (depth < first) first = depth;
    if (depth > last) last = depth;
  }
  const slice = (last - first) / DEPTH_SLICES || 1;
  const collect = (solid: S, owner: string, template: Shape | undefined, region: Slug | undefined): void => {
    if (scene().shown(solid.id) === "none") return;
    const paint = painting.paintOf(solid);
    const tissue = body.tissueOf.get(solid.id);
    const blade = context.blades !== undefined && (tissue === undefined ? region !== undefined && context.blades.has(region) : tissue.materials.every((material) => context.leafy.has(material)));
    const outline = thin(solid, context.denominator, quality) || (blade && bladeWidth(solid, quality) * 1000 < BLADE_MM * context.denominator);
    const slot = slotOf(organOf(owner, { id: solid.id, bone: solid.bone, ...(solid.tags === undefined ? {} : { tags: solid.tags }) } as unknown as Shape)?.ids ?? [solid.id]);
    const name = [owner, solid.bone, paint.swatch ?? solid.material, ...(outline ? ["line"] : []), slot, Math.floor((scene().depth(solid.id) - first) / slice) + 100];
    const key = `${name.join("\n")}\n${solid.material}`;
    const group = groups.get(key);
    if (group === undefined) groups.set(key, { solids: [solid], line: outline, template, region, name });
    else group.solids.push(solid);
  };
  for (const [id, solid] of body.solids) {
    const tissue = body.tissueOf.get(id);
    if (tissue === undefined || covered.has(id)) continue;
    const drawn = templates.get(tissue.id);
    if (drawn === undefined || !drawn.some((shape) => shape.kind !== "body")) continue;
    const template = drawn.find((shape) => shape.bone === solid.bone && shape.kind !== "body") ?? drawn.find((shape) => shape.kind !== "body")!;
    collect(solid, tissue.id, template, template.region);
  }
  for (const { part, solid } of body.added) collect(solid, part.id, undefined, part.region);
  if (body.removed.size > 0 || reshaped.size > 0) {
    const shown = new Set<number>();
    const outlined = new Set([...kept.flatMap((entry) => (entry.shape.filled ? entry.of : [])), ...replaced.map(({ solid }) => solid.id)]);
    for (const at of scene().footprint([...outlined]).cells.keys()) shown.add(at);
    for (const solid of authored) {
      if (outlined.has(solid.id) || body.tissueOf.has(solid.id) || !body.solids.has(solid.id)) continue;
      const own = [...scene().footprint([solid.id]).cells.keys()];
      if (own.filter((at) => shown.has(at)).length * 2 < own.length) collect(solid, "bare", undefined, undefined);
    }
  }
  for (const { solid, template } of new Map(replaced.map((entry) => [entry.solid.id, entry])).values()) if (!covered.has(solid.id)) collect(solid, body.tissueOf.get(solid.id)?.id ?? template.id, template, template.region);
  const added: Ranked[] = [];
  for (const { solids, line, template, region, name } of groups.values()) {
    const solid = solids[0]!;
    const of = solids.map((entry) => entry.id);
    const shape: Shape = {
      id: slugOf("season", name),
      bone: solid.bone,
      kind: "body",
      of,
      role: template?.role ?? solid.role,
      z: 0,
      filled: !line,
      tone: solid.tone,
      ...painting.paintOf(solid),
      ...(region === undefined ? {} : { region }),
      ...(template?.regions === undefined ? {} : { regions: template.regions }),
      ...(template?.hatch === undefined ? {} : { hatch: template.hatch }),
      ...(template?.penMm === undefined ? {} : { penMm: template.penMm }),
    };
    added.push({ shape, depth: of.reduce((sum, id) => sum + scene().depth(id), 0) / of.length, of });
  }
  const shown = new Map<Slug, { part: (typeof body.added)[number]["part"]; ids: Slug[] }>();
  for (const { part, solid } of body.added) {
    const entry = shown.get(part.id);
    if (entry === undefined) shown.set(part.id, { part, ids: [solid.id] });
    else entry.ids.push(solid.id);
  }
  for (const [id, { ids }] of shown) {
    const strokes = context.strokes(id)?.[viewpoint] ?? [];
    for (const stroke of strokes) {
      const organ = organOf(id, stroke);
      const owner = ids.filter((solid) => stroke.id.startsWith(solid));
      const own = organ?.ids ?? (owner.length > 0 ? owner : ids.filter((solid) => body.solids.get(solid)!.bone === stroke.bone));
      if (own.length === 0 || own.every((solid) => scene().shown(solid) === "none")) continue;
      const depth = nearest(own);
      for (const entry of organ === undefined ? [stroke] : scaled(stroke, organ, viewpoint, frames)) for (const run of clipped(entry, own)) marks.push({ shape: run, depth, of: own });
    }
  }
  if (!changed && added.length + marks.length === 0) return shapes;
  return interleave(scene, massesInDepth(kept), added, marks, new Set(replaced.map(({ solid }) => solid.bone)));
}

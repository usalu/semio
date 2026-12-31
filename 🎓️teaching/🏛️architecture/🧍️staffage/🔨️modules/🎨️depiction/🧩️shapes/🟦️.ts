/** 🧩️ The shared shape pipeline of all seven views: representation pens, z-ordering, fills, hatches and exact hidden-line outlines.
 *
 * Every view paints the same prepared rings (identical `fill` item commands per shape id, only the style differs). Which shapes exist, with which pens and hatches, is decided by the individually
 * authored representation the state was evaluated with: there is no level-of-detail filter, no global pen table and no size cull. A shape whose role pen is `null` and that has no `penMm`
 * is not drawn. Outlines become role-pen runs with everything behind a higher-z filled shape removed; hatches are clipped to their shape and hidden like outlines.
 *
 * @see ../../../🧬️schema/🟦️.ts — `AuthoredRepresentation`, `Hatch`, `PenSet`
 * @see ../../🔗️contracts/🟦️.ts — {@link EvaluatedShape}
 */
import type { Hatch, PenSet, Shape, ShapeRole, Slug, PlanarViewpoint } from "../../../🧬️schema/🟦️.ts";
import type { EvaluatedState, Fill, ItemValue, LayerId, Legend, PathCommand, View } from "../../🔗️contracts/🟦️.ts";
import type { Canvas, Ctx } from "../🧱️canvas/🟦️.ts";
import { type Theme, THEMES, toneColour } from "../🖍️palette/🟦️.ts";
import { depthOrder } from "../🧊️depth/🟦️.ts";
import { DEFAULT_PAINT, type MaterialPaint, type PaintMode, LACED_SHARE, NARROW_PENS, hiddenShare, beyondColour, cutColour, deepened, meanWidth, outlineTone, paintsOf, themedColour } from "../🖌️paint/🟦️.ts";
import { StyleError } from "../🎭️style/🚫️error/🟦️.ts";
import { type Box, type Occluder, type Ring, type Run, type Vec, boxOf, circleCommands, clipSegmentToRings, boundaryRuns, commandsOf, pointInside, ringsCommands, simplify, visibleRuns } from "../📐️geometry/🟦️.ts";
import * as portable from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 🗂️ The drawing layer of the outlines of each shape role. */
export const ROLE_LAYER: Readonly<Record<ShapeRole, LayerId>> = { body: "body", detail: "detail", texture: "texture", glazing: "glazing", ground: "ground" };
const OCCLUDING_ROLES: readonly ShapeRole[] = ["body", "detail", "texture"];
const CLIP_EPS_MM = 1e-4;
const SIMPLIFY_MM = 0.01;
const PROBE_MM = 0.02;
const SEAM_MM = 0.05;
const SURFACE_ROLES: readonly ShapeRole[] = ["body", "ground"];
const HATCH_LIMIT = 6000;
const ANALYTIC_VIEWS: readonly string[] = ["thermal", "forces", "moments"];

/** 🖨️ What a representation contributes to drawing: its pens, hatches and whether its geometry is in paper millimetres (symbols other than `true-extent`). */
export type Source = { readonly pens: PenSet; readonly hatches: readonly Hatch[]; readonly paperUnits: boolean };

/** 📤️ One shape ready to draw: simplified paper rings in z order with its occluder, pen and hatch. */
export type Prepared = { readonly shape: Shape; readonly rings: readonly (readonly Vec[])[]; readonly closed: boolean; readonly box: Box; readonly order: number; readonly occluder: Occluder | null; readonly weightMm: number; readonly hatch: Hatch | null; readonly parent: Slug | null; readonly paint: (MaterialPaint & { readonly beyond: boolean }) | null; readonly surface: string | null };

/** 🎨️ How a view paints one shape: a fill (or none), the value it carries, and the width of the thin outline on the fill item (or none). */
export type Style = { readonly fill: Fill | null; readonly value?: ItemValue; readonly outlineMm: number | null };

/** 🔬️ An analytic view: how it paints shapes, what it adds on top, and which legends explain it. */
export type AnalyticView = { readonly styleOf: (p: Prepared) => Style; readonly overlay: (canvas: Canvas) => void; readonly inset?: (canvas: Canvas) => number; readonly legends: readonly Legend[] };

/** 🚨️ The pens, hatches and units of the representation a state was evaluated with (those of the style when it is styled); throws for a state evaluated without one. */
export function sourceOf(state: EvaluatedState): Source {
  const representation = state.representation;
  if (representation.kind === "scale") {
    const styled = state.styled;
    if (styled !== undefined) {
      const pens = styled.style.pens[`${representation.denominator}`];
      if (pens === undefined) throw new StyleError("style-pens-missing", styled.style.id, `1:${representation.denominator}`);
      return { pens, hatches: styled.style.hatches, paperUnits: false };
    }
    const rep = state.asset.representations[`${representation.denominator}`];
    if (rep?.status !== "authored") throw new Error(`asset "${state.asset.id}" has no authored representation 1:${representation.denominator}`);
    return { pens: rep.pens, hatches: rep.hatches, paperUnits: false };
  }
  if (representation.kind === "symbol") {
    const symbol = state.asset.symbols.find((candidate) => candidate.id === representation.symbol);
    if (symbol === undefined) throw new Error(`asset "${state.asset.id}" has no symbol "${representation.symbol}"`);
    return { pens: symbol.pens, hatches: symbol.hatches, paperUnits: symbol.units === "paper-mm" };
  }
  throw new Error("the state was evaluated without a representation selector; evaluate(asset, query, selector) first");
}

/** 🌗️ The theme a view draws in: the dark views dark, the light views light, the analytic views the chosen theme (default light). */
export function themeOf(view: View, chosen: Theme | undefined): Theme {
  return view === "dark-line" || view === "dark-solid" ? "dark" : view === "light-line" || view === "light-solid" ? "light" : (chosen ?? "light");
}

/** 🧱️ The key of the surface a shape of a coloured material belongs to: shapes of one key are one surface and show no line between each other. `null` for glazing, details, textures and shapes without colour. */
export function surfaceKey(shape: Shape, ground: boolean): string {
  const cut = shape.cut === true;
  return `${shape.material}|${regionsOf(shape).join("+")}|${shape.role}|${cut}|${shape.hatch ?? ""}|${cut || ground ? "" : Math.round(shape.tone * 1000)}|${shape.penMm ?? ""}`;
}

/** 🖌️ The paint of each shape of a list (parallel to it): the paint of its material, `null` without a coloured material. A list that cuts anything but the ground (a plan or section) marks what is not cut as `beyond`; any other list (an elevation, a view) takes the tonal depth of its built materials. */
export function shapePaints(asset: EvaluatedState["asset"], shapes: readonly Shape[]): readonly Prepared["paint"][] {
  const paints = paintsOf(asset);
  if (paints.size === 0) return shapes.map(() => null);
  const paintOf = (shape: Shape): MaterialPaint | undefined => (shape.material === undefined ? undefined : paints.get(shape.material));
  const lightest = new Map<Slug, number>();
  for (const shape of shapes) if (shape.cut !== true && paintOf(shape) !== undefined) lightest.set(shape.material!, Math.max(shape.tone, lightest.get(shape.material!) ?? 0));
  const sectioned = shapes.some((shape) => shape.cut === true && !(paintOf(shape)?.ground ?? true));
  return shapes.map((shape) => {
    const paint = paintOf(shape);
    if (paint === undefined) return null;
    return { ...paint, colour: sectioned || paint.ground || shape.cut === true ? paint.colour : deepened(paint.colour, shape.tone, lightest.get(shape.material!)!), beyond: sectioned && shape.cut !== true };
  });
}

/** 🖍️ How the four graphic views paint a shape: line views fill with the paper (glazing not at all), solid views with the colour of its material ({@link PaintMode} `material`, the cut darkest, see `../🖌️paint`) or else the tone of the theme (glazing 45 % opaque) and, when `detailed` (1:100 and larger), a half-pen outline (shapes of coloured materials take their outlines from {@link drawShapes} instead); a mask fills with the paper in every view and has no outline. */
export function baseStyle(view: View, theme: Theme, detailed: boolean, mode: PaintMode = DEFAULT_PAINT): (p: Prepared) => Style {
  const line = view.endsWith("-line");
  const background = THEMES[theme].background;
  return (p) => {
    const glaze = p.shape.role === "glazing";
    if (p.shape.mask === true) return { fill: { color: background }, outlineMm: null };
    if (line) return { fill: glaze ? null : { color: background }, outlineMm: null };
    const paint = p.paint;
    const outlineMm = detailed && paint === null ? p.weightMm * 0.5 : null;
    if (paint === null || mode === "tone") return { fill: { color: toneColour(theme, p.shape.tone), ...(glaze ? { opacity: 0.45 } : {}) }, outlineMm };
    const translucent = paint.opacity < 1;
    const own = p.shape.cut === true && !translucent && !glaze ? cutColour(theme, paint.colour, paint.ground) : themedColour(theme, paint.colour);
    return { fill: { color: paint.beyond ? beyondColour(theme, own) : own, ...(translucent ? { opacity: paint.opacity } : {}) }, outlineMm };
  };
}


/** 🔗️ The thermal regions a shape paints: its single `region`, or the several of a merged `regions` form. */
export function regionsOf(shape: Shape): readonly Slug[] {
  return shape.region !== undefined ? [shape.region] : (shape.regions ?? []);
}

/** 🖋️ The pen in paper millimetres a shape is drawn with: its own `penMm`, else the pen of its role; a shape that is cut (`cut: true`, the walls and slabs a section plane passes through) takes the heavy section pen of the representation, its `ground` pen (the next step of the ISO 128 series above the body pen), so the cut reads first at every scale. `null` when the role is not drawn at this scale. */
export function penOfShape(pens: PenSet, shape: Shape): number | null {
  if (shape.penMm !== undefined) return shape.penMm;
  const role = pens[shape.role];
  return shape.cut === true && role !== null ? Math.max(role, pens.ground) : role;
}

/** 🗄️ The points of simplified rings that are remembered by their values. */
export const RING_POINTS_KEPT = 500_000;

const SETTLED = new WeakMap<readonly { readonly x: number; readonly y: number }[], Map<string, Vec[]>>();
const RINGS = new Map<number, Vec[]>();
let ringPoints = 0;
const word = new Float64Array(1);
const halves = new Int32Array(word.buffer);

/** 🪙️ The one array that stands for a ring of these very points, so what is found out about a ring is known again for an equal one. */
function same(ring: Vec[]): Vec[] {
  let h = ring.length;
  for (const { x, y } of ring) {
    word[0] = x;
    h = Math.imul(h ^ halves[0]! ^ halves[1]!, 16777619);
    word[0] = y;
    h = Math.imul(h ^ halves[0]! ^ halves[1]!, 16777619);
  }
  const hit = RINGS.get(h);
  if (hit !== undefined && hit.length === ring.length && hit.every((p, i) => Object.is(p.x, ring[i]!.x) && Object.is(p.y, ring[i]!.y))) return hit;
  ringPoints += ring.length;
  if (ringPoints > RING_POINTS_KEPT) {
    RINGS.clear();
    ringPoints = ring.length;
  }
  RINGS.set(h, ring);
  return ring;
}

/** 📌️ A world ring on paper: simplified once per ring object and paper map, and equal results are one array. */
function settledRing(source: readonly { readonly x: number; readonly y: number }[], paper: string, make: () => Vec[]): Vec[] {
  let made = SETTLED.get(source);
  if (made === undefined) SETTLED.set(source, (made = new Map()));
  let ring = made.get(paper);
  if (ring === undefined) made.set(paper, (ring = same(make())));
  return ring;
}

/** 🔭️ Selects the shapes the representation draws, maps them to paper millimetres (`k` paper mm per metre; paper-unit symbols sit at the model origin), simplifies them and sorts them by z, then by physical depth where a pose reverses it or turns a bone ({@link depthOrder}). */
export function prepare(state: EvaluatedState, viewpoint: PlanarViewpoint, source: Source, k: number): Prepared[] {
  const hatches = new Map(source.hatches.map((hatch) => [hatch.id, hatch]));
  const selected = state.shapes[viewpoint].flatMap((e, index) => {
    const weight = e.shape.mask === true ? 0 : penOfShape(source.pens, e.shape);
    if (weight === null) return [];
    const map = (p: { readonly x: number; readonly y: number }): Vec => (source.paperUnits ? { x: p.x, y: -p.y } : { x: p.x * k, y: -p.y * k });
    const rings = e.rings.map((r) => settledRing(r, `${k} ${e.closed} ${source.paperUnits}`, () => simplify(r.map(map), e.closed, SIMPLIFY_MM)));
    const box = boxOf(rings);
    return box === null ? [] : [{ e, index, rings, box, weight }];
  });
  const parents = new Map(state.asset.rig.bones.map((b) => [b.id, b.parent]));
  selected.sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index);
  const painted = source.paperUnits ? selected : depthOrder(state, viewpoint, selected.map(({ e }) => e)).map((position) => selected[position]!);
  const paints = shapePaints(state.asset, painted.map(({ e }) => e.shape));
  const coloured = paintsOf(state.asset).size > 0;
  return painted.map(({ e, rings, box, weight }, order) => ({
    shape: e.shape,
    rings,
    closed: e.closed,
    box,
    order,
    weightMm: weight,
    hatch: e.shape.hatch === undefined || e.shape.mask === true ? null : (hatches.get(e.shape.hatch) ?? null),
    parent: parents.get(e.shape.bone) ?? null,
    occluder: e.closed && e.shape.filled && (e.shape.mask === true || OCCLUDING_ROLES.includes(e.shape.role) || (coloured && e.shape.role !== "glazing" && (paints[order]?.opacity ?? 1) === 1)) ? { rings, box } : null,
    paint: paints[order]!,
    surface: paints[order] !== null && e.closed && e.shape.filled && e.shape.mask !== true && SURFACE_ROLES.includes(e.shape.role) ? surfaceKey(e.shape, paints[order]!.ground) : null,
  }));
}

/** 🗄️ What the drawings of one state have in common whatever their mode and language: the prepared shapes of a viewpoint at a scale, and of prepared shapes the hatches and the visible outline runs. It belongs to one caller that draws one state several times and ends with it. */
export type Shared = {
  readonly prepared: (state: EvaluatedState, viewpoint: PlanarViewpoint, source: Source, k: number) => Prepared[];
  readonly hatch: (shapes: readonly Prepared[], p: Prepared, hatch: Hatch) => HatchInk;
  readonly runs: (shapes: readonly Prepared[], includeFilled: boolean) => readonly OutlineRun[];
};

/** 🧺️ A new, empty {@link Shared}. */
export function sharedOf(): Shared {
  const prepared = new Map<EvaluatedState["shapes"], Map<string, Prepared[]>>();
  const hatches = new Map<readonly Prepared[], Map<Prepared, HatchInk>>();
  const runs = new Map<readonly Prepared[], Map<boolean, readonly OutlineRun[]>>();
  const held = <K, V>(map: Map<K, V>, key: K, make: () => V): V => {
    const known = map.get(key);
    if (known !== undefined) return known;
    const made = make();
    map.set(key, made);
    return made;
  };
  return {
    prepared: (state, viewpoint, source, k) => held(held(prepared, state.shapes, () => new Map<string, Prepared[]>()), `${viewpoint}|${k}`, () => prepare(state, viewpoint, source, k)),
    hatch: (shapes, p, hatch) => held(held(hatches, shapes, () => new Map<Prepared, HatchInk>()), p, () => hatchInk(shapes, p, hatch)),
    runs: (shapes, includeFilled) => held(held(runs, shapes, () => new Map<boolean, readonly OutlineRun[]>()), includeFilled, () => [...outlineRuns(shapes, includeFilled)]),
  };
}

/** 🧊️ The shapes a level of detail draws: those of the `roles`, plus, for every thermal region the roles would leave unpainted, its largest dropped shape, so a heatmap keeps every value it carries. Order and z order stay those of {@link prepare}. */
export function selectRoles(shapes: readonly Prepared[], roles: readonly ShapeRole[]): Prepared[] {
  const keep = new Set(shapes.filter((p) => roles.includes(p.shape.role)));
  const painted = new Set([...keep].flatMap((p) => regionsOf(p.shape)));
  const area = (p: Prepared): number => (p.box.maxX - p.box.minX) * (p.box.maxY - p.box.minY);
  for (const p of [...shapes].sort((a, b) => area(b) - area(a))) {
    if (keep.has(p)) continue;
    const missing = regionsOf(p.shape).filter((region) => !painted.has(region));
    if (missing.length === 0) continue;
    keep.add(p);
    for (const region of missing) painted.add(region);
  }
  return shapes.filter((p) => keep.has(p));
}

function hash(text: string): number {
  let h = 2166136261;
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
  return h >>> 0;
}

function unitRandom(seed: number): number {
  let x = seed || 1;
  x ^= x << 13;
  x ^= x >>> 17;
  x ^= x << 5;
  return (x >>> 0) / 4294967296;
}

/** ▤️ The hatch of a shape in paper millimetres: line segments (`lines`, `cross`) clipped to the rings, and dot centres (`dots` regular, `stipple` jittered deterministically by shape id) inside them. The pattern is anchored at the paper origin, so neighbouring shapes continue one another. */
export function hatchOf(rings: readonly Ring[], hatch: Hatch, id: string): { readonly lines: readonly (readonly [Vec, Vec])[]; readonly dots: readonly Vec[] } {
  const box = boxOf(rings);
  if (box === null || !(hatch.spacingMm > 0)) return { lines: [], dots: [] };
  const s = hatch.spacingMm;
  const theta = (hatch.angleDeg * Math.PI) / 180;
  const family = (angle: number): [Vec, Vec][] => {
    const u = { x: portable.cos(angle), y: -portable.sin(angle) };
    const n = { x: portable.sin(angle), y: portable.cos(angle) };
    const corners = [{ x: box.minX, y: box.minY }, { x: box.maxX, y: box.minY }, { x: box.maxX, y: box.maxY }, { x: box.minX, y: box.maxY }];
    const ts = corners.map((c) => c.x * n.x + c.y * n.y);
    const as = corners.map((c) => c.x * u.x + c.y * u.y);
    const a0 = Math.min(...as) - 1;
    const a1 = Math.max(...as) + 1;
    const out: [Vec, Vec][] = [];
    for (let i = Math.ceil(Math.min(...ts) / s), last = Math.floor(Math.max(...ts) / s); i <= last && out.length < HATCH_LIMIT; i++) {
      const t = i * s;
      const p = { x: n.x * t + u.x * a0, y: n.y * t + u.y * a0 };
      const q = { x: n.x * t + u.x * a1, y: n.y * t + u.y * a1 };
      out.push(...clipSegmentToRings(p, q, rings));
    }
    return out;
  };
  if (hatch.pattern === "lines") return { lines: family(theta), dots: [] };
  if (hatch.pattern === "cross") return { lines: [...family(theta), ...family(theta + Math.PI / 2)], dots: [] };
  const u = { x: portable.cos(theta), y: -portable.sin(theta) };
  const n = { x: portable.sin(theta), y: portable.cos(theta) };
  const corners = [{ x: box.minX, y: box.minY }, { x: box.maxX, y: box.minY }, { x: box.maxX, y: box.maxY }, { x: box.minX, y: box.maxY }];
  const is = corners.map((c) => c.x * u.x + c.y * u.y);
  const js = corners.map((c) => c.x * n.x + c.y * n.y);
  const dots: Vec[] = [];
  const seed = hash(id);
  for (let i = Math.floor(Math.min(...is) / s); i <= Math.ceil(Math.max(...is) / s) && dots.length < HATCH_LIMIT; i++)
    for (let j = Math.floor(Math.min(...js) / s); j <= Math.ceil(Math.max(...js) / s) && dots.length < HATCH_LIMIT; j++) {
      const jitter = hatch.pattern === "stipple" ? 0.35 : 0;
      const a = (i + (unitRandom(seed ^ Math.imul(i, 73856093) ^ Math.imul(j, 19349663)) - 0.5) * 2 * jitter) * s;
      const b = (j + (unitRandom(seed ^ Math.imul(j, 83492791) ^ Math.imul(i, 2654435761)) - 0.5) * 2 * jitter) * s;
      const p = { x: u.x * a + n.x * b, y: u.y * a + n.y * b };
      if (pointInside(p, rings)) dots.push(p);
    }
  return { lines: [], dots };
}

type HatchInk = { readonly commands: readonly PathCommand[]; readonly dots: readonly Vec[] };

function hatchInk(shapes: readonly Prepared[], p: Prepared, hatch: Hatch): HatchInk {
  const hiders = shapes.flatMap((q) => (q.occluder !== null && q.order > p.order ? [q.occluder] : []));
  const { lines, dots } = hatchOf(p.rings, hatch, p.shape.id);
  return {
    commands: lines.flatMap(([a, b]) => visibleRuns([a, b], false, hiders, CLIP_EPS_MM).flatMap((run) => commandsOf(run.points, false))),
    dots: dots.filter((d) => !hiders.some((h) => d.x >= h.box.minX && d.x <= h.box.maxX && d.y >= h.box.minY && d.y <= h.box.maxY && pointInside(d, h.rings))),
  };
}

/** 🖌️ Paints fills (one item per filled closed shape), hatches (graphic views only, clipped to their shape and hidden behind higher-z filled shapes) and, where requested, role-pen outlines with hidden lines removed. */
export function drawShapes(canvas: Canvas, ctx: Ctx, shapes: readonly Prepared[], shared: Shared, styleOf: (p: Prepared) => Style, outlineAll: boolean): void {
  const ink = ctx.colours.ink;
  const solid = ctx.options.view.endsWith("-solid");
  const material = solid && (ctx.options.paint ?? DEFAULT_PAINT) === "material";
  const detailed = ctx.options.scale.denominator <= 100;
  for (const p of shapes) {
    const filled = p.closed && p.shape.filled;
    if (!filled) continue;
    const style = styleOf(p);
    if (style.fill === null) continue;
    canvas.path("fill", `shape:${p.shape.id}`, ringsCommands(p.rings, true), {
      fill: style.fill,
      ...(style.outlineMm !== null ? { stroke: { color: ink, widthMm: style.outlineMm, cap: "round", join: "round" } } : solid && p.paint !== null && style.fill.opacity === undefined ? { stroke: { color: style.fill.color!, widthMm: SEAM_MM, cap: "round", join: "round" } } : {}),
      ...(style.value ? { value: style.value } : {}),
      bone: p.shape.bone,
      ...(p.shape.region ? { region: p.shape.region } : {}),
    });
  }
  if (!ANALYTIC_VIEWS.includes(ctx.options.view)) drawHatches(canvas, ctx, shapes, shared);
  const edged = solid && !outlineAll && shapes.some((p) => p.paint !== null);
  const tones = new Map<Prepared, string | null>();
  const narrow = (p: Prepared, penMm: number): boolean => meanWidth(p.rings) < NARROW_PENS * penMm;
  const laced = (p: Prepared, penMm: number): boolean => {
    const lace = shapes.flatMap((q) => (q.order > p.order && q.occluder !== null && q.shape.material === p.shape.material && reaching(p.box, q.box) && narrow(q, penMm) ? [q.occluder] : []));
    return lace.length > 0 && hiddenShare(p.rings, p.rings.flatMap((ring) => visibleRuns(ring, true, lace, CLIP_EPS_MM).map((run) => (run.closed && run.points.length > 0 ? [...run.points, run.points[0]!] : run.points)))) >= LACED_SHARE;
  };
  const toneOf = (p: Prepared, penMm: number): string | null => {
    let tone = tones.get(p);
    if (tone === undefined) {
      const fill = material && p.paint !== null && p.shape.cut !== true ? styleOf(p).fill : null;
      const pens = meanWidth(p.rings) / penMm;
      tones.set(p, (tone = fill?.color === undefined || fill.opacity !== undefined ? null : outlineTone(ctx.theme, fill.color, pens >= NARROW_PENS && laced(p, penMm) ? 0 : pens)));
    }
    return tone;
  };
  for (const { p, run, n } of shared.runs(shapes, outlineAll || (edged && detailed))) {
    const filled = p.closed && p.shape.filled;
    if (edged && filled && p.paint === null) continue;
    const coloured = material && !filled && p.paint !== null && p.shape.cut !== true;
    const widthMm = edged && filled && p.shape.cut !== true ? p.weightMm * 0.5 : p.weightMm;
    canvas.path(ROLE_LAYER[p.shape.role], `outline:${p.shape.id}:${n}`, commandsOf(run.points, run.closed), {
      stroke: { color: coloured ? themedColour(ctx.theme, p.paint.colour) : ((filled ? toneOf(p, widthMm) : null) ?? ink), widthMm, cap: "round", join: "round" },
      bone: p.shape.bone,
      ...(p.shape.region ? { region: p.shape.region } : {}),
    });
  }
}

/** ▤️ Paints the hatches of the shapes (graphic views): clipped to their shape and hidden behind higher-z filled shapes, translucent in solid views. */
export function drawHatches(canvas: Canvas, ctx: Ctx, shapes: readonly Prepared[], shared: Shared): void {
  const ink = ctx.colours.ink;
  const solid = ctx.options.view.endsWith("-solid");
  const material = solid && (ctx.options.paint ?? DEFAULT_PAINT) === "material";
  for (const p of shapes) {
    const pen = material && p.shape.cut === true && p.paint !== null && !p.paint.ground && p.paint.opacity === 1 ? ctx.colours.background : ink;
    if (p.hatch === null || !p.closed || !p.shape.filled || p.shape.role === "glazing") continue;
    const { commands, dots } = shared.hatch(shapes, p, p.hatch);
    const identity = { bone: p.shape.bone, ...(p.shape.region ? { region: p.shape.region } : {}) };
    if (commands.length > 0) canvas.path("texture", `hatch:${p.shape.id}`, commands, { stroke: { color: pen, widthMm: p.hatch.penMm, cap: "butt", ...(solid ? { opacity: 0.55 } : {}) }, ...identity });
    const radius = p.hatch.penMm / 2;
    if (dots.length > 0) canvas.path("texture", `hatch-dots:${p.shape.id}`, dots.flatMap((d) => circleCommands(d, radius)), { fill: { color: pen, ...(solid ? { opacity: 0.55 } : {}) }, ...identity });
  }
}

export type OutlineRun = { readonly p: Prepared; readonly run: Run; readonly n: number };

const joined = (a: Prepared, b: Prepared): boolean => a.shape.region !== undefined && a.shape.region === b.shape.region && (a.shape.bone === b.shape.bone || a.parent === b.shape.bone || b.parent === a.shape.bone);

/** 📦️ Whether an occluder of this box can hide any point of an outline of that box. */
const reaching = (box: Prepared["box"], other: Prepared["box"]): boolean => box.minX <= other.maxX + CLIP_EPS_MM && box.maxX >= other.minX - CLIP_EPS_MM && box.minY <= other.maxY + CLIP_EPS_MM && box.maxY >= other.minY - CLIP_EPS_MM;

/** ✂️ The visible outline runs of every shape (filled closed shapes only when `includeFilled`): hidden lines behind higher-z filled shapes are removed, and filled shapes of one region on the same or adjacent bones hide each other's inner outlines so they read as one silhouette. Unfilled strokes (lines, paths, unfilled rings and rects) take no part in that merge: a drawn detail inside a same-region body survives unless a nearer filled shape genuinely covers it. */
export function* outlineRuns(shapes: readonly Prepared[], includeFilled: boolean): Generator<OutlineRun> {
  for (const p of shapes) {
    if (p.shape.mask === true || (p.closed && p.shape.filled && !includeFilled)) continue;
    const merges = p.closed && p.shape.filled;
    const hiders = shapes.flatMap((q) => (q.occluder !== null && q !== p && reaching(p.box, q.occluder.box) && (q.order > p.order || (merges && p.paint === null && joined(p, q))) ? [q.occluder] : []));
    const mates = merges && p.surface !== null ? shapes.flatMap((q) => (q !== p && q.surface === p.surface && q.box.minX <= p.box.maxX + PROBE_MM && q.box.maxX >= p.box.minX - PROBE_MM && q.box.minY <= p.box.maxY + PROBE_MM && q.box.maxY >= p.box.minY - PROBE_MM ? [{ rings: q.rings, box: q.box }] : [])) : [];
    let n = 0;
    for (const run of runsOf(p, hiders, mates)) yield { p, run, n: n++ };
  }
}

type Outlined = { readonly rings: Prepared["rings"]; readonly closed: boolean; readonly hiders: readonly Occluder[]; readonly mates: readonly Occluder[]; readonly runs: readonly Run[] };

const OUTLINED = new WeakMap<Prepared["rings"][number], Outlined[]>();

const sameRings = (a: Prepared["rings"], b: Prepared["rings"]): boolean => a.length === b.length && a.every((ring, i) => ring === b[i]);

const sameOccluders = (a: readonly Occluder[], b: readonly Occluder[]): boolean => a.length === b.length && a.every((occluder, i) => sameRings(occluder.rings, b[i]!.rings));

/** ♻️ The visible runs of the outline of a shape, kept while its rings and the rings that hide and join it are the same. */
function runsOf(p: Prepared, hiders: readonly Occluder[], mates: readonly Occluder[]): readonly Run[] {
  const first = p.rings[0];
  if (first === undefined) return [];
  let kept = OUTLINED.get(first);
  if (kept === undefined) OUTLINED.set(first, (kept = []));
  const hit = kept.find((entry) => entry.closed === p.closed && sameRings(entry.rings, p.rings) && sameOccluders(entry.hiders, hiders) && sameOccluders(entry.mates, mates));
  if (hit !== undefined) return hit.runs;
  const own = { rings: p.rings, box: p.box };
  const runs = p.rings.flatMap((ring) => boundaryRuns(visibleRuns(ring, p.closed, hiders, CLIP_EPS_MM), own, mates, PROBE_MM));
  kept.push({ rings: p.rings, closed: p.closed, hiders, mates, runs });
  if (kept.length > 4) kept.shift();
  return runs;
}

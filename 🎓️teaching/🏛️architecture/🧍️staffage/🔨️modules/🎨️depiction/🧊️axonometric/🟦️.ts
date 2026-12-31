/** 🧊️ The axonometric depiction: the 3D volume of an evaluated state drawn as an orthographic axonometric view in the seven representations, as clean vector items of a {@link DrawingScene} (no raster).
 *
 * Pipeline, one source for every step: the bone frames of `evaluate` pose the tessellated solids of the volume (./🧱️mesh, the kernel tessellator within 0.02 paper millimetres of the true surfaces, the same glyph placements as `modelOf` in ../../🧊️volume/🧷️frames); the camera is the fourth camera of ../🔭️views (isometric, ISO 5456-3 dimetric or free, the vertical axis true to scale);
 * exact hidden-surface removal (./📐️visibility) leaves, per solid, the visible faces as convex polygons that ./🖇️stitch merges per solid and shading band into one clean outline path; the visible silhouette, crease and interpenetration lines come from ./🧭️edges and the same exact hidden-line removal and are stroked with the pens of the authored representation of the scale (of the style registry for a styled body).
 * Memory follows the drawing, not the number of solids: a triangle that a nearer one covers is left out at once, the visible polygons of a part are merged into its outlines as soon as its last triangle is done, and the edges of a part and the crossings of a pair of parts are tested for visibility and dropped as soon as they are found.
 * Level of detail is the individually authored volume of the scale (its own `body`, `thermal` and `structure` solids, never a filtered copy of another scale) and the role pens of the representation (a realistic role whose pen is `null` at that scale is not drawn; a styled body keeps every solid, and a role the style has no pen for is filled and only lacks its outline), nothing else. The seven views use the colours, ramps, hatch patterns, values and legends of the planar views (`baseStyle`, `thermalView`, `memberView`); the arrows, arcs and centre of mass of the analytic views are the 3D glyph solids of the model; the air flow of the thermal view is not a solid here but the flow layers of `flowView`, projected through this camera.
 *
 * What is to scale: see {@link axonometricCamera}. Deterministic in `(state, options, analysis)`. Expensive: progress and cancellation go through the checkpoints of the generator ({@link Checkpoint}), driven by `depict(..., control)` or `depictAsync`.
 *
 * @see ../🔭️views/🟦️.ts — the camera and its scale
 * @see ./📐️visibility/🟦️.ts — hidden-surface and hidden-line removal
 */
import type { ShapeRole, Slug, Text } from "../../../🧬️schema/🟦️.ts";
import type { Shape } from "../../../🧬️schema/🟦️.ts";
import type { Fill, Legend, StructuralResult, ThermalField, LayerId, PathCommand } from "../../🔗️contracts/🟦️.ts";
import { formatNumber } from "../../📐️units/🟦️.ts";
import { type Analytic, Slots, frameDataOf, glyphPaintOf } from "../../🧊️volume/🧷️frames/🟦️.ts";
import { lineLook, outlineWidthMm, solidLook, styleLineLook, styleSolidLook } from "../../🧊️volume/🎨️looks/🟦️.ts";
import { type StyledVolume, styledAssetOf } from "../../🧊️volume/🧊️solids/🟦️.ts";
import { memberLook } from "../../🧊️volume/🏗️structure/🟦️.ts";
import { thermalLook } from "../../🧊️volume/🌡️thermal/🟦️.ts";
import { eligibleBones, forceList, longestArrowMm, memberView, momentList } from "../🏗️structural-view/🟦️.ts";
import { magnitude } from "../../🏗️structure/📽️projection/🟦️.ts";
import { type Canvas, type Ctx } from "../🧱️canvas/🟦️.ts";
import { commandsOf } from "../📐️geometry/🟦️.ts";
import { legendOf, overlayColours, tx } from "../🖍️palette/🟦️.ts";
import { type AnalyticView, type Prepared, type Source, type Style, baseStyle, shapePaints, surfaceKey } from "../🧩️shapes/🟦️.ts";
import { DEFAULT_PAINT, NARROW_PENS, meanWidth, narrowTone, paintsOf } from "../🖌️paint/🟦️.ts";
import { thermalView } from "../🌡️thermal-view/🟦️.ts";
import { ViewMissingError, type AxonometricCamera } from "../🔭️views/🟦️.ts";
import type { Checkpoint } from "../⏳️steps/🟦️.ts";
import { type Soup, type Part, poseSoup, surfacesAt } from "./🧱️mesh/🟦️.ts";
import { modeOf } from "../../🔗️contracts/🟦️.ts";
import { type Candidate, joinFinder, partEdges, seamsOf, subtractIntervals, trianglesOf } from "./🧭️edges/🟦️.ts";
import { type Path, chainOf, unionOf } from "./🖇️stitch/🟦️.ts";
import { Polygons, Visibility, toleranceOf } from "./📐️visibility/🟦️.ts";
import { bandOf, shaded } from "./🌗️shading/🟦️.ts";

export { qualityAt, CHORD_PAPER_MM } from "./🧱️mesh/🟦️.ts";
export { CREASE_RAD } from "./🧭️edges/🟦️.ts";
export { Visibility, toleranceOf } from "./📐️visibility/🟦️.ts";
export { BANDS, LIGHT, SHADE_AMOUNTS, SHADOW, bandOf, shaded } from "./🌗️shading/🟦️.ts";


const PERMILLE = 1000;
const LABELS = {
  pose: tx("Posing the volume", "Volumen wird positioniert"),
  surfaces: tx("Removing hidden surfaces", "Verdeckte Flächen werden entfernt"),
  lines: tx("Finding visible lines", "Sichtbare Linien werden gesucht"),
  paint: tx("Drawing", "Zeichne"),
} as const;
const STEP = 400;
const QUANTUM = 1e-7;

/** 🌍️ How far in metres modelled ground may fall short of the footprint and still count as the whole ground. */
const SITE_TOLERANCE_M = 1e-3;
const SEAM_MM = 0.05;
const GLYPH_PEN_MM = 0.18;

/** 📐️ What the depiction of a figure leaves for the shared annotations of `depict`: the camera, the legends of the analytic view, the true height of the posed solids and the number of visible solids. */
export type AxonometricFigure = { readonly camera: AxonometricCamera; readonly legends: readonly Legend[]; readonly heightM: number; readonly visibleSolids: number };

/** 🧮️ The analyses the analytic views read. */
export type Analysis3d = { readonly thermal?: ThermalField; readonly structure?: StructuralResult };

/** ⚙️ How the figure is drawn besides the context: whether glyph bodies get outlines (for CAD scenes) and the overhang of the ground outline in metres (`null` draws no ground; solids of role `ground` that span the whole footprint are the ground, so no outline is added). */
export type FigureOptions = { readonly glyphEdges?: boolean; readonly groundOverhangM: number | null; readonly framing?: boolean };

const SHAPE_STUB = { kind: "polygon", points: [] } as const;

const layerOf = (role: ShapeRole): LayerId => role;

function arrowLegend(ctx: Ctx, max: number, longestMm: number): Legend {
  return legendOf({
    title: tx("Force arrows", "Kraftpfeile"),
    quantity: "force",
    unit: "N",
    scale: { min: 0, centre: 0, max },
    colourAt: () => overlayColours(ctx.theme).applied,
    convention: tx(
      "Three-dimensional arrows with the head on the point of application, world axes x ahead, y up, z left. Red = applied load, teal = reaction, grey = weight, orange = inertia; the centre of mass is the dark sphere. An arrow is foreshortened by the projection like any other line.",
      "Dreidimensionale Pfeile mit der Spitze im Angriffspunkt, Weltachsen x voraus, y oben, z links. Rot = äußere Last, Türkis = Reaktion, Grau = Gewicht, Orange = Trägheit; der Massenschwerpunkt ist die dunkle Kugel. Ein Pfeil wird wie jede Linie von der Projektion verkürzt.",
    ),
    interpretation: tx(`Arrow length is proportional to |F| (minimum 1.5 mm of paper): ${formatNumber(longestMm, 0, "en")} mm ≙ ${formatNumber(max, 1, "en")} N before the projection.`, `Die Pfeillänge ist proportional zu |F| (mindestens 1,5 mm Papier): ${formatNumber(longestMm, 0, "de")} mm ≙ ${formatNumber(max, 1, "de")} N vor der Projektion.`),
  });
}

function arcLegend(ctx: Ctx, max: number): Legend {
  return legendOf({
    title: tx("Moment arcs", "Momentbögen"),
    quantity: "moment",
    unit: "N·m",
    scale: { min: 0, centre: 0, max },
    colourAt: () => overlayColours(ctx.theme).joint,
    convention: tx(
      "A 270 degree arc with an arrow head about the axis of the moment vector M = r × F, in the right-handed sense of the picture's frame; orange = joint moment, teal = reaction, red = applied couple.",
      "Ein 270-Grad-Bogen mit Pfeilspitze um die Achse des Momentvektors M = r × F im Rechtssystem des Bildes; Orange = Gelenkmoment, Türkis = Reaktion, Rot = äußeres Kräftepaar.",
    ),
    interpretation: tx(`The arc radius grows with √|M| from 1.6 mm to 4.8 mm of paper (4.8 mm ≙ ${formatNumber(max, 1, "en")} N·m).`, `Der Bogenradius wächst mit √|M| von 1,6 mm auf 4,8 mm Papier (4,8 mm ≙ ${formatNumber(max, 1, "de")} N·m).`),
  });
}

type Segment = readonly [number, number, number, number];

/** 🖌️ Draws the figure of the context's state into the canvas: the fills per solid, the visible lines and the ground outline. A generator that yields a {@link Checkpoint} between its steps (every few hundred triangles). Throws `ViewMissingError` for a scale whose volume is not authored: the solids are those of the list of the view's mode (tone views `body`, `thermal`, forces and moments `structure`) at that scale, never another scale's. */
export function* drawAxonometric(canvas: Canvas, ctx: Ctx, source: Source, analytic: Analysis3d, figure: FigureOptions): Generator<Checkpoint, AxonometricFigure> {
  const { state, options, k, theme, colours } = ctx;
  const camera = ctx.camera;
  if (camera === undefined) throw new Error("an axonometric depiction needs ctx.camera");
  const view = options.view;
  const denominator = options.scale.denominator;
  const mode = modeOf(view);
  const styled = state.styled !== undefined && mode === "body" ? state.styled : undefined;
  const style = styled?.style;
  if (styled === undefined && state.asset.volumes[`${denominator}` as "50"]?.status !== "authored") throw new ViewMissingError(state.asset.id, "axonometric");
  const asset = styled === undefined ? state.asset : styledAssetOf(state.asset, styled, denominator);
  const mm = denominator / 1000;
  const heightM = asset.dimensions.heightM;
  const surfaces = surfacesAt(asset, denominator, mode);
  const slots = new Slots();
  const eligible = eligibleBones(asset, heightM);
  const range = options.range;
  const fixed =
    view === "dark-solid" || view === "light-solid" ? { [view]: style === undefined ? solidLook(view === "dark-solid" ? "dark" : "light", view, surfaces) : styleSolidLook(style, view === "dark-solid" ? "dark" : "light", view, surfaces) }
    : view === "dark-line" || view === "light-line" ? { [view]: style === undefined ? lineLook(view === "dark-line" ? "dark" : "light", view) : styleLineLook(style, view === "dark-line" ? "dark" : "light", view) }
    : {};
  const frame = frameDataOf(
    {
      asset,
      views: [view],
      theme,
      mm,
      longestMm: longestArrowMm(heightM / mm),
      looks: {
        thermal: view === "thermal" ? thermalLook(asset, { quantity: options.thermalQuantity, range, theme }, surfaces) : undefined,
        forces: view === "forces" ? memberLook(asset, { view: "forces", quantity: options.forceQuantity, range, theme, eligible }, surfaces) : undefined,
        moments: view === "moments" ? memberLook(asset, { view: "moments", quantity: "moment", range, theme, eligible }, surfaces) : undefined,
        fixed,
      },
      slots,
    },
    state,
    analytic as Analytic,
  );

  yield { done: 0, total: PERMILLE, label: LABELS.pose };
  const soup: Soup = poseSoup(asset, frame, slots.map, denominator, mode, camera.normalisation);
  const parts = soup.parts;
  const pens = source.pens;
  const drawn = parts.map((p) => p.kind === "glyph" || style !== undefined || pens[p.role] !== null);
  const paints = paintsOf(asset);
  const materialOfPart = (p: Part): Slug | undefined => (style === undefined && p.kind === "solid" ? p.solid?.material : undefined);
  const translucent = parts.map((p) => (options.paint !== "tone" && view.endsWith("-solid") ? (paints.get(materialOfPart(p) ?? "")?.opacity ?? 1) < 1 : false));
  const glazing = parts.map((p, i) => translucent[i]! || (style === undefined && p.kind === "solid" && p.role === "glazing"));

  const nrm = camera.normalisation;
  const { right, up, toward } = camera;
  const count = soup.vertices.length / 3;
  const vertices = new Float64Array(soup.vertices.length);
  let ox = Infinity, oy = Infinity, oz = Infinity, px = -Infinity, py = -Infinity, pz = -Infinity;
  for (let i = 0; i < count; i++) {
    const X = soup.vertices[3 * i]!, Y = soup.vertices[3 * i + 1]!, Z = soup.vertices[3 * i + 2]!;
    const x = nrm * (right.x * Z + right.y * Y + right.z * X);
    const y = nrm * (up.x * Z + up.y * Y + up.z * X);
    const z = nrm * (toward.x * Z + toward.y * Y + toward.z * X);
    vertices[3 * i] = x; vertices[3 * i + 1] = y; vertices[3 * i + 2] = z;
    ox = Math.min(ox, x); oy = Math.min(oy, y); oz = Math.min(oz, z); px = Math.max(px, x); py = Math.max(py, y); pz = Math.max(pz, z);
  }
  const extent = count === 0 ? 1 : Math.max(px - ox, py - oy, pz - oz);
  const triangleCount = soup.indices.length / 3;
  const opaque = new Uint8Array(triangleCount);
  for (let t = 0; t < triangleCount; t++) {
    const part = soup.part[t]!;
    opaque[t] = drawn[part] === true && !glazing[part] ? 1 : 0;
  }
  const vis = figure.framing ? null : new Visibility({ vertices, indices: soup.indices, opaque }, toleranceOf(extent));
  const toPaper = (x: number, y: number): [number, number] => [x * k, -y * k];

  const outline = style === undefined ? undefined : outlineWidthMm(style, denominator, (asset.volumes[`${denominator}` as "50"] as StyledVolume).outlineMm);
  if (figure.framing && count > 0) {
    const padding = Math.max(outline ?? 0, SEAM_MM, GLYPH_PEN_MM, ...Object.values(pens).map(pen => pen ?? 0)) / 2;
    canvas.reach({ x: ox * k - padding, y: -py * k - padding });
    canvas.reach({ x: px * k + padding, y: -oy * k + padding });
  }

  let bottom = Infinity, top = -Infinity;
  for (const [index, p] of parts.entries()) {
    if (p.kind !== "solid" || !drawn[index]) continue;
    for (let t = p.first; t < p.first + p.count; t++) for (let c = 0; c < 3; c++) {
      const y = soup.vertices[3 * soup.indices[3 * t + c]! + 1]!;
      bottom = Math.min(bottom, y);
      top = Math.max(top, y);
    }
  }

  const banded = view.endsWith("-solid") && options.shading !== "flat" && (style === undefined || style.look.shading === "lit");
  const pieces: Map<number, Map<number, Path[]>> = new Map();
  const pools: readonly Polygons[] = [new Polygons(), new Polygons(), new Polygons(), new Polygons()];
  let open = -1;
  const merge = (): void => {
    for (const [band, pool] of pools.entries()) {
      if (pool.count === 0) continue;
      (pieces.get(open) ?? pieces.set(open, new Map()).get(open)!).set(band, unionOf(pool, QUANTUM));
      pool.clear();
    }
  };
  for (let start = 0; vis !== null && start < triangleCount; start += STEP) {
    yield { done: Math.round(100 + (500 * start) / Math.max(1, triangleCount)), total: PERMILLE, label: LABELS.surfaces };
    for (let t = start; t < Math.min(triangleCount, start + STEP); t++) {
      const part = soup.part[t]!;
      if (part !== open) {
        merge();
        open = part;
      }
      if (!drawn[part] || !vis.isLive(t)) continue;
      let band = BANDS_TOP;
      if (banded && parts[part]!.kind === "solid" && !glazing[part]) {
        const a = soup.indices[3 * t]! * 3, b = soup.indices[3 * t + 1]! * 3, c = soup.indices[3 * t + 2]! * 3;
        const ux = vertices[b]! - vertices[a]!, uy = vertices[b + 1]! - vertices[a + 1]!, uz = vertices[b + 2]! - vertices[a + 2]!, wx = vertices[c]! - vertices[a]!, wy = vertices[c + 1]! - vertices[a + 1]!, wz = vertices[c + 2]! - vertices[a + 2]!;
        band = bandOf(uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx);
      }
      vis.fragmentsInto(t, pools[band]!);
    }
  }
  merge();

  const prepared = new Map<number, Prepared>();
  const parents = new Map(asset.rig.bones.map((b) => [b.id, b.parent]));
  const visibleParts = figure.framing ? parts.flatMap((_, index) => drawn[index] ? [index] : []) : [...pieces.keys()].sort((a, b) => a - b);
  visibleParts.forEach((part, order) => {
    const p = parts[part]!;
    if (p.kind !== "solid") return;
    const regions = p.regions;
    const shape = { ...SHAPE_STUB, id: p.id, bone: (p.solid?.part === "support" || p.solid?.part === "mass" ? "" : (p.solid?.member ?? p.bone))!, role: p.role, z: order, filled: true, tone: p.tone, ...(regions.length === 1 ? { region: regions[0]! } : regions.length > 1 ? { regions } : {}), ...(materialOfPart(p) === undefined ? {} : { material: materialOfPart(p) }) } as unknown as Shape;
    prepared.set(part, { shape, rings: [], closed: true, box: { minX: 0, minY: 0, maxX: 0, maxY: 0 }, order, occluder: null, weightMm: pens[p.role] ?? 0, hatch: null, parent: parents.get(p.bone!) ?? null, paint: null, surface: paints.has(materialOfPart(p) ?? "") && (p.role === "body" || p.role === "ground") ? surfaceKey(shape, paints.get(materialOfPart(p)!)!.ground) : null });
  });
  const painted = shapePaints(asset, [...prepared.values()].map((p) => p.shape));
  [...prepared].forEach(([part, p], i) => prepared.set(part, { ...p, paint: painted[i]! }));
  const visibleSolids = [...prepared.values()];

  const legends: Legend[] = [];
  let analyticView: AnalyticView | null = null;
  if (view === "thermal") {
    const field = analytic.thermal;
    if (field === undefined) throw new Error("the thermal view needs a solved thermal field");
    analyticView = thermalView(ctx, visibleSolids, field);
    legends.push(...analyticView.legends);
  } else if (view === "forces" || view === "moments") {
    const result = analytic.structure;
    if (result === undefined) throw new Error(`the ${view} view needs a solved structural result`);
    const members = memberView(ctx, visibleSolids, result, view === "forces" ? options.forceQuantity : "moment", options.patterns);
    analyticView = { styleOf: members.styleOf, overlay: () => {}, legends: [members.legend] };
    legends.push(members.legend);
    const longestMm = longestArrowMm(heightM / mm);
    if (view === "forces") {
      const max = Math.max(0, ...forceList(state, result).map((f) => magnitude(f.force)));
      if (max > 0) legends.push(arrowLegend(ctx, max, longestMm));
    } else {
      const max = Math.max(0, ...momentList(state, result).map((a) => magnitude(a.m)));
      if (max > 0) legends.push(arcLegend(ctx, max));
    }
  }
  const swatches = new Map(parts.flatMap((p) => (p.kind === "solid" && p.solid?.swatch !== undefined ? [[p.id, p.solid.swatch] as const] : [])));
  const styleOf: (p: Prepared) => Style =
    style !== undefined ? (p) => ({ fill: { color: view.endsWith("-line") ? style.paper[theme] : style.swatches[swatches.get(p.shape.id)!]![theme] }, outlineMm: null })
    : analyticView ? analyticView.styleOf
    : baseStyle(view, theme, denominator <= 100, options.paint);

  yield { done: 600, total: PERMILLE, label: LABELS.paint };
  const order = [...pieces.keys()].sort((a, b) => Number(glazing[a]) - Number(glazing[b]) || a - b);
  const tones = new Map<number, string>();
  const toned = style === undefined && view.endsWith("-solid") && (options.paint ?? DEFAULT_PAINT) === "material";
  const slotOf = (p: Part): { readonly kind: "arrow" | "arc" | "mass"; readonly material: Slug; readonly detail: string } | undefined => [...slots.map.values()].find((s) => p.material === s.material);
  for (const part of order) {
    const p = parts[part]!;
    const byBand = pieces.get(part)!;
    let base: Fill | null;
    let value: Style["value"];
    if (p.kind === "solid") {
      const style = styleOf(prepared.get(part)!);
      base = style.fill;
      value = style.value;
    } else {
      const slot = slotOf(p);
      const paint = slot === undefined ? undefined : glyphPaintOf(slot, theme);
      base = paint === undefined ? null : { color: paint.hex, ...(paint.alpha < 1 ? { opacity: paint.alpha } : {}) };
      value = undefined;
    }
    if (base === null) continue;
    if (toned && p.kind === "solid" && base.color !== undefined && base.opacity === undefined && prepared.get(part)!.paint !== null && meanWidth([...byBand.values()].flat().map((ring) => pointsOf(ring, toPaper))) < NARROW_PENS * (pens[p.role] ?? 0) * 0.5) tones.set(part, narrowTone(theme, base.color));
    for (const band of [...byBand.keys()].sort((a, b) => a - b)) {
      const rings = byBand.get(band)!;
      if (rings.length === 0) continue;
      const fill: Fill = banded && p.kind === "solid" && !glazing[part] ? { ...base, color: shaded(base.color, band) } : base;
      const commands: PathCommand[] = rings.flatMap((ring) => commandsOf(pointsOf(ring, toPaper), true));
      const seam = view.endsWith("-solid") && fill.opacity === undefined && fill.pattern === undefined;
      canvas.path("fill", banded && byBand.size > 1 ? `shape:${p.id}:band-${band}` : `shape:${p.id}`, commands, {
        fill,
        ...(seam ? { stroke: { color: fill.color, widthMm: SEAM_MM, cap: "round" as const, join: "round" as const } } : {}),
        ...(value ? { value } : {}),
        ...(p.bone === null ? {} : { bone: p.bone }),
        ...(p.regions.length === 1 ? { region: p.regions[0]! } : {}),
      });
    }
  }

  yield { done: 600, total: PERMILLE, label: LABELS.lines };
  const multiplier = view.endsWith("-line") ? 1 : view.endsWith("-solid") ? (style === undefined ? (denominator <= 100 ? 0.5 : 0) : outline === undefined ? 0 : 1) : 0.5;
  const include = (part: number): boolean => drawn[part] === true && (parts[part]!.kind === "solid" || figure.glyphEdges === true);
  const groups = new Map<string, { id: string; layer: LayerId; widthMm: number; colour: string; segments: Segment[]; bone: Slug | null }>();
  const penOf = (part: number): number => {
    if (parts[part]!.kind === "glyph") return GLYPH_PEN_MM;
    const pen = pens[parts[part]!.role] ?? 0;
    return pen > 0 && outline !== undefined && view.endsWith("-solid") ? outline : pen;
  };
  const group = (key: string, id: string, layer: LayerId, widthMm: number, colour: string, bone: Slug | null): Segment[] => (groups.get(key) ?? groups.set(key, { id, layer, widthMm, colour, segments: [], bone }).get(key)!).segments;
  const surfaceOf = (part: number): string | null => prepared.get(part)?.surface ?? null;
  let seams: ReturnType<typeof seamsOf> | null = null;
  const mesh = { vertices, indices: soup.indices, part: soup.part };
  const stroke = (c: Candidate): void => {
    const seen = vis!.visible(c.a, c.b, c.triangles);
    if (seen.length === 0) return;
    if (paints.size > 0) seams ??= seamsOf(mesh, surfaceOf);
    const intervals = seams === null ? seen : subtractIntervals(seen, seams(c));
    if (intervals.length === 0) return;
    let owner = c.part;
    if (c.kind === "join") owner = penOf(c.part) <= penOf(c.other) ? c.part : c.other;
    const p = parts[owner]!;
    const key = c.kind === "join" ? `join:${parts[c.part]!.id}:${parts[c.other]!.id}` : `edge:${p.id}`;
    const target = group(key, key, p.kind === "glyph" ? "forces" : layerOf(p.role), penOf(owner) * multiplier, tones.get(owner) ?? (c.kind === "join" ? (tones.get(c.part) ?? tones.get(c.other)) : undefined) ?? colours.ink, p.bone);
    for (const [t0, t1] of intervals) target.push([c.a[0] + (c.b[0] - c.a[0]) * t0, c.a[1] + (c.b[1] - c.a[1]) * t0, c.a[0] + (c.b[0] - c.a[0]) * t1, c.a[1] + (c.b[1] - c.a[1]) * t1]);
  };
  if (vis !== null && multiplier !== 0) {
    let since = STEP;
    for (const [part, triangles] of trianglesOf(mesh, include)) {
      if (since >= STEP) {
        since = 0;
        yield { done: Math.round(600 + (150 * part) / parts.length), total: PERMILLE, label: LABELS.lines };
      }
      const made = parts[part]!;
      for (const candidate of partEdges(mesh, part, triangles, made.kind === "solid" && made.solid?.kind === "loft")) stroke(candidate);
      since += triangles.length;
    }
    const joins = joinFinder(mesh, include, parts.length);
    for (let i = 0; i < parts.length; i++)
      for (const j of joins.from(i)) {
        if (since >= STEP) {
          since = 0;
          yield { done: Math.round(750 + (150 * i) / parts.length), total: PERMILLE, label: LABELS.lines };
        }
        const found = joins.between(i, j);
        for (const candidate of found) stroke(candidate);
        since += found.length + 1;
      }
  }
  for (const key of [...groups.keys()].sort()) {
    const g = groups.get(key)!;
    if (!(g.widthMm > 0)) continue;
    const commands = chainOf(g.segments, QUANTUM).flatMap((path) => commandsOf(pointsOf(path, toPaper), path.closed));
    if (commands.length === 0) continue;
    canvas.path(g.layer, g.id, commands, { stroke: { color: g.colour, widthMm: g.widthMm, cap: "round", join: "round" }, ...(g.bone === null ? {} : { bone: g.bone }) });
  }

  if (figure.groundOverhangM !== null && count > 0) {
    let x0 = Infinity, x1 = -Infinity, z0 = Infinity, z1 = -Infinity;
    const site = [Infinity, -Infinity, Infinity, -Infinity];
    parts.forEach((p, index) => {
      if (p.kind !== "solid" || !drawn[index]) return;
      for (let t = p.first; t < p.first + p.count; t++) for (let c = 0; c < 3; c++) {
        const v = soup.indices[3 * t + c]!;
        x0 = Math.min(x0, soup.vertices[3 * v]!); x1 = Math.max(x1, soup.vertices[3 * v]!);
        z0 = Math.min(z0, soup.vertices[3 * v + 2]!); z1 = Math.max(z1, soup.vertices[3 * v + 2]!);
        if (p.role !== "ground") continue;
        site[0] = Math.min(site[0]!, soup.vertices[3 * v]!); site[1] = Math.max(site[1]!, soup.vertices[3 * v]!);
        site[2] = Math.min(site[2]!, soup.vertices[3 * v + 2]!); site[3] = Math.max(site[3]!, soup.vertices[3 * v + 2]!);
      }
    });
    const modelled = site[0]! <= x0 + SITE_TOLERANCE_M && site[1]! >= x1 - SITE_TOLERANCE_M && site[2]! <= z0 + SITE_TOLERANCE_M && site[3]! >= z1 - SITE_TOLERANCE_M;
    if (Number.isFinite(x0) && !modelled) {
      const o = figure.groundOverhangM;
      const { x: ahead = 0, z: left = 0 } = ctx.state.groundGrade ?? {};
      const corner = (X: number, Z: number): [number, number, number] => {
        const y = ahead * Z + left * X;
        return [nrm * (right.x * Z + right.y * y + right.z * X), nrm * (up.x * Z + up.y * y + up.z * X), nrm * (toward.x * Z + toward.y * y + toward.z * X)];
      };
      const ring = [corner(x0 - o, z0 - o), corner(x1 + o, z0 - o), corner(x1 + o, z1 + o), corner(x0 - o, z1 + o)];
      if (vis === null) {
        const commands = commandsOf(ring.map(([x, y]) => ({ x: x * k, y: -y * k })), true);
        canvas.path("ground", "ground:outline", commands, { stroke: { color: colours.ink, widthMm: pens.ground, cap: "butt" } });
      }
      const segments: Segment[] = [];
      for (let e = 0; vis !== null && e < 4; e++) {
        const a = ring[e]!, b = ring[(e + 1) % 4]!;
        for (const [t0, t1] of vis.visible(a, b)) segments.push([a[0] + (b[0] - a[0]) * t0, a[1] + (b[1] - a[1]) * t0, a[0] + (b[0] - a[0]) * t1, a[1] + (b[1] - a[1]) * t1]);
      }
      const commands = chainOf(segments, QUANTUM).flatMap((path) => commandsOf(pointsOf(path, toPaper), path.closed));
      if (commands.length > 0) canvas.path("ground", "ground:outline", commands, { stroke: { color: colours.ink, widthMm: pens.ground, cap: "butt" } });
    }
  }
  yield { done: PERMILLE, total: PERMILLE, label: LABELS.paint };
  return { camera, legends, heightM: Number.isFinite(top) ? top - bottom : 0, visibleSolids: visibleSolids.length };
}

const BANDS_TOP = 3;

function pointsOf(path: Path, toPaper: (x: number, y: number) => [number, number]): { x: number; y: number }[] {
  const out: { x: number; y: number }[] = [];
  for (let i = 0; i < path.points.length; i += 2) {
    const [x, y] = toPaper(path.points[i]!, path.points[i + 1]!);
    out.push({ x, y });
  }
  return out;
}

/** 🎨️ Depiction: one {@link EvaluatedState} becomes any of seven synchronized paper-space views ({@link depict}) or a CAD model-space scene ({@link modelScene}).
 *
 * Paper space is millimetres, y down. The scene size is the drawn extent (ground line, the whole flow domain when flow layers are drawn, so the frames of a sequence keep one extent, arrows, diagrams, annotations when shown) × `mmPerMetre`
 * plus margins; `metadata.origin` is where the model origin landed, so a model point `(x, y)` sits at paper `(origin.xMm + x·k, origin.yMm − y·k)` with
 * `k = mmPerMetre`. Every view paints the same prepared rings (identical `fill` item commands per shape id, relative to the origin); line views add
 * role-weighted outlines with hidden lines removed, solid views add tones, analytic views add legends with unit, sign convention and interpretation.
 * Analytic views use `options.theme` (default light).
 *
 * The drawing is the individually authored representation the state was evaluated with: {@link depict} resolves it under `options.profile` and throws a
 * `RepresentationError` carrying the resolution when the requested scale is unavailable or unsuitable for the profile; it never draws an empty or substituted scene.
 * Structural views (forces, moments) draw on bones and are independent of the representation.
 *
 * @see ./🧩️shapes/🟦️.ts — pens, hatches, z order, hidden lines
 * @see ../📤️export/🖼️svg/🟦️.ts — SVG serialisation
 * @see ../🔗️contracts/🟦️.ts — {@link DepictionOptions}, {@link DrawingScene}, {@link ModelScene}
 */
import type { Asset, Language, PlanarViewpoint, Slug, StyleId, Text, Viewpoint } from "../../🧬️schema/🟦️.ts";
import { VIEWS, type AxonometricKind, type AxonometricSpec, type DepictionCommon, type DepictionOptions, type TextlessDepiction, type TextualDepiction, type DrawingScene, type EvaluatedState, type FlowField, type EvaluationQuery, type JobControl, type Legend, type ModelLayer, type ModelScene, type Point, type RepresentationResolution, type StructuralResult, type ThermalField, type TransportField, type View } from "../🔗️contracts/🟦️.ts";
import { ANNOTATION_TEXT_MM, LABEL_TEXT_MM, mmPerMetre, textWidthMm } from "../📐️units/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, requireDrawable, resolveRepresentation, resolveSymbol } from "../🖨️representation/🟦️.ts";
import { solveStructure } from "../🏗️structure/🟦️.ts";
import { magnitude, planeOf } from "../🏗️structure/📽️projection/🟦️.ts";
import { solveThermalAt } from "../🌡️thermal/🟦️.ts";
import { developTransport, developedTimeS, moveFlow, solveTransport } from "../💨️transport/🟦️.ts";
import { evaluate, evaluateDrawing } from "../🧮️evaluation/🟦️.ts";
import { type DimensionExtent, dimensionLine, legendBlock, queryTitle, scaleBar, titleBlock } from "./🏷️annotations/🟦️.ts";
import { Canvas, type Ctx, Labels, labelBudget } from "./🧱️canvas/🟦️.ts";
import { type DiagramKind, diagramPolygons, forceList, forcesView, momentsView, peakOf } from "./🏗️structural-view/🟦️.ts";
import { type Theme, THEMES, toneColour, tx } from "./🖍️palette/🟦️.ts";
import { StyleError } from "./🎭️style/🚫️error/🟦️.ts";
import { drawStyled, styledColours } from "./🎭️style/🟦️.ts";
import { type AnalyticView, type Prepared, type Shared, type Source, baseStyle, drawShapes, outlineRuns, prepare, selectRoles, sharedOf, sourceOf, themeOf } from "./🧩️shapes/🟦️.ts";
import { arrowOutline, commandsOf } from "./📐️geometry/🟦️.ts";
import { ViewMissingError, axonometricCamera, project, projectionOf } from "./🔭️views/🟦️.ts";
import type { AxonometricFigure } from "./🧊️axonometric/🟦️.ts";
import { type Checkpoint, drive, driveAsync } from "./⏳️steps/🟦️.ts";
import { SECTION_MARKER_MAX_DENOMINATOR, drawSectionMarkers, nearMarker, sectionLetters, sectionMarker, sectionOf, viewpointCaption } from "./✂️section/🟦️.ts";
import { DRAWING_MARKER_MAX_DENOMINATOR, type DrawingPlan, drawExtras, mirroredState, planOf, resolveDrawing, upright } from "./🏛️drawing/🟦️.ts";
import { thermalView } from "./🌡️thermal-view/🟦️.ts";
import { flowView } from "./🌊️flow-view/🟦️.ts";
import { type ModelFlow, flowModelLayers } from "./🌊️flow-view/📐️model/🟦️.ts";
import * as portable from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

const GROUND_OVERHANG_M = 0.3;

const ANALYTIC_VIEWS: readonly View[] = ["thermal", "forces", "moments"];

type AxonometricModule = typeof import("./🧊️axonometric/🟦️.ts");

let axonometricModule: AxonometricModule | undefined;

let axonometricLoading: Promise<AxonometricModule> | undefined;

/** 🧊️ Thrown by {@link depict} and {@link modelScene} for the `axonometric` viewpoint before its module (the volume solids, the kernel tessellation and the hidden-line removal) was loaded; `loadAxonometric` or the asynchronous {@link depictAsync} loads it. */
export class AxonometricNotLoadedError extends Error {
  constructor() {
    super("the axonometric depiction is not loaded: await loadAxonometric() or use depictAsync");
    this.name = "AxonometricNotLoadedError";
  }

  /** 🌍️ The refusal in both languages. */
  get reason(): Text {
    return { en: this.message, de: "Die axonometrische Darstellung ist nicht geladen: loadAxonometric() abwarten oder depictAsync verwenden." };
  }
}

/** 🦥️ Loads the axonometric depiction (volume solids, kernel tessellation, hidden lines) once, as a chunk of its own: a program that draws the planar viewpoints only never pays for it. Resolves when {@link depict} and {@link modelScene} can draw the `axonometric` viewpoint. */
export async function loadAxonometric(): Promise<void> {
  axonometricLoading ??= import("./🧊️axonometric/🟦️.ts").catch((error: unknown) => { axonometricLoading = undefined; throw error; });
  axonometricModule = await axonometricLoading;
}

const axonometricOf = (): AxonometricModule => {
  if (axonometricModule === undefined) throw new AxonometricNotLoadedError();
  return axonometricModule;
};

/** 🧍️ The shapes that belong to the figure: everything except role `ground`. Ground shapes are drawn but never count toward the extent a dimension measures or a ground line spans, in any viewpoint. */
export const figureOf = (shapes: readonly Prepared[]): readonly Prepared[] => shapes.filter((p) => p.shape.role !== "ground");

/** 📏️ The horizontal extent in metres a ground line spans: the rig bounds in the elevation, the drawn shapes in the front elevation, none in the plan. */
function groundSpan(viewpoint: Viewpoint, bounds: EvaluatedState["bounds"], shapes: readonly Prepared[], k: number): { readonly minX: number; readonly maxX: number } | null {
  if (viewpoint === "elevation") return { minX: bounds.minX, maxX: bounds.maxX };
  if (viewpoint !== "front" || shapes.length === 0) return null;
  return { minX: Math.min(...shapes.map((p) => p.box.minX)) / k, maxX: Math.max(...shapes.map((p) => p.box.maxX)) / k };
}
/** 🛤️ The ground profile along the figure in the selected elevation. */
function groundLine(state: EvaluatedState, viewpoint: Viewpoint, span: { readonly minX: number; readonly maxX: number }): Point[] {
  const { x: ahead = 0, z: left = 0 } = state.groundGrade ?? {};
  return [span.minX - GROUND_OVERHANG_M, span.maxX + GROUND_OVERHANG_M].map(x => ({
    x,
    y: viewpoint === "front" ? ahead * state.root.x + left * x : ahead * x + left * state.root.z,
  }));
}

/** 📐️ The extent in metres the overall dimension measures: the rig bounds in the side elevation (the height), the drawn shapes of the viewpoint itself in front (the height) and plan (the depth along the paper's vertical axis), never the side view's extent; none when nothing is drawn. */
export function dimensionExtent(viewpoint: Viewpoint, bounds: EvaluatedState["bounds"], shapes: readonly Prepared[], k: number): DimensionExtent | null {
  if (viewpoint === "elevation") return bounds;
  if (shapes.length === 0) return null;
  return {
    minX: Math.min(...shapes.map((p) => p.box.minX)) / k,
    maxX: Math.max(...shapes.map((p) => p.box.maxX)) / k,
    minY: -Math.max(...shapes.map((p) => p.box.maxY)) / k,
    maxY: -Math.min(...shapes.map((p) => p.box.minY)) / k,
  };
}
/** 🏷️ The localized title of each of the seven views, the only user-facing spelling of a view id. */
export const VIEW_TITLES = {
  "dark-line": tx("Dark line", "Dunkle Strichzeichnung"),
  "dark-solid": tx("Dark solid", "Dunkler Vollton"),
  "light-line": tx("Light line", "Helle Strichzeichnung"),
  "light-solid": tx("Light solid", "Heller Vollton"),
  thermal: tx("Thermal", "Thermisch"),
  forces: tx("Forces", "Kräfte"),
  moments: tx("Moments", "Momente"),
} as const satisfies Record<View, ReturnType<typeof tx>>;

/** 🔭️ The localized name of each kind of axonometric projection, shown in the caption of the view. */
export const AXONOMETRIC_NAMES = {
  isometric: tx("isometric", "isometrisch"),
  dimetric: tx("dimetric", "dimetrisch"),
  free: tx("free angles", "freie Winkel"),
} as const satisfies Record<AxonometricKind, ReturnType<typeof tx>>;

/** 🎛️ Sensible options for a view at a scale denominator under the default print profile, drawing the representation authored for that scale; the language has no default and must be named. */
export function defaultDepictionOptions(style: StyleId, view: View, language: Language, denominator = 100, viewpoint: Viewpoint = "elevation", theme?: Theme): DepictionCommon & TextualDepiction {
  return {
    ...commonOptions(style, view, denominator, viewpoint, theme),
    language,
    annotations: { dimensions: true, scaleBar: true, legend: true, labels: true, ground: true },
    diagrams: { axial: false, shear: false, moment: true, freeBody: true },
  };
}

/** 🤐️ Sensible options for a depiction that renders no text, such as a cast of figures: it names no language because it needs none, and only the ground line remains as annotation. */
export function textlessDepictionOptions(style: StyleId, view: View, denominator = 100, viewpoint: Viewpoint = "elevation", theme?: Theme): DepictionCommon & TextlessDepiction {
  return {
    ...commonOptions(style, view, denominator, viewpoint, theme),
    annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: true },
    diagrams: { axial: false, shear: false, moment: true, freeBody: false },
  };
}

function commonOptions(style: StyleId, view: View, denominator: number, viewpoint: Viewpoint, theme: Theme | undefined): DepictionCommon {
  return {
    style,
    view,
    viewpoint,
    scale: { denominator },
    profile: DEFAULT_PRINT_PROFILE,
    representation: { kind: "scale", scale: { denominator } },
    transparent: false,
    marginMm: 5,
    thermalQuantity: "surface-temperature",
    forceQuantity: "axial",
    range: { mode: "shared" },
    patterns: true,
    ...(theme ? { theme } : {}),
  };
}

type WithoutView<T> = T extends unknown ? Omit<T, "view"> : never;

type WithoutDrawn<T> = T extends unknown ? Omit<T, "viewpoint" | "scale" | "representation"> : never;

/** 🔤️ The language of a depiction that renders text; throws when a textless depiction reaches text, since no language exists to fall back on. */
function requireLanguage(options: DepictionOptions): Language {
  if (options.language === undefined) throw new Error("a textless depiction has no language; text needs options.language");
  return options.language;
}

/** 🧮️ The analyses the analytic views read; absent ones are solved on demand. */
export type Analysis = { readonly thermal?: ThermalField; readonly structure?: StructuralResult; readonly transport?: TransportField };

function checkStyle(state: EvaluatedState, options: DepictionOptions): void {
  const mine: StyleId = state.styled?.style.id ?? "realistic";
  if (mine !== options.style) throw new StyleError("style-mismatch", options.style, `${mine === "realistic" ? "the realistic asset" : `the style "${mine}"`}`);
  if (options.style === "realistic") return;
  if (ANALYTIC_VIEWS.includes(options.view)) throw new StyleError("style-analytic-view", options.style, options.view);
}

function checkState(state: EvaluatedState, options: DepictionOptions, resolution: Extract<RepresentationResolution, { readonly kind: "authored" | "symbol" }>): void {
  checkStyle(state, options);
  const mine = state.representation;
  const fail = (): never => {
    throw new Error(`the state of "${state.asset.id}" was evaluated with a different representation than the options ask for; evaluate(asset, query, options.representation)`);
  };
  if (resolution.kind === "symbol") {
    if (mine.kind !== "symbol" || mine.symbol !== resolution.symbol.id) fail();
  } else if (mine.kind !== "scale" || mine.denominator !== resolution.denominator || mine.requested !== resolution.requested) fail();
}

/** 🧭️ The representation a depiction of the state under the options draws; throws `RepresentationError` when the scale is unavailable or unsuitable for the profile. */
export function resolveDepiction(asset: EvaluatedState["asset"], options: DepictionOptions): Extract<RepresentationResolution, { readonly kind: "authored" | "symbol" }> {
  const resolution = options.representation.kind === "symbol" ? resolveSymbol(asset, options.representation.symbol, options.scale.denominator) : resolveRepresentation(asset, options.scale, options.profile);
  return requireDrawable(resolution, asset.id);
}

/** 🖌️ Depicts a state in one of the seven views at the option's scale. Deterministic in `(state, options, analysis)`; throws `RepresentationError` for an unavailable or unsuitable scale and `ViewMissingError` for a viewpoint the asset has no drawing of. The `axonometric` viewpoint draws the 3D volume (see ./🧊️axonometric) and is the one expensive depiction: `control` gives it progress and cancellation (the signal is checked between steps, a cancelled run throws the signal's reason), {@link depictAsync} yields to the event loop between steps. */
export function depict(state: EvaluatedState, options: DepictionOptions, analysis: Analysis = {}, control?: JobControl): DrawingScene {
  return drive(depictSteps(state, options, analysis), control);
}

/** 🎥️ The paper and annotations required to frame one pose. Axonometric bounds include the projected solids before hidden-surface removal. */
export function depictForFraming(state: EvaluatedState, options: DepictionOptions, analysis: Analysis): DrawingScene {
  return drive(depictSteps(state, options, analysis, undefined, undefined, true));
}

/** 🪢️ {@link depict} with the resolution {@link resolveDepiction} gave for the same representation, scale and profile, so a caller that draws several viewpoints, modes or languages of one state measures the print suitability once. `shared` holds what those drawings have in common ({@link Shared}). */
export function depictResolved(state: EvaluatedState, options: DepictionOptions, resolution: Extract<RepresentationResolution, { readonly kind: "authored" | "symbol" }>, analysis: Analysis = {}, shared: Shared = sharedOf()): DrawingScene {
  return drive(depictSteps(state, options, analysis, resolution, shared));
}

/** 🏛️ What {@link depictDrawing} draws with: the options of {@link depict} except the viewpoint (the drawing's own), the scale and the representation (the one the scale picks), and the `query` the drawing is projected at (default: the default pose, the asset at rest). */
export type DrawingOptions = WithoutDrawn<DepictionOptions> & { readonly query?: EvaluationQuery };

/** 🧭️ The state of drawing `drawingId` of the representation a scale picks at a query (default: the default pose), with paper x mirrored when the drawing faces `reverse`, and the plan that carries its twin asset, texts and markers. Throws `DrawingMissingError` for an unknown drawing and `RepresentationError` for a scale the asset does not offer. */
export function drawingState(asset: Asset, denominator: number, drawingId: Slug, query?: EvaluationQuery): { readonly state: EvaluatedState; readonly plan: DrawingPlan } {
  const plan = planOf(asset, denominator, drawingId);
  const selector = { kind: "scale", scale: { denominator } } as const;
  return { plan, state: mirroredState(evaluateDrawing(plan.asset, query ?? { kind: "pose", pose: plan.asset.presentation.defaultPose }, selector), plan) };
}

function drawingRequest(asset: Asset, denominator: number, drawingId: Slug, options: DrawingOptions): { readonly state: EvaluatedState; readonly plan: DrawingPlan; readonly depiction: DepictionOptions } {
  if (ANALYTIC_VIEWS.includes(options.view)) throw new Error(`a drawing of the architectural set is drawn in the line and solid views, not in the analytic view "${options.view}"`);
  const { query, ...rest } = options;
  const selector = { kind: "scale", scale: { denominator } } as const;
  const { state, plan } = drawingState(asset, denominator, drawingId, query);
  const depiction = { ...rest, viewpoint: plan.viewpoint, scale: { denominator }, representation: selector, annotations: { ...rest.annotations, dimensions: false, ground: false } } as DepictionOptions;
  return { state, plan, depiction };
}

/** 🏛️ Depicts one drawing of the architectural set (plan, section or elevation, `drawingId`) at a scale through the pipeline of the standard views: rest pose, paper x mirrored for `facing: "reverse"`, the shapes with `cut: true` in the heavy section pen of the representation with their hatch, the cut-line markers of the other drawings of the set (the cut lines of the sections in a plan, the cut levels of the floor plans in a section), the room texts, and a caption with the bilingual drawing title and the scale. The terrain line and the dimension chains are part of the drawing, so no ground line and no overall dimension are added. Print suitability is measured in the rest pose ({@link resolveDrawing}). Deterministic in `(asset, scale, drawing, options)`; throws as {@link drawingState} does. */
export function depictDrawing(asset: Asset, denominator: number, drawingId: Slug, options: DrawingOptions, control?: JobControl): DrawingScene {
  const { state, plan, depiction } = drawingRequest(asset, denominator, drawingId, options);
  return drive(depictSteps(state, depiction, {}, requireDrawable(resolveDrawing(plan, denominator, depiction.profile), asset.id), undefined, false, plan), control);
}

/** 🦄 {@link depict} as a promise that yields to the event loop between the steps of an axonometric depiction, so a long one neither blocks the thread nor a cancellation through `control.signal`; the planar viewpoints finish in one step. */
export async function depictAsync(state: EvaluatedState, options: DepictionOptions, analysis: Analysis = {}, control?: JobControl): Promise<DrawingScene> {
  if (options.viewpoint === "axonometric") await loadAxonometric();
  return driveAsync(depictSteps(state, options, analysis), control);
}

/** ⏳️ Seconds of history the air flow of a drawn file has before its first instant unless the caller says otherwise: the life of a parcel, the same as the flow on screen. */
export const FLOW_DEVELOP_S = 14;

type FlowRequestOptions = Pick<DepictionOptions, "flow" | "flowDevelopS" | "flowConditions" | "environment" | "environmentTimeline">;

/** 🔁️ The seconds after which the flow of a state repeats: the duration of its looping clip, else nothing. A depiction lets the tracers repeat with it (`FlowMarkDetail.loopS`), so the frame after the last of a loop is its first. */
export function flowLoopS(state: Pick<EvaluatedState, "asset" | "query">): number | undefined {
  const { asset, query } = state;
  const clip = query.kind === "clip" ? asset.clips.find((candidate) => candidate.id === query.clip) : undefined;
  return clip?.loop === true && clip.durationS > 0 ? clip.durationS : undefined;
}

function transportRequest(state: Pick<EvaluatedState, "asset" | "query">, options: FlowRequestOptions) {
  const { asset, query } = state;
  const clip = query.kind === "clip" ? asset.clips.find((candidate) => candidate.id === query.clip) : undefined;
  const periodS = clip?.loop === true && clip.durationS > 0 ? clip.durationS : 0;
  const developS = clip !== undefined && periodS === 0 ? 0 : (options.flowDevelopS ?? 0);
  const conditions = options.flowConditions ?? {};
  return { query: { ...query, timeS: developedTimeS(Math.max(0, query.timeS ?? 0), developS, periodS) } as EvaluationQuery, environment: options.environmentTimeline ?? options.environment ?? asset.thermal.environment, solver: { ...(developS > 0 ? { maxAgeS: developS, ...(periodS > 0 ? { periodS } : {}) } : {}), ...(conditions.maxAgeS === undefined ? {} : { maxAgeS: conditions.maxAgeS }), ...(conditions.seed === undefined ? {} : { seed: conditions.seed }), ...(conditions.turbulence === undefined ? {} : { turbulence: conditions.turbulence }), ...(conditions.boundaryLayer === undefined ? {} : { boundaryLayer: conditions.boundaryLayer }), ...((options.flow?.length ?? 0) > 0 ? { flow: true } : {}), pathlines: options.flow?.includes("pathlines") === true } };
}

/** ⏳️ Develops, without blocking, the transport that {@link transportOf} then finds solved: the same request integrated in cooperative slices with progress and cancellation through `control` (see `developTransport`). Call it before a depiction with flow layers whenever a cold solve would be felt. */
export async function developFlow(state: Pick<EvaluatedState, "asset" | "query">, options: FlowRequestOptions, control: JobControl = {}): Promise<TransportField> {
  const request = transportRequest(state, options);
  return developTransport(state.asset, request.query, request.environment, { ...request.solver, ...control });
}

/** 🌬️ The transport a depiction solves itself: at the query time moved on by `flowDevelopS` ({@link developedTimeS}; a looping clip keeps its pose and makes the field periodic with its duration; a clip that plays once has no history before its first frame, its air starts still as its devices do), with the flow field when a flow layer is asked for and the parcel paths only when the `pathlines` layer is. */
export function transportOf(state: Pick<EvaluatedState, "asset" | "query">, options: FlowRequestOptions): TransportField {
  const request = transportRequest(state, options);
  return solveTransport(state.asset, request.query, request.environment, request.solver);
}

/** 🚶️ The flow field around the figure as it is shown: a field developed to a later instant of a loop in which the figure travels (a walk cycle) lies around the figure of that instant, so it is moved back by what the rig root travelled between the shown and the developed instant ({@link moveFlow}). Poses and loops in place return the field itself. */
export function shownFlow(state: Pick<EvaluatedState, "asset" | "query" | "bones" | "timeS">, flow: FlowField): FlowField {
  const { asset, query } = state;
  if (query.kind !== "clip" || Math.abs(flow.timeS - state.timeS) < 1e-9) return flow;
  const from = state.bones[asset.rig.root]?.frame.o;
  const to = evaluate(asset, { ...query, timeS: flow.timeS }).bones[asset.rig.root]?.frame.o;
  return from === undefined || to === undefined ? flow : moveFlow(flow, { x: from.x - to.x, y: from.y - to.y, z: from.z - to.z });
}

function* depictSteps(state: EvaluatedState, options: DepictionOptions, analysis: Analysis, resolution = resolveDepiction(state.asset, options), shared: Shared = sharedOf(), framing = false, drawing?: DrawingPlan): Generator<Checkpoint, DrawingScene> {
  checkState(state, options, resolution);
  const k = mmPerMetre(options.scale);
  const theme = themeOf(options.view, options.theme);
  const colours = state.styled === undefined ? THEMES[theme] : styledColours(state.styled, theme);
  const camera = options.viewpoint === "axonometric" ? axonometricCamera(options.axonometric) : undefined;
  const loopS = (options.flow?.length ?? 0) > 0 && options.flowDetail?.loopS === undefined ? flowLoopS(state) : undefined;
  const ctx: Ctx = { state, options: loopS === undefined ? options : { ...options, flowDetail: { ...options.flowDetail, loopS } }, get language(): Language { return requireLanguage(options); }, k, theme, colours, paper: (p: Point) => ({ x: p.x * k, y: -p.y * k }), labels: new Labels(), ...(camera ? { camera } : {}) };
  const canvas = new Canvas();
  const source = sourceOf(state);
  const thermal = options.view === "thermal" ? (analysis.thermal ?? solveThermalAt(state.asset, state.query, options.environmentTimeline ?? options.environment)) : undefined;
  const structure = options.view === "forces" || options.view === "moments" ? (analysis.structure ?? solveStructure(state)) : undefined;
  const b = state.bounds;
  const metric = !source.paperUnits;
  let shapes: readonly Prepared[] = [];
  let everything: readonly Prepared[] = [];
  let analytic: AnalyticView | null = null;
  let figure: AxonometricFigure | null = null;
  if (camera !== undefined) {
    if (resolution.kind === "symbol") throw new ViewMissingError(state.asset.id, "axonometric");
    figure = yield* axonometricOf().drawAxonometric(canvas, ctx, source, { ...(thermal ? { thermal } : {}), ...(structure ? { structure } : {}) }, { groundOverhangM: options.annotations.ground ? GROUND_OVERHANG_M : null, framing });
  } else {
    const viewpoint = options.viewpoint as PlanarViewpoint;
    if (state.shapes[viewpoint].length === 0) throw new ViewMissingError(state.asset.id, viewpoint);
    everything = shared.prepared(state, viewpoint, source, k);
    shapes = options.roles === undefined ? everything : selectRoles(everything, options.roles);
    if (metric && options.viewpoint === "elevation") for (const corner of [{ x: b.minX, y: b.minY }, { x: b.maxX, y: b.maxY }]) canvas.reach(ctx.paper(corner));
    for (const p of everything) {
      canvas.reach({ x: p.box.minX, y: p.box.minY });
      canvas.reach({ x: p.box.maxX, y: p.box.maxY });
    }

    const span = groundSpan(options.viewpoint, b, figureOf(everything), k);
    if (options.annotations.ground && span !== null && metric) {
      canvas.path("ground", "ground:line", commandsOf(groundLine(state, options.viewpoint, span).map(ctx.paper), false), { stroke: { color: colours.ink, widthMm: source.pens.ground, cap: "butt" } });
    }

    analytic =
      options.view === "thermal" ? thermalView(ctx, shapes, thermal!)
      : options.view === "forces" ? forcesView(ctx, shapes, structure!)
      : options.view === "moments" ? momentsView(ctx, shapes, structure!)
      : null;

    if (state.styled === undefined) drawShapes(canvas, ctx, shapes, shared, analytic ? analytic.styleOf : baseStyle(options.view, theme, options.scale.denominator <= 100, options.paint), options.view.endsWith("-line"));
    else drawStyled(canvas, ctx, shapes, shared, state.styled, viewpoint);
    analytic?.overlay(canvas);
  }
  if ((options.viewpoint === "elevation" || options.viewpoint === "plan") && metric && options.annotations.labels && options.scale.denominator <= SECTION_MARKER_MAX_DENOMINATOR && resolution.kind === "authored" && resolution.representation.sections !== undefined) drawSectionMarkers(canvas, ctx, resolution.representation.sections, b, options.viewpoint);
  if (drawing !== undefined && camera === undefined) {
    const figure = figureOf(everything).length > 0 ? figureOf(everything) : everything;
    drawExtras(canvas, ctx, drawing, figure.length === 0 ? null : { minX: Math.min(...figure.map((p) => p.box.minX)) / k, maxX: Math.max(...figure.map((p) => p.box.maxX)) / k, minY: -Math.max(...figure.map((p) => p.box.maxY)) / k, maxY: -Math.min(...figure.map((p) => p.box.minY)) / k });
  }
  const legendsOfTransport: Legend[] = [];
  const flowLayers = options.flow ?? [];
  if (flowLayers.length > 0) {
    const field = analysis.transport ?? transportOf(state, options);
    if (field.flow !== null) {
      const shown = shownFlow(state, field.flow);
      const { min, max } = shown.domain;
      for (const x of [min.x, max.x]) for (const y of [min.y, max.y]) for (const z of [min.z, max.z]) canvas.reach(ctx.paper(project(options.viewpoint, { x, y, z }, camera)));
      const flow = flowView(ctx, shown, flowLayers, options.range);
      flow.overlay(canvas);
      legendsOfTransport.push(...flow.legends);
    }
  }
  if (figure !== null && options.annotations.dimensions && canvas.box !== null) {
    const content = canvas.box;
    const base = -content.maxY / k;
    dimensionLine(canvas, ctx, { minX: content.minX / k, maxX: content.maxX / k, minY: base, maxY: base + figure.heightM }, content.maxX);
  }
  const measured = figureOf(everything);
  const extent = figure === null && options.annotations.dimensions && metric ? dimensionExtent(options.viewpoint, b, measured, k) : null;
  if (extent !== null) dimensionLine(canvas, ctx, extent, measured.length === 0 ? extent.maxX * k : Math.max(...measured.map((p) => p.box.maxX)));
  const column = (canvas.box?.maxX ?? 0) + 4;
  const budget = labelBudget(options.scale.denominator);
  const omitted = ctx.labels.flush(canvas, "annotations", column, LABEL_TEXT_MM, colours.ink, 0.1, budget) + (analytic?.inset?.(canvas) ?? 0);
  const legends = [...(analytic?.legends ?? []), ...(figure?.legends ?? []), ...legendsOfTransport];
  const box = canvas.box;
  if (box !== null) {
    let y = box.maxY + 5;
    const x = box.minX;
    if (options.annotations.labels) {
      const viewTitle = VIEW_TITLES[options.view][ctx.language];
      const named = drawing !== undefined ? drawing.drawing.title[ctx.language] : viewpointCaption(options.viewpoint, resolution.kind === "authored" ? sectionOf(resolution.representation, options.viewpoint) : undefined, ctx.language);
      const caption = `${viewTitle} · ${named}${camera === undefined ? "" : ` (${AXONOMETRIC_NAMES[camera.kind][ctx.language]})`}`;
      y += titleBlock(canvas, ctx, x, y, caption) + 2;
    }
    if (options.annotations.scaleBar) y += scaleBar(canvas, ctx, x, y) + 2;
    if (options.annotations.legend) legends.forEach((legend, i) => (y += legendBlock(canvas, ctx, legend, `legend:${i}:${legend.quantity}`, x, y) + 1));
    if (options.annotations.labels && omitted > 0) canvas.text("annotations", "note:omitted-values", { x, y: y + LABEL_TEXT_MM }, ctx.language === "de" ? `${omitted} weitere Werte im Inspektor.` : `${omitted} further values in the inspector.`, LABEL_TEXT_MM, colours.ink);
  }

  const done = canvas.finish(options.marginMm);
  return {
    widthMm: done.widthMm,
    heightMm: done.heightMm,
    background: options.transparent ? null : colours.background,
    layers: done.layers,
    legends,
    metadata: { asset: state.asset.id, title: state.asset.title, query: state.query, queryTitle: queryTitle(state.asset, state.query), timeS: state.timeS, view: options.view, viewpoint: options.viewpoint, scale: options.scale, resolution: resolution.kind, omittedValues: omitted, fidelity: resolution.kind === "authored" || resolution.symbol.semantics === "true-extent" ? "physical" : "conventional-symbol", style: options.style, representation: state.representation, profile: options.profile.id, paperUnits: "mm", modelUnits: "m", mmPerMetre: k, origin: { xMm: done.origin.x, yMm: done.origin.y }, ...(camera ? { projection: projectionOf(camera) } : {}), ...(drawing === undefined ? {} : { drawing: drawing.drawing.id }) },
  };
}

/** 🖼️ Depicts a state in all seven views, solving each analysis at most once. */
export function depictAll(state: EvaluatedState, options: WithoutView<DepictionOptions>, analysis: Analysis = {}): Record<View, DrawingScene> {
  const transport = analysis.transport ?? ((options.flow?.length ?? 0) > 0 ? transportOf(state, options) : undefined);
  const solved: Analysis = { thermal: analysis.thermal ?? solveThermalAt(state.asset, state.query, options.environmentTimeline ?? options.environment), structure: analysis.structure ?? solveStructure(state), ...(transport ? { transport } : {}) };
  return Object.fromEntries(VIEWS.map((view) => [view, depict(state, { ...options, view }, solved)])) as Record<View, DrawingScene>;
}

const CAD_LAYERS = {
  body: { name: "STAFFAGE-BODY", aci: 7 },
  detail: { name: "STAFFAGE-DETAIL", aci: 8 },
  texture: { name: "STAFFAGE-TEXTURE", aci: 9 },
  glazing: { name: "STAFFAGE-GLAZING", aci: 4 },
  ground: { name: "GROUND", aci: 3 },
  cut: { name: "STAFFAGE-CUT", aci: 7 },
} as const;

/** 🧰️ What {@link modelScene} draws: the viewpoint (with its camera when axonometric), the structural result and its diagrams, and the thermodynamic air flow (`flow`: field, layers and the scale the marks are sized for, see ./🌊️flow-view/📐️model). */
export type ModelSceneOptions = { readonly viewpoint: Viewpoint; readonly ground?: boolean; readonly analysis?: Analysis; readonly diagrams?: readonly DiagramKind[]; readonly axonometric?: AxonometricSpec; readonly flow?: ModelFlow };

const flowOf = (state: EvaluatedState, flow: ModelFlow): ModelFlow => (flow.detail?.loopS !== undefined || flowLoopS(state) === undefined ? flow : { ...flow, detail: { ...flow.detail, loopS: flowLoopS(state)! } });

/** 🏗️ The CAD model-space scene in metres: hidden-line-cleaned outlines on STAFFAGE-BODY/-DETAIL/-TEXTURE/-GLAZING and GROUND with ACI colours and the lineweights (1/100 mm) of the pens of the representation the state was evaluated with; optional ANALYSIS-ARROWS and ANALYSIS-DIAGRAM layers from a structural result, and with `options.flow` the thermodynamic air flow on its FLOW-… layers (stream polylines, arrow heads, tracer streaks, vapour and fog circles; the same marks at the same instant as the paper view). Paper-unit symbols have no model extent and yield no outlines.
 * For the `axonometric` viewpoint the polylines are the visible silhouette, crease and interpenetration lines of the 3D volume projected through `options.axonometric` (default isometric) into the picture plane, in metres of that plane (the vertical axis true to scale); a structural result adds the outlines of its 3D arrows to ANALYSIS-ARROWS and no diagrams. Throws `ViewMissingError` for an asset without volume or a symbol state. */
export function modelScene(state: EvaluatedState, options: ModelSceneOptions): ModelScene {
  if (options.viewpoint === "axonometric") return axonometricModelScene(state, options);
  const viewpoint = options.viewpoint;
  const millimetres = 1000;
  const source: Source = sourceOf(state);
  const shapes = source.paperUnits ? [] : prepare(state, viewpoint, source, millimetres);
  const toModel = (p: { readonly x: number; readonly y: number }): Point => ({ x: p.x / millimetres, y: -p.y / millimetres });
  const polylines = new Map<keyof typeof CAD_LAYERS, ModelLayer["polylines"][number][]>();
  for (const { p, run } of outlineRuns(shapes, true)) {
    const layer = p.shape.cut === true ? "cut" : p.shape.role;
    const list = polylines.get(layer) ?? [];
    list.push({ points: run.points.map(toModel), closed: run.closed });
    polylines.set(layer, list);
  }
  const b = state.bounds;
  const span = groundSpan(options.viewpoint, b, figureOf(shapes), millimetres);
  if (span !== null && !source.paperUnits && options.ground !== false) polylines.set("ground", [...(polylines.get("ground") ?? []), { points: groundLine(state, options.viewpoint, span), closed: false }]);
  const layers: ModelLayer[] = (Object.keys(CAD_LAYERS) as (keyof typeof CAD_LAYERS)[]).flatMap((role) => {
    const list = polylines.get(role);
    if (!list?.length) return [];
    return [{ name: CAD_LAYERS[role].name, aci: CAD_LAYERS[role].aci, lineweight: Math.round((role === "cut" ? source.pens.ground : (source.pens[role] ?? source.pens.body)) * 100), polylines: list, texts: [] }];
  });
  const result = options.analysis?.structure;
  if (result) {
    const height = Math.max(1e-6, b.maxY - b.minY);
    const forces = forceList(state, result).map((f) => ({ ...f, flat: planeOf(options.viewpoint, f.force), where: planeOf(options.viewpoint, f.at) }));
    const max = Math.max(0, ...forces.map((f) => magnitude(f.force)));
    const arrows = forces.filter((f) => f.drawn).flatMap((f) => {
      const mag = portable.hypot(f.flat.x, f.flat.y);
      if (mag < 1e-9 || max <= 0) return [];
      const dir = { x: f.flat.x / mag, y: f.flat.y / mag };
      const length = Math.max(0.05 * height, (mag / max) * 0.5 * height);
      return [{ points: arrowOutline(f.where, dir, length, 0.004 * height, 0.06 * height, 0.04 * height), closed: true }];
    });
    if (arrows.length) layers.push({ name: "ANALYSIS-ARROWS", aci: 1, lineweight: 25, polylines: arrows, texts: [] });
    const diagrams = (options.diagrams ?? ["moment"]).flatMap((kind) => {
      const peak = peakOf(result, kind);
      return peak > 1e-9 ? diagramPolygons(state, result, kind, options.viewpoint, peak, (p) => p, 0.1 * height, false).map((d) => ({ points: d.points, closed: true })) : [];
    });
    if (diagrams.length) layers.push({ name: "ANALYSIS-DIAGRAM", aci: 5, lineweight: 18, polylines: diagrams, texts: [] });
  }
  if (options.flow !== undefined) layers.push(...flowModelLayers(flowOf(state, options.flow), (p) => project(viewpoint, p)));
  return { units: "m", asset: state.asset.id, timeS: state.timeS, representation: state.representation, layers };
}

/** 🏛️ The CAD model-space scene in metres of one drawing of the architectural set: the hidden-line-cleaned outlines of its shapes on the layers of the roles (the cut shapes on `STAFFAGE-CUT` in the heavy section pen), the room texts and notes on `STAFFAGE-TEXT` and the cut-line markers of the other drawings of the set on `STAFFAGE-SECTION`, all mirrored for a reverse drawing as {@link depictDrawing} draws it. */
export function modelDrawing(asset: Asset, denominator: number, drawingId: Slug, options: { readonly language: Language; readonly query?: EvaluationQuery }): ModelScene {
  const { state, plan } = drawingState(asset, denominator, drawingId, options.query);
  const base = modelScene(state, { viewpoint: plan.viewpoint, ground: false });
  const points = base.layers.flatMap((layer) => layer.polylines.flatMap((line) => line.points));
  const extent = points.length === 0 ? null : { minX: Math.min(...points.map((p) => p.x)), maxX: Math.max(...points.map((p) => p.x)), minY: Math.min(...points.map((p) => p.y)), maxY: Math.max(...points.map((p) => p.y)) };
  const k = 1000 / denominator;
  const metres = (p: { readonly x: number; readonly y: number }): Point => ({ x: p.x / k, y: -p.y / k });
  const behind = { start: 0, middle: 0.5, end: 1 } as const;
  const placed = (at: Point, text: string, sizeMm: number, anchor: "start" | "middle" | "end", bold: boolean, rotationDeg = 0) => {
    const back = (textWidthMm(text, sizeMm, bold) / k) * behind[anchor];
    const turn = (rotationDeg * Math.PI) / 180;
    return { at: { x: at.x - back * Math.cos(turn), y: at.y - back * Math.sin(turn) }, heightM: sizeMm / k, text, ...(rotationDeg === 0 ? {} : { rotationDeg }) };
  };
  const texts = plan.texts.map((text) => {
    const { anchor, rotationDeg } = upright(text, plan.mirrored);
    return placed({ x: plan.mirrored ? -text.x : text.x, y: text.y }, text.text[options.language], text.sizeMm ?? LABEL_TEXT_MM, anchor, text.weight === "bold", rotationDeg);
  });
  const lines: { readonly points: Point[]; readonly closed: boolean }[] = [];
  if (extent !== null && denominator <= DRAWING_MARKER_MAX_DENOMINATOR)
    for (const hosted of plan.markers) {
      const marker = sectionMarker(hosted.viewpoint, hosted.section.plane, k, extent, hosted.section.angleDeg);
      const turned = hosted.section.retained === "near" ? nearMarker(marker) : marker;
      lines.push({ points: turned.line.map(metres), closed: false }, ...turned.ends.map((end) => ({ points: end.map(metres), closed: false })), ...turned.arrows.map(([tail, head]) => ({ points: [tail, head].map(metres), closed: false })));
      const letters = sectionLetters(hosted.section.label[options.language]);
      turned.letters.forEach((letter, i) => texts.push(placed(metres(letter.at), letters[i]!, ANNOTATION_TEXT_MM, letter.anchor, true)));
    }
  const layers: ModelLayer[] = [...base.layers, ...(texts.length === 0 ? [] : [{ name: "STAFFAGE-TEXT", aci: 7, lineweight: 18, polylines: [], texts }]), ...(lines.length === 0 ? [] : [{ name: "STAFFAGE-SECTION", aci: 7, lineweight: 35, polylines: lines, texts: [] }])];
  return { ...base, layers };
}

/** 🪁️ {@link modelScene} as a promise that loads the axonometric depiction first when the viewpoint asks for it. */
export async function modelSceneAsync(state: EvaluatedState, options: ModelSceneOptions): Promise<ModelScene> {
  if (options.viewpoint === "axonometric") await loadAxonometric();
  return modelScene(state, options);
}

const MODEL_MM = 1000;

function axonometricModelScene(state: EvaluatedState, options: Omit<ModelSceneOptions, "viewpoint">): ModelScene {
  const representation = state.representation;
  if (representation.kind !== "scale") throw new ViewMissingError(state.asset.id, "axonometric");
  const result = options.analysis?.structure;
  const base = defaultDepictionOptions("realistic", result ? "forces" : "light-line", "en", representation.requested, "axonometric", "light");
  const drawing: DepictionOptions = { ...base, ...(options.axonometric ? { axonometric: options.axonometric } : {}), representation: { kind: "scale", scale: { denominator: representation.requested } }, annotations: { ...base.annotations, ground: true } };
  const camera = axonometricCamera(options.axonometric);
  const source = sourceOf(state);
  const ctx: Ctx = { state, options: drawing, get language(): Language { return requireLanguage(drawing); }, k: MODEL_MM, theme: "light", colours: THEMES.light, paper: (p: Point) => ({ x: p.x * MODEL_MM, y: -p.y * MODEL_MM }), labels: new Labels(), camera };
  const canvas = new Canvas();
  drive(axonometricOf().drawAxonometric(canvas, ctx, source, { ...(result ? { structure: result } : {}) }, { glyphEdges: true, groundOverhangM: GROUND_OVERHANG_M }));
  const done = canvas.finish(0);
  const toModel = (c: { readonly x: number; readonly y: number }): Point => ({ x: (c.x - done.origin.x) / MODEL_MM, y: -(c.y - done.origin.y) / MODEL_MM });
  const lines = new Map<string, ModelLayer["polylines"][number][]>();
  for (const layer of done.layers) {
    if (layer.id === "fill" || layer.id === "legend" || layer.id === "annotations" || layer.id === "diagrams" || layer.id === "field" || layer.id === "background") continue;
    for (const item of layer.items) {
      if (item.kind !== "path" || item.stroke === undefined) continue;
      const list = lines.get(layer.id) ?? [];
      let current: Point[] = [];
      const flush = (closed: boolean): void => {
        if (current.length > 1) list.push({ points: current, closed });
        current = [];
      };
      for (const c of item.commands) {
        if (c.op === "M") {
          flush(false);
          current.push(toModel(c));
        } else if (c.op === "L") current.push(toModel(c));
        else if (c.op === "Z") flush(true);
      }
      flush(false);
      lines.set(layer.id, list);
    }
  }
  const layers: ModelLayer[] = (Object.keys(CAD_LAYERS) as (keyof typeof CAD_LAYERS)[]).flatMap((role) => {
    const list = lines.get(role);
    return list?.length ? [{ name: CAD_LAYERS[role].name, aci: CAD_LAYERS[role].aci, lineweight: Math.round((role === "cut" ? source.pens.ground : (source.pens[role] ?? source.pens.body)) * 100), polylines: list, texts: [] }] : [];
  });
  const arrows = lines.get("forces");
  if (arrows?.length) layers.push({ name: "ANALYSIS-ARROWS", aci: 1, lineweight: 25, polylines: arrows, texts: [] });
  if (options.flow !== undefined) layers.push(...flowModelLayers(flowOf(state, options.flow), (p) => project("axonometric", p, camera)));
  return { units: "m", asset: state.asset.id, timeS: state.timeS, representation: state.representation, layers };
}

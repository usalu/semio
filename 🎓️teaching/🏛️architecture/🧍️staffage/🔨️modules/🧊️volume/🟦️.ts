/** 🧊️ The 3D volume of a staffage asset as neutral `semio.model/v1` models, one individually authored model per scale and mode.
 *
 * `asset.volumes[scale]` holds three lists, each drawn against the 2D shapes of its own scale: `body` carries the tone views (`dark-line`, `dark-solid`, `light-line`, `light-solid`), `thermal` the `thermal` view (one material per thermal region and layer, painted from the solved field, animated per clip; with it the developed air flow of the static instant as stream tubes, arrow heads, vapour and fog puffs, see ./🌊️flow) and `structure` the `forces` and `moments` views (member solids painted by N or M per member, plus the generated glyphs).
 * {@link modelOf} builds the procedural model of one scale and one view: the nodes are the rig bones at rest in the neutral frame (right-handed, +Y up, +Z ahead, +X left, metres, radians, quaternions) with the joints as mechanism, the solids are the list of the view's mode carried from the bone-local `(u, v, w)` frame (see ./🧊️solids),
 * the poses are the asset poses, the animations the asset clips sampled with `evaluateDrawing` (the projections and kinematics nobody reads are never built), and the variants are the views of that mode as looks of one geometry. {@link modelOfAsset} builds one document with one kernel scene per authored scale and mode (`s50-body`, `s50-thermal`, `s50-structure`, `s100-body`, …) over the one skeleton, the seven views as variants over all scenes.
 * A scale that is not authored is refused by name (`model-scale-unavailable`), never answered by another scale.
 * Style: `style` is required and `styling` carries the rendition; the graphic views of a style other than realistic build the `body` scene from the styled body of the rendition (`styledAt`, swatch colours and the `look` of the style, see ./🎨️looks), the measured views stay realistic, and a scale the rendition does not model is refused by name (`model-style-scale-unavailable`), see {@link StyleOptions}.
 * One source of truth: bone frames, thermal fields, structural results and the flow field come from `evaluateDrawing`, `solveThermalAt`, `solveStructure` and `developTransport`, and the colours from the shared `thermalPaint`, `memberPaint` and `flowPaint` of the 2D views; nothing is solved twice or differently, and the analyses are solved once per instant for every scale and mode.
 *
 * Progress and cancellation flow through the kernel `Operation`: every evaluated frame checks the cancellation, progress is reported and the event loop is yielded to every 20 ms of work, and every slice of the developing air flow reports and checks.
 * Clips stream: every frame is evaluated once, handed to the skeleton and to every fragment, and dropped; the key reduction of the kernel (`trackSink`) keeps only the keys, so the memory of a clip follows its keys, not its frames (a clip of at most 600 frames is kept for the next model of the same request).
 * A clip carries the flow of its first instant as static geometry, placed on the figure of that instant: the tubes do not follow the figure while the clip plays (the field of every frame would be a mesh per frame, which neither glTF nor FBX animates).
 *
 * @see ../../🧬️schema/🟦️.ts — `Volumes`
 * @see ../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts — the neutral kernel
 */
import type { Asset, AuthoredVolume, Slug, StyleId, Text } from "../../🧬️schema/🟦️.ts";
import type { FileStyle } from "../../🧬️schema/🎭️style/🟦️.ts";
import { CancelledError, silentOperation, type Animation, type Material, type ModelDocument, type Node, type Operation, type Pose, type Primitive, type Scene, type Solid, type TimedTrack, type Track, type TransformPatch, type Variant } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { SeamLookOf } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/📏️edges/🟦️.ts";
import { scopedId } from "./🪪️ids/🟦️.ts";
import { MODES, VIEWS, VIEWS_OF, authoredScales as scalesOf, modeOf, sceneIdOf, type DisplayRange, type EvaluatedState, type EvaluationQuery, type FlowField, type ForceQuantity, type Mode, type Styling, type ThermalQuantity, type Vec3, type View } from "../🔗️contracts/🟦️.ts";
import { THEMES, type Theme } from "../🎨️depiction/🖍️palette/🟦️.ts";
import { FLOW_DEVELOP_S, VIEW_TITLES } from "../🎨️depiction/🟦️.ts";
import { eligibleBones, longestArrowMm } from "../🎨️depiction/🏗️structural-view/🟦️.ts";
import { solveStructure } from "../🏗️structure/🟦️.ts";
import { solveThermalAt, thermalSession, type EnvironmentInput } from "../🌡️thermal/🟦️.ts";
import { developTransport, developedTimeS } from "../💨️transport/🟦️.ts";
import { evaluateDrawing } from "../🧮️evaluation/🟦️.ts";
import { type Local, type NodeSink, animationOf, colourSink, frameTimes, nodeSink } from "./🎞️clips/🟦️.ts";
import { type LookSpec, type Paint, type Surface, baseMaterial, finishesOf, linearOf, lineLook, materialIds, outlineWidthMm, materialOf, solidLook, styleBaseMaterial, styleEdgeVisible, styleLineLook, styleSolidLook, surfacesOf, variantOf } from "./🎨️looks/🟦️.ts";
import { type Triple } from "./🧭️frame/🟦️.ts";
import { FLOW_TAG, flowParts } from "./🌊️flow/🟦️.ts";
import { type Analytic, type FrameSetup, Slots, frameDataOf, glyphOf, glyphPaintOf } from "./🧷️frames/🟦️.ts";
import { ModelRequestError } from "./🚫️refusal/🟦️.ts";
import { HIDDEN, glyphEdgeOf, modelSizing } from "./🪧️glyphs/🟦️.ts";
import { type StyledVolume, authoredAt, authoredScales, listOf, solidOf, styledAt } from "./🧊️solids/🟦️.ts";
import { skeletonOf, placementsOf, type Placement } from "./🦴️skeleton/🟦️.ts";
import { memberLook } from "./🏗️structure/🟦️.ts";
import { thermalLook } from "./🌡️thermal/🟦️.ts";

export { ModelRequestError, MODEL_REFUSALS, type ModelRefusal } from "./🚫️refusal/🟦️.ts";
export { frameTimes, eventsOf } from "./🎞️clips/🟦️.ts";
export { SCALE_KEYS, authoredAt, authoredScales, listOf, solidOf, styledAt, type ListSolid, type StyledVolume } from "./🧊️solids/🟦️.ts";
export { MODES, VIEWS_OF, modeOf, sceneIdOf, type Mode } from "../🔗️contracts/🟦️.ts";
export { toNeutral, pseudoToNeutral, basisOf, quaternionOf } from "./🧭️frame/🟦️.ts";
export { skeletonOf, restPlacements, placementsOf, outOfPlaneBones, jointOf } from "./🦴️skeleton/🟦️.ts";
export { hexOf, linearOf, surfacesOf, finishesOf, METAL_CONDUCTIVITY_WMK, type Finish, type Surface, type Paint } from "./🎨️looks/🟦️.ts";
export { FLOW_MODEL, FLOW_TAG, flowParts, flowUnitOf, tubeStations, tubesOf, type FlowMaterial, type FlowParts } from "./🌊️flow/🟦️.ts";

/** ⚙️ What the analytic looks of any model read besides the asset.
 * - `at`: the static state of the document (colours of the analytic variants, glyph placements): a pose or a clip instant; default the first named pose.
 * - `poses`, `clips`: which named poses and clips become poses and animations; default every one (`"all"`), `[]` none.
 * - `environment`, `thermalSpanK`: the environment of the thermal view (a preset environment or a timeline) and the span ±K around the air temperature (absent: the shared absolute range), as in the 2D views.
 * - `thermalQuantity` (default surface temperature), `forceQuantity` (default axial force) and `theme` (default light) of the analytic views. */
export type SharedModelOptions = {
  readonly at?: EvaluationQuery;
  readonly poses?: readonly Slug[] | "all";
  readonly clips?: readonly Slug[] | "all";
  readonly clipSpace?: Extract<EvaluationQuery, { kind: "clip" }>["space"];
  readonly clipFps?: number;
  readonly environment?: EnvironmentInput;
  readonly thermalSpanK?: number;
  readonly thermalQuantity?: ThermalQuantity;
  readonly forceQuantity?: ForceQuantity;
  readonly theme?: Theme;
  /** 🌊️ Whether the thermal scenes carry the developed air flow of the static instant as geometry (default true); a viewer that animates the flow itself asks for none and saves developing it. */
  readonly flowGeometry?: boolean;
  /** 🔍️ Sees every raw sample of a clip before the key reduction (clip id, time in seconds, target of the track, sampled value). It exists only for the key proof: the glyph and colour samples are formed inside the frame plans and reachable nowhere else. Absent, it costs one undefined check per sample. */
  readonly onSample?: (clip: Slug, timeS: number, target: Track["target"], value: readonly number[]) => void;
};

/** 🎭️ Which style a model is of: `style` has no default (as in `DepictionCommon`); `styling` is the registry entry and the rendition of the asset that a style other than realistic needs (the value `evaluate` takes). The graphic views (`dark-line`, `dark-solid`, `light-line`, `light-solid`) of a style other than realistic are built from the styled body `styling.rendition.volumes[scale].body`, coloured by swatch with the `look` of the style; the analytic views (`thermal`, `forces`, `moments`) are measured and always build the realistic scenes, whatever the style. A scale the rendition does not model is refused (`model-style-scale-unavailable`). */
export type StyleOptions = { readonly style: StyleId; readonly styling?: Styling };

/** ⚙️ What one model contains: the preset denominator `scale` (1:`scale`, a key of `asset.volumes`; it sizes the glyphs in paper millimetres) and the `view` whose mode, and with it whose list of solids, the model is made of; the model carries every view of that mode as a variant. The {@link StyleOptions} name the style of the graphic views. */
export type ModelOptions = SharedModelOptions & StyleOptions & { readonly scale: number; readonly view: View };

/** ⚙️ What the one document of an asset contains: the authored `scales` to include (default every authored scale, or for a style other than realistic every scale its rendition models that the asset authors; an unavailable one is refused) besides the {@link SharedModelOptions} and the {@link StyleOptions}: the body scenes are the styled bodies, the thermal and structure scenes stay realistic. */
export type AssetModelOptions = SharedModelOptions & StyleOptions & { readonly scales?: readonly number[]; readonly modes?: readonly Mode[] };

/** 🎭️ The styling a model is built with: none for realistic; for another style the styling named by the options, refused (`model-style-missing`, `model-style-mismatch`) when absent or of another style. */
function stylingOf(options: StyleOptions): Styling | undefined {
  if (options.style === "realistic" && options.styling === undefined) return undefined;
  if (options.styling === undefined) throw new ModelRequestError("model-style-missing", options.style);
  if (options.styling.style.id !== options.style) throw new ModelRequestError("model-style-mismatch", `${options.style} / ${options.styling.style.id}`);
  return options.styling;
}

const yieldToLoop = (): Promise<void> => new Promise((done) => setTimeout(done, 0));

const withNeutral = (patch: TransformPatch | undefined, base: Local): Local => ({
  translation: (patch?.translation as Triple | undefined) ?? base.translation,
  rotation: (patch?.rotation as Local["rotation"] | undefined) ?? base.rotation,
  scale: (patch?.scale as Triple | undefined) ?? base.scale,
});

const rgba = (paint: Paint): number[] => [...linearOf(paint.hex), paint.alpha];

const ANALYTIC_VIEWS: ReadonlySet<View> = new Set(["thermal", "forces", "moments"]);

type Instant = { readonly query: EvaluationQuery; readonly state: EvaluatedState; readonly analytic: Analytic };

/** 🚰️ What takes one evaluated clip frame (clip index, frame index, the instant). */
type Consumer = (clip: number, frame: number, instant: Instant) => void;

/** 🗂️ The instants a model shares: the static instant, the poses and the developed flow are held; the clip frames are evaluated by `evaluate` and streamed through {@link playClips}, and held (`kept`) only when the whole request has at most `INSTANTS_FRAMES` of them. */
type Instants = {
  readonly at: EvaluationQuery;
  readonly poseIds: readonly Slug[];
  readonly clipIds: readonly Slug[];
  readonly staticInstant: Instant;
  readonly flow: DevelopedFlow | null;
  readonly poses: readonly { readonly pose: Slug; readonly state: EvaluatedState }[];
  readonly clips: readonly { readonly clip: Slug; readonly times: readonly number[] }[];
  readonly steps: number;
  readonly total: number;
  readonly evaluate: (clip: number, frame: number) => Instant;
  kept?: Instant[][];
};

type Resolved = { readonly at: EvaluationQuery; readonly poseIds: readonly Slug[]; readonly clipIds: readonly Slug[] };

function resolveRequest(asset: Asset, options: SharedModelOptions): Resolved {
  if (options.clipFps !== undefined && (!(options.clipFps > 0) || !Number.isFinite(options.clipFps))) throw new ModelRequestError("model-bad-option", "clipFps");
  const named = asset.poses.filter((p) => p.key !== true);
  const first = named[0];
  const at: EvaluationQuery | undefined = options.at ?? (first === undefined ? undefined : { kind: "pose", pose: first.id });
  if (at === undefined) throw new ModelRequestError("model-bad-option", "at");
  const poseIds = options.poses === undefined || options.poses === "all" ? named.map((p) => p.id) : options.poses;
  for (const id of poseIds) if (!asset.poses.some((p) => p.id === id)) throw new ModelRequestError("model-unknown-pose", id);
  const clipIds = options.clips === undefined || options.clips === "all" ? asset.clips.map((c) => c.id) : options.clips;
  for (const id of clipIds) if (!asset.clips.some((c) => c.id === id)) throw new ModelRequestError("model-unknown-clip", id);
  return { at, poseIds, clipIds };
}

const boneFramesOf = (state: EvaluatedState): Record<Slug, EvaluatedState["bones"][Slug]["frame"]> => Object.fromEntries(Object.entries(state.bones).map(([bone, b]) => [bone, b.frame]));

/** 🎭️ Local neutral model bone transforms for an evaluated staffage state. */
export function modelNodePoseOf(state: EvaluatedState): Record<Slug, Placement> {
  return placementsOf(state.asset, boneFramesOf(state));
}

const FLOW_STEPS = 8;

/** 🌬️ A developed flow field and what the rig root travelled while it developed (world metres): the field lies around the figure of the developed time, the model shows the figure of the static instant. */
type DevelopedFlow = { readonly field: FlowField; readonly travel: Vec3 };

/** 💨️ The flow field of the static instant, developed as the drawings develop theirs: `FLOW_DEVELOP_S` seconds of history before the instant (whole periods of a looping clip, so the pose stays; none for a clip that plays once, whose air is still at its first instant), in the environment of the thermal colours, slice by slice with `report` and the cancellation of the operation. */
async function developedFlow(asset: Asset, at: EvaluationQuery, state: EvaluatedState, environment: EnvironmentInput, operation: Operation, report: (fraction: number) => void): Promise<DevelopedFlow | null> {
  const known = flowCache.get(asset) ?? new Map<string, Promise<DevelopedFlow | null>>();
  flowCache.set(asset, known);
  const key = JSON.stringify([at, environment]);
  const cached = known.get(key);
  if (cached !== undefined) return cached.then((flow) => flow, () => developedFlowOf(asset, at, state, environment, operation, report));
  const pending = developedFlowOf(asset, at, state, environment, operation, report);
  known.set(key, pending);
  pending.catch(() => known.delete(key));
  return pending;
}

const flowCache = new WeakMap<Asset, Map<string, Promise<DevelopedFlow | null>>>();

async function developedFlowOf(asset: Asset, at: EvaluationQuery, state: EvaluatedState, environment: EnvironmentInput, operation: Operation, report: (fraction: number) => void): Promise<DevelopedFlow | null> {
  const clip = at.kind === "clip" ? asset.clips.find((c) => c.id === at.clip) : undefined;
  const periodS = clip?.loop === true && clip.durationS > 0 ? clip.durationS : 0;
  const query = { ...at, timeS: developedTimeS(Math.max(0, at.timeS ?? 0), clip !== undefined && periodS === 0 ? 0 : FLOW_DEVELOP_S, periodS) } as EvaluationQuery;
  const pause = async (): Promise<void> => {
    await yieldToLoop();
    if (operation.cancelled()) throw new CancelledError();
  };
  const field = (await developTransport(asset, query, environment, { maxAgeS: FLOW_DEVELOP_S, ...(periodS > 0 ? { periodS } : {}), flow: true, pathlines: false, pause, progress: (done, total) => report(done / total) })).flow;
  if (field === null) return null;
  const from = state.bones[asset.rig.root]!.frame.o;
  const to = evaluateDrawing(asset, query).bones[asset.rig.root]!.frame.o;
  return { field, travel: { x: to.x - from.x, y: to.y - from.y, z: to.z - from.z } };
}

/** ⏱️ Evaluates and analyses every instant the models share (static state, poses, clip frames) and develops the air flow of the static instant: the thermal analyses are solved once whatever the number of scales and modes; the structural result (4.5 MB per instant of a 587-bone rig) is solved where it is read and never kept, so a clip holds its states and not its member diagrams. */
async function instantsOf(asset: Asset, request: Resolved, options: SharedModelOptions, wants: { readonly thermal: boolean; readonly structure: boolean }, operation: Operation): Promise<Instants> {
  const known = instantsCache.get(asset) ?? new Map<string, Promise<Instants>>();
  instantsCache.set(asset, known);
  const weights = instantWeights.get(known) ?? new Map<string, number>();
  instantWeights.set(known, weights);
  const key = JSON.stringify([request, options.clipFps, options.clipSpace, options.environment, options.flowGeometry, wants]);
  const cached = known.get(key);
  if (cached !== undefined) return cached.then((instants) => instants, () => instantsBuilt(asset, request, options, wants, operation));
  const pending = instantsBuilt(asset, request, options, wants, operation);
  known.set(key, pending);
  pending.then((instants) => {
    weights.set(key, (instants.total - instants.steps <= INSTANTS_FRAMES ? instants.total - instants.steps : 0) + instants.poses.length);
    for (const [oldest] of known) {
      if (known.size <= 1 || known.size <= INSTANTS_KEPT && [...known.keys()].reduce((sum, k) => sum + (weights.get(k) ?? 0), 0) <= INSTANTS_FRAMES) break;
      known.delete(oldest);
      weights.delete(oldest);
    }
  }, () => known.delete(key));
  return pending;
}

const INSTANTS_KEPT = 8;
const INSTANTS_FRAMES = 600;
const instantWeights = new WeakMap<Map<string, Promise<Instants>>, Map<string, number>>();
const instantsCache = new WeakMap<Asset, Map<string, Promise<Instants>>>();

async function instantsBuilt(asset: Asset, request: Resolved, options: SharedModelOptions, wants: { readonly thermal: boolean; readonly structure: boolean }, operation: Operation): Promise<Instants> {
  const session = thermalSession();
  const flowing = wants.thermal && options.flowGeometry !== false && asset.thermal.emitters.length > 0;
  const total = (flowing ? FLOW_STEPS : 0) + 1 + request.poseIds.length + request.clipIds.reduce((n, id) => n + frameTimes(asset.clips.find((c) => c.id === id)!, options.clipFps).length, 0);
  let done = 0;
  const step = async (): Promise<void> => {
    if (operation.cancelled()) throw new CancelledError();
    operation.report(Math.min(1, done / total));
    await yieldToLoop();
    if (operation.cancelled()) throw new CancelledError();
    done += 1;
  };
  const analyse = (query: EvaluationQuery, state: EvaluatedState): Instant => {
    const analytic: Analytic = {};
    if (wants.thermal) analytic.thermal = solveThermalAt(asset, query, options.environment, { session });
    if (wants.structure) {
      let solved: ReturnType<typeof solveStructure> | undefined;
      Object.defineProperty(analytic, "structure", { enumerable: true, get: () => (solved ??= solveStructure(state)) });
    }
    return { query, state, analytic };
  };
  await step();
  const staticInstant = analyse(request.at, evaluateDrawing(asset, request.at));
  const flow = flowing ? await developedFlow(asset, request.at, staticInstant.state, options.environment ?? asset.thermal.environment, operation, (fraction) => operation.report(Math.min(1, (done + FLOW_STEPS * fraction) / total))) : null;
  if (flowing) done += FLOW_STEPS;
  const poses: { pose: Slug; state: EvaluatedState }[] = [];
  for (const id of request.poseIds) {
    await step();
    const isStatic = request.at.kind === "pose" && request.at.pose === id;
    poses.push({ pose: id, state: isStatic ? staticInstant.state : evaluateDrawing(asset, { kind: "pose", pose: id }) });
  }
  const space = options.clipSpace ?? (request.at.kind === "clip" ? request.at.space : undefined);
  const clips = request.clipIds.map((clip) => ({ clip, times: frameTimes(asset.clips.find((c) => c.id === clip)!, options.clipFps) }));
  const evaluate = (c: number, k: number): Instant => {
    const query: EvaluationQuery = { kind: "clip", clip: clips[c]!.clip, timeS: clips[c]!.times[k]!, ...(space === undefined ? {} : { space }) };
    return analyse(query, evaluateDrawing(asset, query));
  };
  return { ...request, staticInstant, flow, poses, clips, steps: done, total, evaluate };
}

const YIELD_MS = 20;

/** ▶️ Streams the clip frames through the consumers: each frame is evaluated (or replayed from `kept`), given to every consumer and dropped. Cancellation is checked at every frame, progress and the event loop every `YIELD_MS`. */
async function playClips(instants: Instants, consumers: readonly Consumer[], operation: Operation): Promise<void> {
  const kept = instants.kept;
  const fresh = kept === undefined && instants.total - instants.steps <= INSTANTS_FRAMES ? instants.clips.map((): Instant[] => []) : undefined;
  let done = instants.steps;
  let last = performance.now();
  for (let c = 0; c < instants.clips.length; c++) {
    const count = instants.clips[c]!.times.length;
    for (let k = 0; k < count; k++) {
      if (operation.cancelled()) throw new CancelledError();
      if (performance.now() - last >= YIELD_MS) {
        operation.report(Math.min(1, done / instants.total));
        await yieldToLoop();
        last = performance.now();
        if (operation.cancelled()) throw new CancelledError();
      }
      const instant = kept === undefined ? instants.evaluate(c, k) : kept[c]![k]!;
      fresh?.[c]!.push(instant);
      for (const consume of consumers) consume(c, k, instant);
      done += 1;
    }
  }
  if (fresh !== undefined) instants.kept = fresh;
}

/** 🧩️ The geometry, materials, variants, glyphs, glyph poses and colour tracks of one scale and mode, in the ids of a single model (no scene prefix yet). */
type Fragment = {
  readonly mode: Mode;
  readonly scale: number;
  readonly solids: Solid[];
  readonly nodes: Node[];
  readonly materials: Material[];
  readonly variants: readonly Variant[];
  readonly poses: ReadonlyMap<Slug, Record<Slug, TransformPatch>>;
  readonly tracks: readonly (readonly TimedTrack[])[];
  readonly notes: readonly Text[];
};

function titleOfSurface(asset: Asset, surface: Surface): Text {
  const bone = asset.rig.bones.find((b) => b.id === surface.bone)?.title;
  if (bone === undefined) throw new ModelRequestError("model-unknown-bone", `${asset.id}/${surface.bone}`);
  const suffix = surface.part === undefined ? surface.role : `${surface.part}`;
  return { en: `${bone.en} (${suffix})`, de: `${bone.de} (${suffix})` };
}

/** 🏭️ The plan of the fragment of a scale and mode (its `consume` takes every clip frame, its `finish` gives the fragment once the frames have been played): the list of solids, its surfaces and base materials, the looks of the mode's views bound as variants, the glyphs the mode's analyses need and their placements at every instant, and in the thermal mode the flow parts of the scale. */
function fragmentPlan(asset: Asset, volume: AuthoredVolume, mode: Mode, instants: Instants, options: SharedModelOptions, style?: FileStyle): { readonly consume: Consumer; readonly finish: () => Fragment } {
  const scale = volume.denominator;
  const theme: Theme = options.theme ?? "light";
  const views = VIEWS_OF[mode];
  const list = listOf(volume, mode);
  const { surfaces, of } = surfacesOf(list, mode === "body" && style === undefined ? finishesOf(asset.materials) : undefined);
  const mm = scale / 1000;
  const range: DisplayRange = options.thermalSpanK === undefined ? { mode: "shared" } : { mode: "span", spanK: options.thermalSpanK };
  const eligible = eligibleBones(asset, asset.dimensions.heightM);
  const longestMm = longestArrowMm(asset.dimensions.heightM / mm);
  const fixed: Partial<Record<"dark-solid" | "light-solid" | "dark-line" | "light-line", LookSpec>> =
    mode !== "body" ? {}
    : style === undefined ? { "dark-solid": solidLook("dark", "dark-solid", surfaces), "light-solid": solidLook("light", "light-solid", surfaces), "dark-line": lineLook("dark", "dark-line"), "light-line": lineLook("light", "light-line") }
    : { "dark-solid": styleSolidLook(style, "dark", "dark-solid", surfaces), "light-solid": styleSolidLook(style, "light", "light-solid", surfaces), "dark-line": styleLineLook(style, "dark", "dark-line"), "light-line": styleLineLook(style, "light", "light-line") };
  const thermal = mode === "thermal" ? thermalLook(asset, { quantity: options.thermalQuantity ?? "surface-temperature", range, theme }, surfaces) : undefined;
  const forces = mode === "structure" ? memberLook(asset, { view: "forces", quantity: options.forceQuantity ?? "axial", range: { mode: "shared" }, theme, eligible }, surfaces) : undefined;
  const moments = mode === "structure" ? memberLook(asset, { view: "moments", quantity: "moment", range: { mode: "shared" }, theme, eligible }, surfaces) : undefined;
  const slots = new Slots();
  const setup: FrameSetup = { asset, views, theme, mm, longestMm, sizing: modelSizing(mm, Math.max(asset.dimensions.heightM, asset.dimensions.widthM, asset.dimensions.depthM), longestMm), looks: { thermal, forces, moments, fixed }, slots };
  const lookOf = (view: View): LookSpec<never> => (view === "thermal" ? thermal : view === "forces" ? forces : view === "moments" ? moments : fixed[view as "dark-solid"]) as unknown as LookSpec<never>;
  const staticFrame = frameDataOf(setup, instants.staticInstant.state, instants.staticInstant.analytic);
  const made = new Map<Slug, ReturnType<typeof glyphOf>>();
  const glyphBase = new Map<Slug, Local>();
  const glyphSinks = instants.clips.map(() => new Map<Slug, NodeSink>());
  const syncGlyphs = (c: number, k: number): void => {
    for (const root of slots.order) {
      if (made.has(root)) continue;
      const glyph = glyphOf(root, slots.map.get(root)!, setup.sizing!, staticFrame.glyphs);
      made.set(root, glyph);
      for (const node of glyph.nodes) {
        if (node.tags?.includes("glyph") !== true || (node.tags.includes(FLOW_TAG) && node.parent !== null)) continue;
        const base: Local = { translation: node.translation as Triple, rotation: node.rotation as Local["rotation"], scale: node.scale as Triple };
        glyphBase.set(node.id, base);
        instants.clips.forEach((clip, i) => {
          const sink = nodeSink(node.id, base, ["translation", "rotation", "scale"]);
          glyphSinks[i]!.set(node.id, sink);
          for (let j = 0, until = i < c ? clip.times.length : i === c ? k : 0; j < until; j++) sink.push(clip.times[j]!, base);
        });
      }
    }
  };
  syncGlyphs(-1, 0);
  const colours = views.filter((view) => ANALYTIC_VIEWS.has(view)).flatMap((view) => {
    const staticPaints = staticFrame.paints.get(view)!;
    return [...materialIds(view, surfaces, lookOf(view))].map(([key, material]) => ({ view, key, staticPaints, material, sinks: instants.clips.map(() => colourSink(material, rgba(staticPaints.get(key)!))) }));
  });
  const consume: Consumer = (c, k, instant) => {
    const frame = frameDataOf(setup, instant.state, instant.analytic);
    syncGlyphs(c, k);
    const timeS = instants.clips[c]!.times[k]!;
    const clipId = instants.clips[c]!.clip;
    const tap = options.onSample;
    for (const [id, sink] of glyphSinks[c]!) {
      const local = withNeutral(frame.glyphs.get(id), glyphBase.get(id)!);
      sink.push(timeS, local);
      if (tap !== undefined) for (const path of ["translation", "rotation", "scale"] as const) tap(clipId, timeS, { node: id, path }, local[path]);
    }
    for (const part of colours) {
      const colour = rgba(frame.paints.get(part.view)?.get(part.key) ?? part.staticPaints.get(part.key)!);
      part.sinks[c]!.push(timeS, colour);
      tap?.(clipId, timeS, { material: part.material, path: "baseColor" }, colour);
    }
  };
  const finish = (): Fragment => {

  const nodes: Node[] = [];
  const hullBase = "hull";
  const edgeMm = style === undefined ? undefined : outlineWidthMm(style, scale, (volume as StyledVolume).outlineMm);
  const shell = edgeMm === undefined ? undefined : { material: hullBase, offsetM: edgeMm * mm };
  const solids: Solid[] = list.map((s) => solidOf(s, of.get(s.id)!.id, undefined, shell));
  const materials: Material[] = surfaces.map((s) => (style === undefined ? baseMaterial(s, titleOfSurface(asset, s)) : styleBaseMaterial(style, s, titleOfSurface(asset, s))));
  const hidden = { hex: "#000000", alpha: 0 } as const;
  const addGlyphMaterial = (id: Slug, title: Text): void => {
    if (!materials.some((m) => m.id === id)) materials.push(materialOf(id, title, hidden, true));
  };
  for (const root of slots.order) {
    const s = slots.map.get(root)!;
    addGlyphMaterial(s.material, { en: `Glyph ${s.kind} ${s.detail}`, de: `Glyphe ${s.kind} ${s.detail}` });
    addGlyphMaterial(glyphEdgeOf(s.material), { en: `Glyph edge ${s.kind} ${s.detail}`, de: `Glyphenkante ${s.kind} ${s.detail}` });
    const glyph = made.get(root)!;
    nodes.push(...glyph.nodes);
    solids.push(...glyph.solids);
  }
  const flow = mode === "thermal" && instants.flow !== null ? flowParts(instants.flow.field, scale, Math.max(asset.dimensions.heightM, asset.dimensions.widthM, asset.dimensions.depthM), theme, range, instants.flow.travel) : null;
  if (flow !== null) {
    nodes.push(...flow.nodes);
    solids.push(...flow.solids);
    for (const m of flow.materials) materials.push(materialOf(m.id, m.title, hidden, true));
  }

  if (shell !== undefined) materials.push(materialOf(hullBase, { en: "Outline shell", de: "Konturhülle" }, { hex: style!.ink.light, alpha: 1 }, true));
  const edgeBase = "edge";
  materials.push(materialOf(edgeBase, { en: "Feature edge", de: "Kante" }, { hex: style === undefined ? THEMES.light.ink : style.ink.light, alpha: (style === undefined ? scale <= 100 : style.look.outline !== undefined) ? 1 : 0 }, true));

  const variants = views.map((view) => {
    const bindings: Record<Slug, Slug> = {};
    const paints = staticFrame.paints.get(view);
    const look = lookOf(view);
    const ids = materialIds(view, surfaces, look);
    for (const s of surfaces) bindings[s.id] = ids.get(look.keyOf(s))!;
    for (const [key, id] of ids) {
      const rep = surfaces.find((s) => look.keyOf(s) === key)!;
      const paint = paints!.get(key)!;
      materials.push({ ...materialOf(id, look.titleOf(key, rep), paint, look.unlit), ...(rep.finish !== undefined && !look.unlit ? { doubleSided: false } : {}) });
    }
    const edgeVisible = style === undefined ? view.endsWith("-line") || ANALYTIC_VIEWS.has(view) || scale <= 100 : styleEdgeVisible(style, view);
    const edgeTheme: Theme = view.startsWith("dark") ? "dark" : view.startsWith("light") ? "light" : theme;
    const edgeId = `${view}-edge`;
    materials.push(materialOf(edgeId, { en: "Feature edge", de: "Kante" }, { hex: style === undefined ? THEMES[edgeTheme].ink : style.ink[edgeTheme], alpha: edgeVisible ? 1 : 0 }, true));
    bindings[edgeBase] = edgeId;
    if (shell !== undefined) {
      const hullId = `${view}-hull`;
      materials.push(materialOf(hullId, { en: "Outline shell", de: "Konturhülle" }, { hex: style!.ink[edgeTheme], alpha: 1 }, true));
      bindings[hullBase] = hullId;
    }
    for (const root of slots.order) {
      const s = slots.map.get(root)!;
      const mine = (view === "forces" && (s.kind === "arrow" || s.kind === "mass")) || (view === "moments" && s.kind === "arc");
      if (!mine) continue;
      const id = `${view}-${s.material}`;
      if (!materials.some((m) => m.id === id)) materials.push(materialOf(id, { en: `Glyph ${s.detail}`, de: `Glyphe ${s.detail}` }, glyphPaintOf(s, theme)));
      bindings[s.material] = id;
      bindings[glyphEdgeOf(s.material)] = edgeId;
    }
    if (view === "thermal" && flow !== null)
      for (const m of flow.materials) {
        materials.push(materialOf(`${view}-${m.id}`, m.title, m.paint, true));
        bindings[m.id] = `${view}-${m.id}`;
      }
    return variantOf(view, VIEW_TITLES[view], bindings);
  });

  const glyphIds = nodes.filter((n) => n.tags?.includes("glyph") === true && !(n.tags.includes(FLOW_TAG) && n.parent !== null)).map((n) => n.id);

  const poses = new Map<Slug, Record<Slug, TransformPatch>>();
  for (const { pose } of instants.poses) {
    const isStatic = instants.at.kind === "pose" && instants.at.pose === pose;
    const patches: Record<Slug, TransformPatch> = {};
    if (!isStatic) for (const id of glyphIds) patches[id] = { scale: HIDDEN };
    poses.set(pose, patches);
  }

  const tracks = instants.clips.map((_, c) => [
    ...glyphIds.flatMap((id) => glyphSinks[c]!.get(id)?.finish() ?? []),
    ...colours.flatMap((part) => {
      const track = part.sinks[c]!.finish();
      return track === null ? [] : [track];
    }),
  ]);
  return { mode, scale, solids, nodes, materials, variants, poses, tracks, notes: volume.decisions };
  };
  return { consume, finish };
}

/** 🦴️ The plan of the skeleton shared by every scene: bone nodes, the bone patches of every pose, and per clip the bone tracks its `consume` streams (root translation always, as the root moves; a looping clip's root translation carries its per-cycle travel). */
function skeletonPlan(asset: Asset, instants: Instants, tap?: SharedModelOptions["onSample"]): { readonly nodes: Node[]; readonly poseBones: ReadonlyMap<Slug, Record<Slug, TransformPatch>>; readonly consume: Consumer; readonly tracksOf: (clip: number) => TimedTrack[] } {
  const nodes = skeletonOf(asset);
  const boneIds = nodes.map((n) => n.id);
  const baseOf = new Map(nodes.map((n) => [n.id, { translation: n.translation as Triple, rotation: n.rotation as Local["rotation"], scale: n.scale as Triple } as Local]));
  const poseBones = new Map<Slug, Record<Slug, TransformPatch>>();
  for (const { pose, state } of instants.poses) {
    const locals = modelNodePoseOf(state);
    const patches: Record<Slug, TransformPatch> = {};
    for (const id of boneIds) patches[id] = { translation: locals[id]!.translation, rotation: locals[id]!.rotation };
    poseBones.set(pose, patches);
  }
  const sinks = instants.clips.map(() => new Map(boneIds.map((bone) => [bone, nodeSink(bone, baseOf.get(bone)!, ["translation", "rotation"], bone === asset.rig.root ? ["translation"] : [])] as const)));
  const climbs = instants.clips.map(() => false);
  const consume: Consumer = (c, k, instant) => {
    const locals = modelNodePoseOf(instant.state);
    if (k === 0) {
      const played = asset.clips.find((candidate) => candidate.id === instants.clips[c]!.clip)!;
      climbs[c] = instant.query.kind === "clip" && instant.query.space === "world" && (played.inPlaceVelocity?.upMS ?? 0) !== 0;
    }
    const timeS = instants.clips[c]!.times[k]!;
    for (const [bone, sink] of sinks[c]!) {
      sink.push(timeS, locals[bone]!);
      if (tap !== undefined) for (const path of ["translation", "rotation"] as const) tap(instants.clips[c]!.clip, timeS, { node: bone, path }, locals[bone]![path]);
    }
  };
  const tracksOf = (c: number): TimedTrack[] => {
    const played = asset.clips.find((candidate) => candidate.id === instants.clips[c]!.clip)!;
    return boneIds.flatMap((bone) => {
      const sink = sinks[c]!.get(bone)!;
      const moving = sink.sinks.get("translation")!;
      let cycle: Triple | undefined;
      if (bone === asset.rig.root && played.loop && instants.clips[c]!.times.length > 1) {
        const first = moving.first!, last = moving.last!;
        const delta: Triple = [last[0]! - first[0]!, climbs[c] ? last[1]! - first[1]! : 0, last[2]! - first[2]!];
        if (Math.hypot(...delta) > 1e-9) cycle = delta;
      }
      return sink.finish(cycle);
    });
  };
  return { nodes, poseBones, consume, tracksOf };
}

/** 🪪️ A fragment in the ids of scene `scene`: every solid, material, glyph node and colour track target gets the prefix `<scene>-`, and every solid rides on an identity child node `<scene>-<bone>` of its bone (the kernel's scene-specific mesh node), so scenes share the skeleton and nothing else. */
function scoped(fragment: Fragment, scene: Slug, bones: ReadonlySet<Slug>): { readonly nodes: Node[]; readonly solids: Solid[]; readonly materials: Material[]; readonly variants: readonly Variant[]; readonly poses: ReadonlyMap<Slug, Record<Slug, TransformPatch>>; readonly tracks: readonly (readonly TimedTrack[])[] } {
  const p = (id: Slug): Slug => scopedId(scene, id);
  const used = new Set<Slug>();
  const solids: Solid[] = fragment.solids.map((s) => {
    used.add(s.node);
    return { ...s, id: p(s.id), node: p(s.node), material: p(s.material), ...(s.shell === undefined ? {} : { shell: { ...s.shell, material: p(s.shell.material) } }) } as Solid;
  });
  const meshNodes: Node[] = [...used].filter((n) => bones.has(n)).map((bone) => ({ id: p(bone), parent: bone, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], tags: ["scene-mesh", scene] }));
  const glyphs: Node[] = fragment.nodes.map((n) => ({ ...n, id: p(n.id), parent: n.parent === null ? null : p(n.parent) }));
  const materials: Material[] = fragment.materials.map((m) => ({ ...m, id: p(m.id) }));
  const variants: Variant[] = fragment.variants.map((v) => ({ ...v, bindings: Object.fromEntries(Object.entries(v.bindings).map(([from, to]) => [p(from), p(to)])) }));
  const rekey = (patches: Record<Slug, TransformPatch>): Record<Slug, TransformPatch> => Object.fromEntries(Object.entries(patches).map(([id, patch]) => [p(id), patch]));
  const poses = new Map([...fragment.poses].map(([id, patches]) => [id, rekey(patches)] as const));
  const retarget = (track: TimedTrack): TimedTrack => ("node" in track.target ? { ...track, target: { ...track.target, node: p(track.target.node) } } : { ...track, target: { ...track.target, material: p(track.target.material) } });
  const tracks = fragment.tracks.map((list) => list.map(retarget));
  return { nodes: [...meshNodes, ...glyphs], solids, materials, variants, poses, tracks };
}

function titleOfPose(asset: Asset, id: Slug): Text {
  return asset.poses.find((p) => p.id === id)!.title;
}

const MODE_TITLES: Readonly<Record<Mode, Text>> = { body: { en: "body", de: "Körper" }, thermal: { en: "thermal", de: "thermisch" }, structure: { en: "structure", de: "Tragwerk" } };

/** 🗿️ The procedural neutral model of one scale and mode of an asset; see {@link ModelOptions}. Throws {@link ModelRequestError} for a scale that is not authored, an unknown pose or clip, `CancelledError` when the operation was cancelled. */
export async function modelOf(asset: Asset, options: ModelOptions, operation: Operation = silentOperation): Promise<ModelDocument> {
  if (!(options.scale > 0) || !Number.isFinite(options.scale)) throw new ModelRequestError("model-bad-option", "scale");
  const styling = stylingOf(options);
  const mode = modeOf(options.view);
  const styled = styling !== undefined && mode === "body" ? styling : undefined;
  const volume = styled === undefined ? authoredAt(asset.volumes, options.scale, asset.id) : styledAt(styled, options.scale, asset.id);
  const request = resolveRequest(asset, options);
  const instants = await instantsOf(asset, request, options, { thermal: mode === "thermal", structure: mode === "structure" }, operation);
  const skeleton = skeletonPlan(asset, instants, options.onSample);
  const plan = fragmentPlan(asset, volume, mode, instants, options, styled?.style);
  await playClips(instants, [skeleton.consume, plan.consume], operation);
  const fragment = plan.finish();
  const poses: Pose[] = instants.poses.map(({ pose }) => ({ id: pose, title: titleOfPose(asset, pose), nodes: { ...skeleton.poseBones.get(pose)!, ...fragment.poses.get(pose)! } }));
  const animations: Animation[] = instants.clips.map(({ clip }, c) => animationOf(asset.clips.find((candidate) => candidate.id === clip)!, [...skeleton.tracksOf(c), ...fragment.tracks[c]!]));
  operation.report(1);
  return {
    version: "semio.model/v1",
    id: asset.id,
    title: asset.title,
    provenance: { generator: "staffage volume/v2", source: asset.id, notes: fragment.notes },
    nodes: [...skeleton.nodes, ...fragment.nodes],
    solids: fragment.solids,
    meshes: [],
    skins: [],
    materials: fragment.materials,
    variants: [...fragment.variants],
    poses,
    animations,
  };
}

/** 🏛️ The one procedural model of an asset with every requested authored scale: one kernel scene per scale and mode (`s50-body`, `s50-thermal`, `s50-structure`, …) over the one skeleton, all seven views as variants over every scene (a view recolours the scenes of its mode and leaves the other scenes at their base look), the poses and clips once. Throws {@link ModelRequestError} for a requested scale that is not authored (`model-scale-unavailable`) and for an asset with no authored scale (`model-no-authored-scale`). */
export async function modelOfAsset(asset: Asset, options: AssetModelOptions, operation: Operation = silentOperation): Promise<ModelDocument> {
  const styling = stylingOf(options);
  if (options.modes !== undefined && (options.modes.length === 0 || new Set(options.modes).size !== options.modes.length || options.modes.some((mode) => !MODES.includes(mode)))) throw new ModelRequestError("model-bad-option", "modes");
  const modes = options.modes === undefined ? MODES : MODES.filter((mode) => options.modes!.includes(mode));
  const realistic = authoredScales(asset.volumes);
  const scales = options.scales ?? (styling === undefined ? realistic : scalesOf(styling.rendition.volumes).filter((scale) => realistic.includes(scale)));
  if (scales.length === 0) throw new ModelRequestError("model-no-authored-scale", asset.id);
  const volumes = scales.map((scale) => authoredAt(asset.volumes, scale, asset.id));
  const bodies = new Map(scales.map((scale) => [scale, styling === undefined ? undefined : styledAt(styling, scale, asset.id)] as const));
  const request = resolveRequest(asset, options);
  const instants = await instantsOf(asset, request, options, { thermal: modes.includes("thermal"), structure: modes.includes("structure") }, operation);
  const skeleton = skeletonPlan(asset, instants, options.onSample);
  const bones = new Set(skeleton.nodes.map((n) => n.id));
  const scenes: Scene[] = [];
  const nodes: Node[] = [...skeleton.nodes];
  const glyphNodes: Node[] = [];
  const solids: Solid[] = [];
  const materials: Material[] = [];
  const variantBindings = new Map<View, { title: Text; bindings: Record<Slug, Slug> }>(VIEWS.map((view) => [view, { title: VIEW_TITLES[view], bindings: {} }]));
  const poseGlyphs = new Map<Slug, Record<Slug, TransformPatch>>(instants.poses.map(({ pose }) => [pose, {}]));
  const clipTracks = instants.clips.map((): TimedTrack[] => []);
  const notes: Text[] = [];
  const plans: { readonly volume: AuthoredVolume; readonly mode: Mode; readonly id: Slug; readonly plan: ReturnType<typeof fragmentPlan> }[] = [];
  for (const volume of volumes)
    for (const mode of modes) {
      if (operation.cancelled()) throw new CancelledError();
      await yieldToLoop();
      const styledBody = mode === "body" ? bodies.get(volume.denominator) : undefined;
      plans.push({ volume, mode, id: sceneIdOf(volume.denominator, mode), plan: fragmentPlan(asset, styledBody ?? volume, mode, instants, options, styledBody === undefined ? undefined : styling!.style) });
    }
  await playClips(instants, [skeleton.consume, ...plans.map(({ plan }) => plan.consume)], operation);
  for (const { volume, mode, id, plan } of plans) {
    if (operation.cancelled()) throw new CancelledError();
    await yieldToLoop();
    const fragment = plan.finish();
    const scene = scoped(fragment, id, bones);
    for (const node of scene.nodes) (node.tags?.includes("glyph") === true ? glyphNodes : nodes).push(node);
    solids.push(...scene.solids);
    materials.push(...scene.materials);
    for (const variant of scene.variants) Object.assign(variantBindings.get(variant.id as View)!.bindings, variant.bindings);
    for (const [pose, patches] of scene.poses) Object.assign(poseGlyphs.get(pose)!, patches);
    scene.tracks.forEach((list, c) => clipTracks[c]!.push(...list));
    scenes.push({ id, title: { en: `1:${volume.denominator} ${MODE_TITLES[mode].en}`, de: `1:${volume.denominator} ${MODE_TITLES[mode].de}` }, nodes: [...new Set(scene.solids.map((s) => s.node))], tags: [`scale-${volume.denominator}`, mode] });
    if (mode === "body") notes.push(...fragment.notes.map((t) => ({ en: `1:${volume.denominator}: ${t.en}`, de: `1:${volume.denominator}: ${t.de}` })));
  }
  nodes.push(...glyphNodes);
  const poses: Pose[] = instants.poses.map(({ pose }) => ({ id: pose, title: titleOfPose(asset, pose), nodes: { ...skeleton.poseBones.get(pose)!, ...poseGlyphs.get(pose)! } }));
  const animations: Animation[] = instants.clips.map(({ clip }, c) => animationOf(asset.clips.find((candidate) => candidate.id === clip)!, [...skeleton.tracksOf(c), ...clipTracks[c]!]));
  operation.report(1);
  return {
    version: "semio.model/v1",
    id: asset.id,
    title: asset.title,
    provenance: { generator: "staffage volume/v2", source: asset.id, notes },
    nodes,
    solids,
    meshes: [],
    skins: [],
    materials,
    variants: VIEWS.map((view) => variantOf(view, variantBindings.get(view)!.title, variantBindings.get(view)!.bindings)),
    poses,
    animations,
    scenes,
  };
}

/** 🧵️ Where the feature edges of a procedural document are seams: within one body scene, the flush surfaces of solids that are painted alike run on (the base material holds the colour, or the tone, and the gloss), so no line is drawn across a lawn, a roof or a wall built of several solids. Other scenes and glyphs keep every edge. */
export function seamsOf(document: ModelDocument): SeamLookOf {
  const scenes = (document.scenes ?? []).map((scene) => scene.id);
  const materials = new Map(document.materials.map((material) => [material.id, material]));
  const glyphs = new Set(document.solids.filter((solid) => solid.tags?.includes("glyph") === true || solid.tags?.includes(FLOW_TAG) === true).map((solid) => solid.material));
  return (source) => {
    const domain = scenes.find((id) => source.material.startsWith(`${id}-`)) ?? "";
    const material = materials.get(source.material);
    if (material === undefined || glyphs.has(source.material) || (domain !== "" && !domain.endsWith("-body"))) return undefined;
    return { domain, group: JSON.stringify([material.baseColor, material.roughness, material.metallic]) };
  };
}

/** 🌟️ The edge material of the feature-edge pass for the primitives of a procedural document: the base `edge` material of the primitive's scene (`<scene>-edge`; plain `edge` without scenes), except for the primitives of glyph solids, whose edges follow their own glyph material ({@link glyphEdgeOf}), and of the flow solids, whose edges (the rims of tube ends and arrow heads) keep the material of their solid and so show and hide with it. */
export function edgeMaterialOf(document: ModelDocument): (source: Primitive) => Slug {
  const glyphs = new Set(document.solids.filter((solid) => solid.tags?.includes("glyph") === true).map((solid) => solid.material));
  const prefixes = (document.scenes ?? []).map((scene) => `${scene.id}-`);
  const flow = new Set(document.solids.filter((solid) => solid.tags?.includes(FLOW_TAG) === true).map((solid) => solid.material));
  return (source) => (flow.has(source.material) ? source.material : glyphs.has(source.material) ? glyphEdgeOf(source.material) : `${prefixes.find((prefix) => source.material.startsWith(prefix)) ?? ""}edge`);
}

/** 🏛️ Architectural drawings: the plans, sections and elevations an authored representation carries beside its three standard views (`representation.drawings`), drawn through the very pipeline of `geometry.<viewpoint>`.
 *
 * A drawing is one viewpoint of the asset at rest whose shapes are authored in the bone-local coordinates of the FORWARD view of that viewpoint. {@link planOf} derives from the asset a twin whose representation of the scale holds the shapes of the drawing as the geometry of its viewpoint (the other two viewpoints empty, the sections of the standard views and the drawings themselves removed),
 * so evaluation, pens, hatches, hidden lines, print suitability, SVG, PDF and DXF treat a drawing exactly as they treat a view. Three things are a drawing's own:
 *
 * - `facing: "reverse"` is the view from the opposite side (side elevation from the left, front elevation from behind): the shapes stay authored in forward coordinates and {@link mirroredState} mirrors paper x, so an author never mirrors a number;
 * - the shapes of a drawing whose `cut` is `true` are drawn with the heavy section pen of the representation (`penOfShape`) and their hatch;
 * - the cut-line markers of the other drawings of the set: a plan carries the cut lines of the longitudinal and cross sections, a section the cut levels of the floor plans, drawn with the section marker of `../✂️section`; the room labels and notes of a drawing are `text` shapes in
 *   `{ en, de }` ({@link DrawingText}), drawn at their paper size in the language of the depiction and absent from a textless one.
 *
 * A vertical section whose plane is turned (`section.angleDeg`, {@link turnOf}) is drawn in the turned view: the twin stands on a frame bone that turns the whole rig about the world vertical axis ({@link sectionFrame}) and holds the shapes as its front elevation, so bodies, lofts and members are projected along the turned plane and the planar shapes are the paper coordinates of the turned view at rest, carried by their bone.
 *
 * Paper x of a reverse drawing is `-x` of its forward view: a point at forward paper x lies at `-x` (hand-computed in `🧫️fixtures/🏠️house-drawings/🔣️.json`, reproduced with shapely by `🧪️tests/🏠️house-drawings/🐍️.py`).
 *
 * @see ../../../🧬️schema/🟦️.ts — {@link ArchitecturalDrawing}
 * @see ../✂️section/🟦️.ts — the cut-line marker
 * @see ../../../🧪️tests/🏠️house-drawings/🥒️.feature — the scenarios
 */
import type { ArchitecturalDrawing, Asset, Bone, DrawingText, AuthoredRepresentation, DrawingKind, PlanarViewpoint, PrintProfile, Rig, ScaleDenominator, Shape, Slug, Text, ViewSection } from "../../../🧬️schema/🟦️.ts";
import type { EvaluatedShape, EvaluatedState, RepresentationResolution } from "../../🔗️contracts/🟦️.ts";
import { resolveRepresentation } from "../../🖨️representation/🟦️.ts";
import { RepresentationError, pickRepresentation } from "../../🖨️representation/🧭️pick/🟦️.ts";
import { LABEL_TEXT_MM } from "../../📐️units/🟦️.ts";
import type { Canvas, Ctx } from "../🧱️canvas/🟦️.ts";
import { drawSectionMarker } from "../✂️section/🟦️.ts";
import { sectionFrame, type SectionFrame } from "../🔭️views/🟦️.ts";

/** 📏️ The largest scale denominator at which a drawing carries the cut-line markers of the other drawings of its set (1:200 and larger; at 1:500 the site plan keeps the paper for the site). */
export const DRAWING_MARKER_MAX_DENOMINATOR = 200;

/** ❓️ Whether a shape of a drawing is a {@link DrawingText}. */
export const isDrawingText = (shape: Shape | DrawingText): shape is DrawingText => shape.kind === "text";

/** ✂️ A cut-line marker another drawing of the set stands for in this one: the section of the longitudinal (`elevation`) or cross (`front`) section in a plan, the cut level of a floor plan (`plan`) in a section. */
export type HostedMarker = { readonly id: Slug; readonly viewpoint: "elevation" | "front" | "plan"; readonly section: ViewSection };

/** 🗺️ Everything the depiction needs of one drawing at one scale: the drawing, the twin asset whose representation holds only its shapes, the viewpoint the twin holds them in (that of the drawing, the front elevation of the turned twin for a turned section), the texts, the markers and whether paper x is mirrored. */
export type DrawingPlan = {
  readonly drawing: ArchitecturalDrawing;
  readonly asset: Asset;
  readonly denominator: ScaleDenominator;
  readonly viewpoint: PlanarViewpoint;
  readonly mirrored: boolean;
  readonly texts: readonly DrawingText[];
  readonly markers: readonly HostedMarker[];
};

/** 🚫️ Thrown when an asset has no drawing of that id at that scale; the reason is stated in both languages and names the drawings that exist. */
export class DrawingMissingError extends Error {
  readonly asset: Slug;readonly drawing: Slug;readonly denominator: number;readonly known: readonly Slug[];
  constructor(asset: Slug, drawing: Slug, denominator: number, known: readonly Slug[]) {
    super(`asset "${asset}" has no drawing "${drawing}" at 1:${denominator}; drawings: ${known.join(", ") || "none"}`);
    this.asset = asset;
    this.drawing = drawing;
    this.denominator = denominator;
    this.known = known;
    this.name = "DrawingMissingError";
  }

  /** 🌍️ The refusal in both languages. */
  get reason(): Text {
    return { en: this.message, de: `Das Asset "${this.asset}" hat keine Zeichnung "${this.drawing}" bei 1:${this.denominator}; Zeichnungen: ${this.known.join(", ") || "keine"}` };
  }
}

/** 📚️ The drawings of an authored representation, in their authored order. */
export const drawingsOf = (representation: AuthoredRepresentation): readonly ArchitecturalDrawing[] => representation.drawings ?? [];

/** 📋️ The drawings the asset offers at a scale: those of the representation the scale picks, none for an unavailable scale. */
export function drawingsAt(asset: Asset, denominator: number): readonly ArchitecturalDrawing[] {
  const picked = pickRepresentation(asset, denominator);
  return picked.kind === "authored" ? drawingsOf(picked.representation) : [];
}

const SECTION_KINDS: readonly DrawingKind[] = ["section"];

function markersOf(drawings: readonly ArchitecturalDrawing[], drawing: ArchitecturalDrawing): readonly HostedMarker[] {
  const others = drawings.filter((other) => other.id !== drawing.id && other.section !== undefined);
  if (drawing.viewpoint === "plan") return others.filter((other) => SECTION_KINDS.includes(other.kind) && other.viewpoint !== "plan").map((other) => ({ id: other.id, viewpoint: other.viewpoint as "elevation" | "front", section: other.section! }));
  if (drawing.kind === "section") return others.filter((other) => other.kind === "floor-plan").map((other) => ({ id: other.id, viewpoint: "plan", section: other.section! }));
  return [];
}

/** 🧭️ The frame of the turned view of a drawing: that of a section of the side or the front elevation with an `angleDeg` other than 0, `undefined` for every other drawing. */
export function turnOf(drawing: ArchitecturalDrawing): SectionFrame | undefined {
  const section = drawing.section;
  return section === undefined || drawing.viewpoint === "plan" || (section.angleDeg ?? 0) === 0 ? undefined : sectionFrame(drawing.viewpoint, section.plane, section.angleDeg!);
}

/** 🎡️ The rig standing on a fixed frame bone abducted by `yawDeg`, which turns every bone about the world vertical axis through the origin. */
export function turnedRig(rig: Rig, yawDeg: number): Rig {
  let id = "section-frame";
  while (rig.bones.some((bone) => bone.id === id)) id = `${id}-of-drawing`;
  const frame: Bone = { id, parent: null, title: { en: "Section frame", de: "Schnittrahmen" }, x: 0, y: 0, angleDeg: 0, abductionDeg: yawDeg, lengthM: 0, joint: { type: "fixed" } };
  return { ...rig, root: id, bones: [frame, ...rig.bones.map((bone) => (bone.parent === null ? { ...bone, parent: id } : bone))] };
}

function derive(asset: Asset, picked: Extract<ReturnType<typeof pickRepresentation>, { readonly kind: "authored" }>, drawing: ArchitecturalDrawing): DrawingPlan {
  const { drawings, sections: _sections, geometry: _geometry, ...rest } = picked.representation;
  const shapes = drawing.geometry.filter((shape): shape is Shape => !isDrawingText(shape));
  const turn = turnOf(drawing);
  const viewpoint: PlanarViewpoint = turn === undefined ? drawing.viewpoint : "front";
  const geometry = { elevation: [] as readonly Shape[], front: [] as readonly Shape[], plan: [] as readonly Shape[], [viewpoint]: shapes };
  const twin = { ...rest, geometry } as AuthoredRepresentation;
  return {
    drawing,
    asset: { ...asset, ...(turn === undefined ? {} : { rig: turnedRig(asset.rig, turn.yawDeg) }), representations: { ...asset.representations, [picked.denominator]: twin } },
    denominator: picked.denominator,
    viewpoint,
    mirrored: drawing.facing === "reverse",
    texts: drawing.geometry.filter(isDrawingText),
    markers: markersOf(drawings ?? [], drawing),
  };
}

const PLANS = new WeakMap<Asset, Map<string, DrawingPlan>>();

/** 🧭️ The plan of drawing `id` of the representation a scale picks (memoised per asset); throws {@link DrawingMissingError} for an unknown id and `RepresentationError` for a scale the asset does not offer. */
export function planOf(asset: Asset, denominator: number, id: Slug): DrawingPlan {
  let kept = PLANS.get(asset);
  if (kept === undefined) PLANS.set(asset, (kept = new Map()));
  const key = `${denominator}|${id}`;
  const hit = kept.get(key);
  if (hit !== undefined) return hit;
  const picked = pickRepresentation(asset, denominator);
  if (picked.kind === "unavailable") throw new RepresentationError(picked, asset.id);
  const drawing = drawingsOf(picked.representation).find((candidate) => candidate.id === id);
  if (drawing === undefined) throw new DrawingMissingError(asset.id, id, denominator, drawingsOf(picked.representation).map((candidate) => candidate.id));
  const plan = derive(asset, picked, drawing);
  kept.set(key, plan);
  return plan;
}

/** 🖨️ How the scale of a drawing resolves under a print profile, the one measurement the depiction, the check and the validator share: the twin of its {@link DrawingPlan} in the rest pose, since a drawing is drawn in no other. */
export const resolveDrawing = (plan: DrawingPlan, denominator: number, profile: PrintProfile): RepresentationResolution => resolveRepresentation(plan.asset, { denominator }, profile, [plan.asset.presentation.defaultPose]);

/** 🪞️ The state with paper x of the drawing's viewpoint mirrored (`x ↦ −x`, the rings keep their orientation) when the drawing faces `reverse`, else the state itself. The extent of the side elevation is mirrored with it; every other part of the state is the state's own. */
export function mirroredState(state: EvaluatedState, plan: DrawingPlan): EvaluatedState {
  if (!plan.mirrored) return state;
  const flip = (shape: EvaluatedShape): EvaluatedShape => ({ ...shape, rings: shape.rings.map((ring) => ring.map((p) => ({ x: -p.x, y: p.y })).reverse()) });
  const shapes = { elevation: state.shapes.elevation, front: state.shapes.front, plan: state.shapes.plan, [plan.viewpoint]: state.shapes[plan.viewpoint].map(flip) };
  const b = state.bounds;
  return Object.create(state, { shapes: { value: shapes, enumerable: true }, bounds: { value: { minX: -b.maxX, maxX: -b.minX, minY: b.minY, maxY: b.maxY }, enumerable: true } }) as EvaluatedState;
}

/** 📐️ The title of a drawing in a language. */
export const titleOf = (drawing: ArchitecturalDrawing, language: "en" | "de"): string => drawing.title[language];

const FLIPPED = { start: "end", middle: "middle", end: "start" } as const;

/** 🔄️ The anchor and the counter-clockwise angle a {@link DrawingText} is set with on paper. A forward drawing keeps both. A reverse drawing mirrors paper x, so the baseline of angle θ would run at 180° − θ; glyphs stay readable (from the bottom or the right, angle in (−90°, 90°]), so a baseline that would turn past 90° is turned back by 180° and its anchor swaps start and end (a vertical baseline stays as it is). */
export function upright(text: DrawingText, mirrored: boolean): { readonly anchor: "start" | "middle" | "end"; readonly rotationDeg: number } {
  const anchor = text.anchor ?? "start";
  const turn = text.rotationDeg ?? 0;
  if (!mirrored) return { anchor, rotationDeg: turn };
  return turn === 90 ? { anchor, rotationDeg: 90 } : { anchor: FLIPPED[anchor], rotationDeg: -turn + 0 };
}

type Extent = { readonly minX: number; readonly maxX: number; readonly minY: number; readonly maxY: number };

/** ✍️ Draws the cut-line markers of the other drawings of the set and the texts of the drawing into the annotations layer; `extent` is the drawn extent of the figure in metres, paper up, in the mirrored frame. The texts and markers are the language of the depiction, so a textless depiction draws none. */
export function drawExtras(canvas: Canvas, ctx: Ctx, plan: DrawingPlan, extent: Extent | null): void {
  if (ctx.options.language === undefined) return;
  if (extent !== null && ctx.options.scale.denominator <= DRAWING_MARKER_MAX_DENOMINATOR) for (const marker of plan.markers) drawSectionMarker(canvas, ctx, `section:${marker.id}`, marker.viewpoint, marker.section, extent, marker.section.retained === "near");
  for (const text of plan.texts) {
    const { anchor, rotationDeg } = upright(text, plan.mirrored);
    const at = ctx.paper({ x: plan.mirrored ? -text.x : text.x, y: text.y });
    canvas.text("annotations", `text:${text.id}`, at, text.text[ctx.language], text.sizeMm ?? LABEL_TEXT_MM, ctx.colours.ink, { anchor, ...(text.weight === undefined ? {} : { weight: text.weight }), ...(rotationDeg === 0 ? {} : { rotationDeg }) });
  }
}

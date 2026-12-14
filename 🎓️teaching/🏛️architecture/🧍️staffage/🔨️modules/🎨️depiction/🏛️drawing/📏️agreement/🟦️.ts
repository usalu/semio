/** 📏️ The agreement of what a drawing marks as cut with the cut of the volume of its scale, a measured rule of `checkVolumes` (`volumes-drawing-cut`).
 *
 * A drawing with a `section` names a cut plane (a floor plan 1.0 m above its finished floor, a section across the body). Its shapes with `cut: true` are the walls, slabs and roofs that plane passes through. The body of the same scale is the physical truth: the plane slices the solids of
 * `volumes[scale].body` (posed at the query, the default pose) into loops. The rule is one-sided as the design states it: every point on the boundary of a cut shape lies within {@link CUT_AGREEMENT_TOLERANCE_MM} paper millimetres of the cut of the volume (inside it, or no farther from its outline than the tolerance);
 * a drawing with a cut plane that cuts the volume but marks nothing as cut disagrees as well. A drawing without a section names no plane and has nothing to compare: the cut terrain block an elevation shows at its edge is no disagreement. The measure also reports how far the volume cut reaches beyond the drawn cut (`uncoveredMm`) for the author, which is information and not a rule: the volume may cut furniture the drawing leaves out.
 * Drawn in forward coordinates, before a reverse drawing is mirrored. A turned section (`section.angleDeg`) is measured in its turned view: the frames of the turned twin of the drawing pose the body, which is cut at the forward position of the plane in that frame and projected to its front elevation.
 *
 * @see ../🟦️.ts — the drawing plan
 * @see ../../../🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts — `worldSolids`, `cutLoops`
 * @see ../../../../🧪️tests/🏠️house-drawings/🥒️.feature — the scenarios
 */
import type { ArchitecturalDrawing, Asset, Slug, Text } from "../../../../🧬️schema/🟦️.ts";
import { PLANAR_VIEWPOINTS } from "../../../../🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../../🧮️evaluation/🟦️.ts";
import { CUT, cutLoops, project, worldSolids, type Point, type World } from "../../../🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { drawingsOf, planOf, turnOf, type DrawingPlan } from "../🟦️.ts";
import type { EvaluatedState } from "../../../🔗️contracts/🟦️.ts";
import { pickRepresentation } from "../../../🖨️representation/🧭️pick/🟦️.ts";

/** 📏️ How far in paper millimetres a drawn cut may lie from the cut of the volume. */
export const CUT_AGREEMENT_TOLERANCE_MM = 1;

/** 🧾️ What was measured for one drawing at one scale; distances in paper millimetres. `outsideMm` is the greatest distance of a point of a drawn cut outline from the volume cut (0 inside it), `uncoveredMm` the greatest distance of a volume cut vertex from the drawn cut (information). */
export type CutAgreement = {
  readonly asset: Slug;
  readonly drawing: Slug;
  readonly denominator: number;
  readonly plane: number | null;
  readonly toleranceMm: number;
  readonly drawnCuts: number;
  readonly volumeLoops: number;
  readonly outsideMm: number;
  readonly uncoveredMm: number;
  readonly agrees: boolean;
  readonly reason: Text | null;
};

/** 🔁️ One closed loop of a cut. */
export type Loop = readonly Point[];

const distanceToSegment = (p: Point, a: Point, b: Point): number => {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / length));
  return Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy));
};

const insideEvenOdd = (p: Point, loops: readonly Loop[]): boolean => {
  let inside = false;
  for (const loop of loops)
    for (let i = 0, j = loop.length - 1; i < loop.length; j = i++) {
      const a = loop[i]!;
      const b = loop[j]!;
      if (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x) inside = !inside;
    }
  return inside;
};

const outlineDistance = (p: Point, loops: readonly Loop[]): number => {
  let best = Infinity;
  for (const loop of loops) for (let i = 0, j = loop.length - 1; i < loop.length; j = i++) best = Math.min(best, distanceToSegment(p, loop[j]!, loop[i]!));
  return best;
};

/** 📐️ The distance of a point from a region given as groups of loops (one group per solid, even-odd inside each): 0 inside, else the distance to the nearest outline. */
export function distanceToRegion(p: Point, groups: readonly (readonly Loop[])[]): number {
  if (groups.some((loops) => insideEvenOdd(p, loops))) return 0;
  return groups.reduce((best, loops) => Math.min(best, outlineDistance(p, loops)), Infinity);
}

function samples(loops: readonly Loop[], stepM: number): Point[] {
  const out: Point[] = [];
  for (const loop of loops)
    for (let i = 0, j = loop.length - 1; i < loop.length; j = i++) {
      const a = loop[j]!;
      const b = loop[i]!;
      const n = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / stepM));
      for (let k = 0; k < n; k++) out.push({ x: a.x + ((b.x - a.x) * k) / n, y: a.y + ((b.y - a.y) * k) / n });
    }
  return out;
}

const base = (asset: Asset, drawing: ArchitecturalDrawing, denominator: number): Pick<CutAgreement, "asset" | "drawing" | "denominator" | "toleranceMm"> => ({ asset: asset.id, drawing: drawing.id, denominator, toleranceMm: CUT_AGREEMENT_TOLERANCE_MM });

function cutOf(asset: Asset, plan: DrawingPlan, state: EvaluatedState, scale: number): readonly (readonly Loop[])[] {
  const turn = turnOf(plan.drawing);
  const view = plan.viewpoint;
  const worlds: readonly World[] = worldSolids(turn === undefined ? asset : plan.asset, state.bones, scale, "body");
  return worlds.map((solid) => cutLoops(solid, CUT[view].axis, turn === undefined ? plan.drawing.section!.plane : turn.plane).map((loop) => loop.map((q) => project(view, q[0]!, q[1]!, q[2]!)))).filter((loops) => loops.length > 0);
}

/** 🔪️ The cut of the body of the scale by the section plane of drawing `drawingId`, as the agreement rule measures it: one group of loops per solid the plane crosses, in the metres of the forward view of the drawing (the turned view for a turned section), paper up; empty for a drawing without a section or a scale without an authored volume. Throws as `planOf` does. */
export function volumeCut(asset: Asset, denominator: number, drawingId: Slug, query?: Parameters<typeof evaluateDrawing>[1]): readonly (readonly Loop[])[] {
  const plan = planOf(asset, denominator, drawingId);
  if (plan.drawing.section === undefined) return [];
  return cutOf(asset, plan, evaluateDrawing(plan.asset, query ?? { kind: "pose", pose: plan.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } }), plan.denominator);
}

/** 📏️ Measures the agreement of the cut of drawing `drawingId` with the volume of its scale at a query (default: the default pose); throws as `planOf` does. */
export function measureCutAgreement(asset: Asset, denominator: number, drawingId: Slug, query?: Parameters<typeof evaluateDrawing>[1]): CutAgreement {
  const plan = planOf(asset, denominator, drawingId);
  const drawing = plan.drawing;
  const selector = { kind: "scale", scale: { denominator } } as const;
  const state = evaluateDrawing(plan.asset, query ?? { kind: "pose", pose: plan.asset.presentation.defaultPose }, selector);
  const cuts = state.shapes[plan.viewpoint].filter((shape) => shape.shape.cut === true);
  const emptiness = { drawnCuts: cuts.length, volumeLoops: 0, outsideMm: 0, uncoveredMm: 0 };
  const section = drawing.section;
  if (section === undefined) return { ...base(asset, drawing, denominator), plane: null, ...emptiness, agrees: true, reason: null };
  const picked = pickRepresentation(asset, denominator);
  const volume = (asset.volumes as Readonly<Record<string, { readonly status: string }>>)[String(picked.kind === "authored" ? picked.denominator : denominator)];
  if (volume?.status !== "authored") return { ...base(asset, drawing, denominator), plane: section.plane, ...emptiness, outsideMm: Infinity, agrees: false, reason: { en: `Drawing "${drawing.id}" cuts at ${section.plane} m but 1:${denominator} has no authored volume to compare with.`, de: `Zeichnung "${drawing.id}" schneidet bei ${section.plane} m, aber 1:${denominator} hat kein erarbeitetes Volumen zum Vergleich.` } };
  const groups = cutOf(asset, plan, state, picked.kind === "authored" ? picked.denominator : denominator);
  const volumeLoops = groups.reduce((sum, loops) => sum + loops.length, 0);
  const mm = denominator / 1000;
  const drawn = cuts.map((cut) => cut.rings);
  const points = drawn.flatMap((rings) => samples(rings, 0.5 * mm));
  const outsideMm = points.length === 0 ? 0 : Math.max(...points.map((p) => distanceToRegion(p, groups))) / mm;
  const drawnGroups = drawn.map((rings) => rings.map((ring) => ring as Loop));
  const vertices = groups.flatMap((loops) => loops.flat());
  const uncoveredMm = vertices.length === 0 ? 0 : drawnGroups.length === 0 ? Infinity : Math.max(...vertices.map((p) => distanceToRegion(p, drawnGroups))) / mm;
  const missing = cuts.length === 0 && volumeLoops > 0;
  const agrees = outsideMm <= CUT_AGREEMENT_TOLERANCE_MM && !missing;
  const reason: Text | null = agrees ? null : missing
    ? { en: `Drawing "${drawing.id}" cuts the volume of 1:${denominator} at ${section.plane} m but marks nothing as cut.`, de: `Zeichnung "${drawing.id}" schneidet das Volumen von 1:${denominator} bei ${section.plane} m, markiert aber nichts als geschnitten.` }
    : { en: `What drawing "${drawing.id}" marks as cut lies up to ${outsideMm.toFixed(2)} paper mm from the cut of the volume of 1:${denominator} at ${section.plane} m; at most ${CUT_AGREEMENT_TOLERANCE_MM} mm is allowed.`, de: `Was Zeichnung "${drawing.id}" als geschnitten markiert, liegt bis zu ${outsideMm.toFixed(2)} Papier-mm vom Schnitt des Volumens von 1:${denominator} bei ${section.plane} m entfernt; erlaubt sind höchstens ${CUT_AGREEMENT_TOLERANCE_MM} mm.` };
  return { ...base(asset, drawing, denominator), plane: section.plane, drawnCuts: cuts.length, volumeLoops, outsideMm, uncoveredMm, agrees, reason };
}

/** 📏️ The agreement of every drawing of an asset with a planar viewpoint at every authored scale (or only at `denominator`), with the position of the drawing in its representation; a drawing that cannot be planned or measured is reported as a disagreement with the message of the error, so that a validator tool never throws on it. */
export function cutAgreements(asset: Asset, denominator?: number): readonly { readonly index: number; readonly agreement: CutAgreement }[] {
  const out: { index: number; agreement: CutAgreement }[] = [];
  for (const rep of Object.values(asset.representations)) {
    if (rep.status !== "authored" || (denominator !== undefined && rep.denominator !== denominator)) continue;
    drawingsOf(rep).forEach((drawing, index) => {
      if (!PLANAR_VIEWPOINTS.includes(drawing.viewpoint)) return;
      try {
        out.push({ index, agreement: measureCutAgreement(asset, rep.denominator, drawing.id) });
      } catch (error) {
        const reason = (error as Error).message;
        out.push({ index, agreement: { ...base(asset, drawing, rep.denominator), plane: drawing.section?.plane ?? null, drawnCuts: 0, volumeLoops: 0, outsideMm: Infinity, uncoveredMm: Infinity, agrees: false, reason: { en: `Drawing "${drawing.id}" at 1:${rep.denominator} could not be measured against the volume: ${reason}`, de: `Zeichnung "${drawing.id}" bei 1:${rep.denominator} konnte nicht am Volumen gemessen werden: ${reason}` } } });
      }
    });
  }
  return out;
}

/** 🩺️ A finding of the agreement rule in the shape of the validator's issue (`path`, `code`, bilingual `message`). */
export type CutAgreementIssue = { readonly path: string; readonly code: "drawing-cut-disagrees"; readonly message: Text };

/** 🩺️ Every disagreement of the drawings of an asset with the volumes of their scales, one issue per drawing and scale; `checkVolumes` reports them as the measured rule `volumes-drawing-cut`. */
export function drawingCutIssues(asset: Asset, denominator?: number): readonly CutAgreementIssue[] {
  return cutAgreements(asset, denominator).flatMap(({ index, agreement }) => (agreement.agrees || agreement.reason === null ? [] : [{ path: `representations.${agreement.denominator}.drawings[${index}]`, code: "drawing-cut-disagrees" as const, message: agreement.reason }]));
}

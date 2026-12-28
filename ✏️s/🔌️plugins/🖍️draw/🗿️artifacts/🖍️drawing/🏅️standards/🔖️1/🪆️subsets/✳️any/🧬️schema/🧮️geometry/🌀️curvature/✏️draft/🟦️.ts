/** ✏️ The curvature draft under presses, drags and releases; twin of the Rust module. */
import { type PathGeometrySegment } from "../../../🟦️.ts";
import { CURVATURE_CAPACITY, curvatureHit, curvaturePreview, type CurvaturePoint } from "../🟦️.ts";

type Point = [number, number];
/** 🖱️ The held point of a draft. */
export interface CurvatureHold { index: number; origin: Point; moved: boolean; closes: boolean }
/** 📝️ The points clicked so far and the one under the button. */
export interface CurvatureDraftState { points: CurvaturePoint[]; held: CurvatureHold | null }

/** 👇️ A press: on a point it holds it (`corner` toggles it), elsewhere it places one. */
export function curvaturePress(draft: CurvatureDraftState, at: Point, tolerance: number, corner: boolean): void {
  if (!at.every(Number.isFinite)) return;
  let index = curvatureHit(draft.points, at, tolerance), closes = false;
  if (index !== null) {
    if (corner) draft.points[index] = { point: draft.points[index]!.point, corner: !draft.points[index]!.corner };
    closes = !corner && index === 0 && draft.points.length > 1;
  } else {
    if (draft.points.length >= CURVATURE_CAPACITY) return;
    index = draft.points.push({ point: at, corner }) - 1;
  }
  draft.held = { index, origin: at, moved: false, closes };
}

/** ↔️ Moves the held point once the pointer has left the press by `threshold`. */
export function curvatureDrag(draft: CurvatureDraftState, to: Point, threshold: number): void {
  const held = draft.held;
  if (!held || !to.every(Number.isFinite) || !(held.moved || Math.hypot(to[0] - held.origin[0], to[1] - held.origin[1]) >= threshold)) return;
  held.moved = true;
  const point = draft.points[held.index];
  if (point) draft.points[held.index] = { point: to, corner: point.corner };
}

/** 🔁️ Whether releasing now closes the path. */
export const curvatureClosing = (draft: CurvatureDraftState): boolean => draft.held !== null && draft.held.closes && !draft.held.moved;

/** 👆️ Lets the held point go; whether that closes the path. */
export function curvatureRelease(draft: CurvatureDraftState): boolean {
  const closing = curvatureClosing(draft);
  draft.held = null;
  return closing;
}

/** 🔙️ Removes the last point; whether a draft stays. */
export function curvatureRemoveLast(draft: CurvatureDraftState): boolean {
  draft.held = null;
  draft.points.pop();
  return draft.points.length > 0;
}

/** 👁️ The path to paint: up to `pointer` while no point is held, closed while closing. */
export function curvatureDraftPath(draft: CurvatureDraftState, pointer: Point | null): PathGeometrySegment[] {
  const closed = curvatureClosing(draft);
  return curvaturePreview(draft.points, draft.held === null && !closed ? pointer : null, closed).segments;
}

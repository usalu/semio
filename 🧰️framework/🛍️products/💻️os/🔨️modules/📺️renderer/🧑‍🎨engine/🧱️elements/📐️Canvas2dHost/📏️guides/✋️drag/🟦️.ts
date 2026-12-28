/** 📏️ Ruler guide drags: pulling guides out of the rulers, moving, turning and dropping them back, as pure steps over one scene. */
import { screenToWorldLogical, type CanvasCamera } from "../../📷️camera-math/🟦️.ts";
import { CANVAS_RULER_THICKNESS_PX } from "../🟦️.ts";

/** 🖱️ How close in screen pixels a press must be to grab a guide. */
export const CANVAS_GUIDE_GRAB_PX = 4;
/** 🌐️ The largest distance from the origin a guide may have. */
export const CANVAS_GUIDE_POSITION_MAXIMUM = 10_000_000;

/** ↔️ The coordinate a guide fixes: `x` is a vertical line, `y` a horizontal line. */
export type CanvasGuideAxisV1 = "x" | "y";
export type CanvasGuideV1 = { readonly id: string; readonly axis: CanvasGuideAxisV1; readonly position: number; readonly locked: boolean };
export type CanvasGuideSceneV1 = {
  readonly camera: CanvasCamera;
  readonly width: number;
  readonly height: number;
  readonly insets: { readonly top: number; readonly left: number };
  readonly rulers: boolean;
  readonly visible: boolean;
  readonly viewLocked: boolean;
  readonly guides: readonly CanvasGuideV1[];
};
export type CanvasGuidePointerV1 = { readonly x: number; readonly y: number; readonly alt: boolean; readonly shift: boolean };
/** ✋️ One open drag: `source` is the guide being moved, absent while a new one leaves a ruler. */
export type CanvasGuideDragV1 = { readonly source: CanvasGuideV1 | null; readonly own: CanvasGuideAxisV1; readonly axis: CanvasGuideAxisV1; readonly position: number; readonly discard: boolean; readonly moved: boolean };
export type CanvasGuideCommandV1 =
  | { readonly action: "addGuide"; readonly args: { readonly axis: CanvasGuideAxisV1; readonly value: number } }
  | { readonly action: "moveGuide"; readonly args: { readonly id: string; readonly axis: CanvasGuideAxisV1; readonly value: number } }
  | { readonly action: "removeGuide"; readonly args: { readonly id: string } };

/** 📐️ The ruler under a screen point; both rulers start below the window chrome insets. */
export function canvasRulerAtV1(point: { readonly x: number; readonly y: number }, scene: CanvasGuideSceneV1): "top" | "left" | "corner" | null {
  if (!scene.rulers) return null;
  const top = Math.max(0, scene.insets.top), left = Math.max(0, scene.insets.left);
  if (point.x < left || point.y < top) return null;
  const across = point.y < top + CANVAS_RULER_THICKNESS_PX, down = point.x < left + CANVAS_RULER_THICKNESS_PX;
  return across && down ? "corner" : across ? "top" : down ? "left" : null;
}

/** 🎯️ The grabbable guide nearest a screen point, the later one on a tie. */
export function canvasGuideAtV1(point: { readonly x: number; readonly y: number }, scene: CanvasGuideSceneV1): CanvasGuideV1 | null {
  if (!scene.visible || scene.viewLocked) return null;
  const zoom = scene.camera.zoom || 1, world = screenToWorldLogical(point.x, point.y, scene.camera, scene.width, scene.height);
  let best: CanvasGuideV1 | null = null, distance = CANVAS_GUIDE_GRAB_PX / zoom;
  for (const guide of scene.guides) {
    const next = Math.abs(world[guide.axis] - guide.position);
    if (!guide.locked && next <= distance) [best, distance] = [guide, next];
  }
  return best;
}

/** 🚪️ Opens a drag from a ruler or on a guide; `null` leaves the press to the canvas. */
export function canvasGuidePressV1(pointer: CanvasGuidePointerV1, scene: CanvasGuideSceneV1): CanvasGuideDragV1 | null {
  const ruler = canvasRulerAtV1(pointer, scene);
  if (ruler === "corner") return null;
  const source = ruler === null ? canvasGuideAtV1(pointer, scene) : null;
  if (ruler === null && source === null) return null;
  const own = source ? source.axis : ruler === "top" ? "y" : "x";
  return { source, own, axis: own, position: source ? source.position : screenToWorldLogical(pointer.x, pointer.y, scene.camera, scene.width, scene.height)[own], discard: ruler !== null, moved: false };
}

/** 🖱️ Follows the pointer: Alt switches the direction, Shift rounds to whole units, a ruler marks the guide for dropping. */
export function canvasGuideMoveV1(drag: CanvasGuideDragV1, pointer: CanvasGuidePointerV1, scene: CanvasGuideSceneV1): CanvasGuideDragV1 {
  const axis: CanvasGuideAxisV1 = pointer.alt ? (drag.own === "x" ? "y" : "x") : drag.own;
  const exact = screenToWorldLogical(pointer.x, pointer.y, scene.camera, scene.width, scene.height)[axis];
  const value = pointer.shift ? Math.floor(exact + 0.5) : exact;
  const position = Math.min(Math.max(value, -CANVAS_GUIDE_POSITION_MAXIMUM), CANVAS_GUIDE_POSITION_MAXIMUM);
  return { ...drag, axis, position, discard: canvasRulerAtV1(pointer, scene) !== null, moved: true };
}

/** 🏁️ The one command the drag commits, or `null` when nothing changes. */
export function canvasGuideReleaseV1(drag: CanvasGuideDragV1): CanvasGuideCommandV1 | null {
  const { source, axis, position } = drag;
  if (!drag.moved || !Number.isFinite(position)) return null;
  if (source === null) return drag.discard ? null : { action: "addGuide", args: { axis, value: position } };
  if (drag.discard) return { action: "removeGuide", args: { id: source.id } };
  return axis === source.axis && position === source.position ? null : { action: "moveGuide", args: { id: source.id, axis, value: position } };
}

/** 🔢️ One open numeric entry: a double click on a guide, or on a ruler for a new one. Values are document units. */
export type CanvasGuideEntryV1 = { readonly source: CanvasGuideV1 | null; readonly axis: CanvasGuideAxisV1; readonly value: number };

/** 🔢️ The numeric entry a double click opens, or `null` when it belongs to the canvas. */
export function canvasGuideEntryV1(point: { readonly x: number; readonly y: number }, scene: CanvasGuideSceneV1): CanvasGuideEntryV1 | null {
  const drag = canvasGuidePressV1({ ...point, alt: false, shift: true }, scene);
  return drag && { source: drag.source, axis: drag.axis, value: drag.source ? drag.source.position : Math.floor(drag.position + 0.5) };
}

/** ⌨️ The command Enter commits for the typed text; `null` for text that is no reachable number or changes nothing. */
export function canvasGuideEnterV1(entry: CanvasGuideEntryV1, text: string): CanvasGuideCommandV1 | null {
  const value = text.trim() === "" ? Number.NaN : Number(text.trim().replace(",", "."));
  if (!Number.isFinite(value) || Math.abs(value) > CANVAS_GUIDE_POSITION_MAXIMUM) return null;
  if (entry.source === null) return { action: "addGuide", args: { axis: entry.axis, value } };
  return value === entry.source.position ? null : { action: "moveGuide", args: { id: entry.source.id, axis: entry.axis, value } };
}

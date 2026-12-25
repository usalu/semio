/** 🧭️ Canvas navigation: what a wheel event asks for, the held Space that turns a drag into a pan, and the bounds that fit and fit-to-selection frame. */
import { localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { uiDataLabel, type ContextMenuItem } from "@semio-tech/ui-react";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { isEditableEventTarget } from "../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import type { CanvasLayerRecord } from "../🖍️layer-paint/🟦️.ts";
import { surfaceEmptyStateV1, type SurfaceEmptyStateV1 } from "../../🈳️empty-state/🟦️.tsx";

/** 🖱️ The fields of a wheel event that tell a wheel notch, a trackpad scroll and a pinch apart. */
export type CanvasWheelInputV1 = { readonly deltaX: number; readonly deltaY: number; readonly deltaMode: number; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly shiftKey: boolean };

export type CanvasWheelIntentV1 =
  | { readonly kind: "notch"; readonly deltaY: number }
  | { readonly kind: "pinch"; readonly factor: number }
  | { readonly kind: "pan"; readonly dx: number; readonly dy: number };

/** 📏️ A vertical pixel delta below this comes from a touch surface, not from a wheel notch. */
export const CANVAS_WHEEL_NOTCH_PX = 40;
/** ⏳️ How long after a scroll the following events stay part of it. */
export const CANVAS_WHEEL_SCROLL_HOLD_MS = 160;

/** 🖐️ `pinch` zooms smoothly (a pinch or ctrl/meta with a fine delta), `notch` zooms one step, `pan` moves the canvas (two-finger scroll, or shift with a wheel); `scrolling` keeps a fast swipe a pan. */
export function canvasWheelIntentV1(input: CanvasWheelInputV1, scrolling: boolean): CanvasWheelIntentV1 {
  const pixels = input.deltaMode === 0;
  const fine = pixels && Math.abs(input.deltaY) < CANVAS_WHEEL_NOTCH_PX;
  if (input.ctrlKey || input.metaKey) return fine ? { kind: "pinch", factor: Math.exp(-input.deltaY / 100) } : { kind: "notch", deltaY: input.deltaY };
  if (input.shiftKey) return { kind: "pan", dx: input.deltaX || input.deltaY, dy: input.deltaX ? input.deltaY : 0 };
  if (pixels && (scrolling || input.deltaX !== 0 || fine || !Number.isInteger(input.deltaY))) return { kind: "pan", dx: input.deltaX, dy: input.deltaY };
  return { kind: "notch", deltaY: input.deltaY };
}

let spaceHeld = false;
let spaceOwners = 0;
const onSpace = (event: KeyboardEvent) => {
  if (event.key === " ") spaceHeld = event.type === "keydown" && !isEditableEventTarget(event.target);
};
const onBlur = () => {
  spaceHeld = false;
};

/** ⌨️ Starts following the Space key for one canvas and returns its release. */
export function trackCanvasSpaceV1(): () => void {
  if (spaceOwners++ === 0) {
    window.addEventListener("keydown", onSpace, true);
    window.addEventListener("keyup", onSpace, true);
    window.addEventListener("blur", onBlur);
  }
  return () => {
    if (--spaceOwners > 0) return;
    window.removeEventListener("keydown", onSpace, true);
    window.removeEventListener("keyup", onSpace, true);
    window.removeEventListener("blur", onBlur);
    spaceHeld = false;
  };
}

/** 🫱️ Hands the held Space to a surface that presses with it, so that press does not pan. */
export function yieldCanvasSpaceV1(): void {
  spaceHeld = false;
}

/** ✋️ Whether Space is held, so a left drag pans. */
export function canvasSpaceHeldV1(): boolean {
  return spaceHeld;
}

const FIT_ROWS = {
  en: { fit: "Zoom to fit", selection: "Zoom to selection" },
  de: { fit: "Auf Inhalt zoomen", selection: "Auf Auswahl zoomen" },
} as const;

/** 🔍️ The two view rows a canvas adds to its context menu, labelled in the reader's language, with their keys. */
export function canvasViewMenuRowsV1(locale: string, fit: (scope: "all" | "selection") => void, hasSelection: boolean): ContextMenuItem[] {
  const text = localizedTextsV1<keyof typeof FIT_ROWS.en>(FIT_ROWS, locale);
  return [
    { id: "canvas.view.separator", separator: true },
    { id: "canvas.view.fit", label: uiDataLabel(text.fit), shortcut: "Shift+1", onSelect: () => fit("all") },
    { id: "canvas.view.fit-selection", label: uiDataLabel(text.selection), shortcut: "Shift+2", disabled: !hasSelection, onSelect: () => fit("selection") },
  ];
}

/** ⌨️ Which fit a keydown asks of the canvas in `host`: Shift+1 everything, Shift+2 the selection, with the pointer over it or the focus inside, never from a text field. */
export function canvasFitKeyScopeV1(event: KeyboardEvent, host: HTMLElement | null): "all" | "selection" | null {
  const scope = event.code === "Digit1" ? "all" : event.code === "Digit2" ? "selection" : null;
  if (!scope || !event.shiftKey || event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented || !host || isEditableEventTarget(event.target)) return null;
  return host.matches(":hover") || (event.target instanceof Node && host.contains(event.target)) ? scope : null;
}

/** 🎯️ The ids the app shows as selected: the meta layer's `selectionIds` or gumball selection, and every layer marked `selected`. */
export function canvasSelectedIdsV1(layers: readonly CanvasLayerRecord[]): ReadonlySet<string> {
  const ids = new Set<string>();
  for (const layer of layers) {
    const meta = layer as { readonly selectionIds?: readonly string[]; readonly gumball?: { readonly selectionIds?: readonly string[] } };
    if (layer.role === "meta") for (const id of [...(meta.selectionIds ?? []), ...(meta.gumball?.selectionIds ?? [])]) ids.add(id);
    else if (layer.selected && layer.id) ids.add(layer.id);
  }
  return ids;
}

function layerPoints(layer: CanvasLayerRecord): readonly (readonly [number, number])[] {
  const points: (readonly [number, number])[] = [...(layer.points ?? [])];
  const x = layer.x ?? layer.base?.x, y = layer.y ?? layer.base?.y;
  if (x !== undefined && y !== undefined) points.push([x, y], [x + (layer.width ?? layer.base?.width ?? 0), y + (layer.height ?? layer.base?.height ?? 0)]);
  if (layer.x0 !== undefined && layer.y0 !== undefined) points.push([layer.x0, layer.y0]);
  if (layer.x1 !== undefined && layer.y1 !== undefined) points.push([layer.x1, layer.y1]);
  const [a = 1, b = 0, c = 0, d = 1, e = 0, f = 0] = layer.transform ?? [];
  for (const segment of layer.segments ?? []) {
    const { to, ctrl, ctrl1, ctrl2 } = segment as { readonly to?: readonly number[]; readonly ctrl?: readonly number[]; readonly ctrl1?: readonly number[]; readonly ctrl2?: readonly number[] };
    for (const point of [to, ctrl, ctrl1, ctrl2]) if (point) points.push([a * point[0]! + c * point[1]! + e, b * point[0]! + d * point[1]! + f]);
  }
  return points;
}

/** 🖼️ The world rectangle `[x0, y0, x1, y1]` around the drawn layers, or around those of `ids`; `null` when nothing has an extent. */
export function canvasContentBoundsV1(layers: readonly CanvasLayerRecord[], ids?: ReadonlySet<string>): readonly [number, number, number, number] | null {
  let bounds: [number, number, number, number] | null = null;
  for (const layer of layers) {
    if (layer.role === "meta" || layer.viewportAnchored || (ids && !(layer.id && ids.has(layer.id)))) continue;
    for (const [x, y] of layerPoints(layer)) {
      if (!Number.isFinite(x) || !Number.isFinite(y)) continue;
      bounds = bounds ? [Math.min(bounds[0], x), Math.min(bounds[1], y), Math.max(bounds[2], x), Math.max(bounds[3], y)] : [x, y, x, y];
    }
  }
  return bounds;
}

/** 🈳️ The empty state a `meta` layer states for a canvas with nothing to show. */
export function canvasEmptyStateV1(layersJson: string | undefined): SurfaceEmptyStateV1 | null {
  const layers = canvas2dLayerRecords(layersJson ?? "[]") as readonly { readonly role?: string; readonly emptyState?: unknown }[];
  return surfaceEmptyStateV1(layers.find((record) => record.role === "meta" && record.emptyState !== undefined)?.emptyState);
}

/** ✏️ What the gesture bar needs from the layers: whether a gesture runs (`gesture`) or Tab has a target (`gestureCycle`) on the meta layer, and whether the select tool shows a selection. */
export function canvasGestureFlagsV1(layersJson: string | undefined, activeUtility = ""): { readonly running: boolean; readonly cycle: boolean; readonly selected: boolean } {
  const layers = canvas2dLayerRecords(layersJson ?? "[]") as CanvasLayerRecord[];
  const metas = layers.filter((record) => record.role === "meta") as readonly { readonly gesture?: unknown; readonly gestureCycle?: unknown; readonly utility?: string }[];
  const utility = metas.find((meta) => meta.utility !== undefined)?.utility ?? activeUtility;
  return { running: metas.some((meta) => meta.gesture === true), cycle: metas.some((meta) => meta.gestureCycle === true), selected: (utility === "" || utility.startsWith("select")) && canvasSelectedIdsV1(layers).size > 0 };
}

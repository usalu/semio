/** 🧭️ Canvas navigation: what a wheel event asks for, the held Space that turns a drag into a pan, and the bounds that fit and fit-to-selection frame. */
import { canvasInteractionV1, canvasMetaValueV1 } from "../🧾️meta/🟦️.ts";
import { localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { formatKeybindingShortcut, uiDataLabel, type ContextMenuItem } from "@semio-tech/ui-react";
import { canvas2dLayerRecords } from "@semio-tech/framework";
import { editorCanvasOwnsKey } from "../../⌨️editor-input/🟦️.ts";
import type { CanvasLayerRecord } from "../🖍️layer-paint/🟦️.ts";
import { canvasContentBoundsV1 } from "./📐️content-bounds/🟦️.ts";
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

let spaceOwner: HTMLElement | null = null;

/** ⌨️ Capture Space for the addressed canvas until release, blur or unmount. */
export function trackCanvasSpaceV1(readHost: () => HTMLElement | null): () => void {
  let held: HTMLElement | null = null;
  const clear = () => {
    if (spaceOwner === held) spaceOwner = null;
    held = null;
  };
  const press = (event: KeyboardEvent) => {
    if (event.key !== " " || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    const host = readHost();
    if (editorCanvasOwnsKey(host, event)) spaceOwner = held = host;
  };
  const release = (event: KeyboardEvent) => {
    if (event.key === " ") clear();
  };
  window.addEventListener("keydown", press, true);
  window.addEventListener("keyup", release, true);
  window.addEventListener("blur", clear);
  return () => {
    window.removeEventListener("keydown", press, true);
    window.removeEventListener("keyup", release, true);
    window.removeEventListener("blur", clear);
    clear();
  };
}

/** 🫱️ A keyboard cursor takes Space from its own pan gesture. */
export function yieldCanvasSpaceV1(target: Element): void {
  if (spaceOwner?.contains(target)) spaceOwner = null;
}

/** ✋️ Whether a press on this canvas should pan. */
export function canvasSpaceHeldV1(target: Element | null): boolean {
  return !!target && !!spaceOwner?.contains(target);
}

const FIT_ROWS = {
  en: { fit: "Zoom to fit", selection: "Zoom to selection" },
  de: { fit: "Auf Inhalt zoomen", selection: "Auf Auswahl zoomen" },
} as const;

/** 🔍️ The two view rows a canvas adds to its context menu, labelled in the reader's language, with their keys. */
export type CanvasFitShortcutPolicyV1 = Readonly<Record<"all" | "selection", { readonly managed: boolean; readonly shortcut: string | null }>>;

/** ⌨️ Uses app commands where declared, and the canvas defaults elsewhere. */
export function canvasFitShortcutPolicyV1(declared: ReadonlyMap<string, string>, effective: ReadonlyMap<string, string>, platform?: string): CanvasFitShortcutPolicyV1 {
  const entry = (action: string, fallback: string) => {
    const managed = declared.has(action);
    const keys = managed ? effective.get(action) : undefined;
    return { managed, shortcut: managed ? keys ? formatKeybindingShortcut(keys, platform) : null : fallback };
  };
  return { all: entry("fitDrawing", "Shift+1"), selection: entry("fitSelection", "Shift+2") };
}

export function canvasViewMenuRowsV1(locale: string, fit: (scope: "all" | "selection") => void, hasSelection: boolean, policy = canvasFitShortcutPolicyV1(new Map(), new Map())): ContextMenuItem[] {
  const text = localizedTextsV1<keyof typeof FIT_ROWS.en>(FIT_ROWS, locale);
  return [
    { id: "canvas.view.separator", separator: true },
    { id: "canvas.view.fit", label: uiDataLabel(text.fit), shortcut: policy.all.shortcut ?? undefined, onSelect: () => fit("all") },
    { id: "canvas.view.fit-selection", label: uiDataLabel(text.selection), shortcut: policy.selection.shortcut ?? undefined, disabled: !hasSelection, onSelect: () => fit("selection") },
  ];
}

/** ⌨️ Which fit a keydown asks of the canvas in `host`: Shift+1 everything, Shift+2 the selection, only in the addressed canvas. */
export function canvasFitKeyScopeV1(event: KeyboardEvent, host: HTMLElement | null, policy?: CanvasFitShortcutPolicyV1): "all" | "selection" | null {
  const scope = event.code === "Digit1" ? "all" : event.code === "Digit2" ? "selection" : null;
  if (!scope || policy?.[scope].managed || !event.shiftKey || event.ctrlKey || event.metaKey || event.altKey || !editorCanvasOwnsKey(host, event)) return null;
  return scope;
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

export { canvasContentBoundsV1 };

/** 🎯️ Fits the authoritative selection extent when the picture supplies it. */
export function canvasSelectionBoundsV1(layers: readonly CanvasLayerRecord[]): ReturnType<typeof canvasContentBoundsV1> {
  const hint = layers.find(layer => layer.role === "meta" && layer.selectionBounds !== undefined)?.selectionBounds;
  if (hint === undefined) return canvasContentBoundsV1(layers, canvasSelectedIdsV1(layers));
  if (!Array.isArray(hint) || hint.length !== 4 || !hint.every(value => Number.isFinite(value))) return null;
  const [left, top, right, bottom] = hint;
  return left <= right && top <= bottom ? [left, top, right, bottom] : null;
}

/** 🈳️ The empty state a `meta` layer states for a canvas with nothing to show. */
export function canvasEmptyStateV1(layersJson: string | undefined): SurfaceEmptyStateV1 | null {
  return surfaceEmptyStateV1(canvasMetaValueV1(layersJson, "emptyState"));
}

/** ✏️ What the gesture bar needs from the layers: whether a gesture runs (`gesture`) or Tab has a target (`gestureCycle`) on the meta layer, and whether a canvas that selects (the select tool, or one that moves what is pressed) shows a selection. */
export function canvasGestureFlagsV1(layersJson: string | undefined, activeUtility?: string): { readonly running: boolean; readonly cycle: boolean; readonly selected: boolean } {
  const layers = canvas2dLayerRecords(layersJson ?? "[]") as CanvasLayerRecord[];
  const { utility = "", running, cycle, pickDrag } = canvasInteractionV1(layersJson, activeUtility);
  return { running, cycle, selected: (pickDrag !== null || utility === "" || utility.startsWith("select")) && canvasSelectedIdsV1(layers).size > 0 };
}

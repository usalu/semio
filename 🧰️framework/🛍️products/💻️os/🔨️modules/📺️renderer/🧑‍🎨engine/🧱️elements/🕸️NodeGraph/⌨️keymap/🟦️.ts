import { editorMenuKey } from "../../⌨️editor-input/menu.ts";
/** ⌨️ What one key press means on a node-graph surface beyond the arrow, Enter and Escape navigation of the diagram keyboard law. Undo, redo and the clipboard are not listed: they belong to the shell's history chords and the browser's clipboard events.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}.
 */

export type GraphKeyPress = { readonly key: string; readonly code?: string; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly shiftKey: boolean; readonly altKey: boolean };

export type GraphKeyIntent =
  | { readonly kind: "zoom"; readonly direction: 1 | -1 }
  | { readonly kind: "fit"; readonly scope: "all" | "selection" }
  | { readonly kind: "move"; readonly dx: number; readonly dy: number }
  | { readonly kind: "delete" }
  | { readonly kind: "selectAll" }
  | { readonly kind: "duplicate" }
  | { readonly kind: "group" }
  | { readonly kind: "ungroup" }
  | { readonly kind: "rename" }
  | { readonly kind: "tidy" }
  | { readonly kind: "preview" }
  | { readonly kind: "disable" }
  | { readonly kind: "search" }
  | { readonly kind: "menu" }
  | { readonly kind: "help" };

/** 📏️ World units one Alt+arrow press moves the selection; with Shift it moves one unit. */
export const NODE_GRAPH_NUDGE_STEP = 16;

const ARROWS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

/** 👁️ The `setPreviewOff` arguments that toggle `targets` against the surface's preview-off roster: all off turns them on, otherwise all go off. */
export function previewToggleArgs(previewOffJson: string | null | undefined, targets: readonly string[]): { readonly ids: readonly string[]; readonly value: boolean } | null {
  if (targets.length === 0) return null;
  const off = new Set<unknown>(JSON.parse(previewOffJson || "[]") as readonly unknown[]);
  return { ids: targets, value: !targets.every((id) => off.has(id)) };
}

/** 📴️ Whether a document widget is turned off; `null` for one that cannot be: only operators, calls and clusters hold the `$disabled` parameter. */
export function widgetDisabled(widget: unknown): boolean | null {
  const { kind, neuronKind, params } = (widget ?? {}) as { readonly kind?: unknown; readonly neuronKind?: unknown; readonly params?: { readonly $disabled?: unknown } };
  if (kind !== "cluster" && (kind !== "neuron" || neuronKind === "input" || neuronKind === "output")) return null;
  return params?.$disabled === true;
}

/** 📴️ The `nodeGraphEdit` rows that turn the `targets` which can be off, or all of them on again when every one already is. */
export function disableToggleRows(hostSnapshotJson: string | null | undefined, targets: readonly string[]): readonly Record<string, unknown>[] {
  const widgets = (JSON.parse(hostSnapshotJson || "{}") as { readonly widgets?: readonly { readonly id?: unknown }[] }).widgets ?? [];
  const states = targets.flatMap((nodeId) => {
    const off = widgetDisabled(widgets.find((widget) => widget.id === nodeId));
    return off === null ? [] : [{ nodeId, off }];
  });
  const value = String(!states.every((state) => state.off));
  return states.map(({ nodeId }) => ({ operation: "setNodeParam", nodeId, key: "disabled", value }));
}

/** 🗝️ The intent of one press; `null` leaves it to the diagram keyboard law, the shell or the browser. */
export function graphKeyIntent(press: GraphKeyPress): GraphKeyIntent | null {
  const modified = press.ctrlKey || press.metaKey;
  if (press.altKey) {
    const arrow = ARROWS[press.key];
    if (!arrow || modified) return null;
    const step = press.shiftKey ? 1 : NODE_GRAPH_NUDGE_STEP;
    return { kind: "move", dx: arrow[0] * step, dy: arrow[1] * step };
  }
  if (modified) {
    const key = press.key.toLowerCase();
    if (key === "g") return { kind: press.shiftKey ? "ungroup" : "group" };
    if (press.shiftKey) return null;
    return key === "a" ? { kind: "selectAll" } : key === "d" ? { kind: "duplicate" } : key === "e" ? { kind: "disable" } : null;
  }
  if (editorMenuKey(press)) return { kind: "menu" };
  if (press.key === "?") return { kind: "help" };
  if (press.shiftKey && (press.code === "Digit0" || press.key === ")")) return { kind: "fit", scope: "selection" };
  if (press.key === "+" || press.key === "=") return { kind: "zoom", direction: 1 };
  if (press.key === "-" || press.key === "_") return { kind: "zoom", direction: -1 };
  if (press.key === "0") return { kind: "fit", scope: "all" };
  if (press.key === "F2") return { kind: "rename" };
  if (press.shiftKey && press.key.toLowerCase() === "l") return { kind: "tidy" };
  if (press.key === "Delete" || press.key === "Backspace") return { kind: "delete" };
  if (!press.shiftKey && press.key.toLowerCase() === "p") return { kind: "preview" };
  if (press.key === "/" || press.key === "f" || press.key === "F") return { kind: "search" };
  return null;
}

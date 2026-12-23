/** 🎯️ TypeScript twin of the whole-selection reach: every visible, unlocked top-level layer. */
export interface ReachLayer {
  readonly id: string;
  readonly visible: boolean;
  readonly locked: boolean;
  readonly children?: readonly ReachLayer[];
}

/** 🫳️ Whether `layer` or one of its descendants is named by `selected`. */
function holds(layer: ReachLayer, selected: ReadonlySet<string>): boolean {
  return selected.has(layer.id) || (layer.children ?? []).some((child) => holds(child, selected));
}

/** ✅️ The select-all set in paint order; a group stands for its children. */
export function selectAllLayers(layers: readonly ReachLayer[]): string[] {
  return layers.filter((layer) => layer.visible && !layer.locked).map((layer) => layer.id);
}

/** 🔁️ The select-all set without every layer the selection already touches. */
export function invertLayerSelection(layers: readonly ReachLayer[], selected: readonly string[]): string[] {
  const chosen = new Set(selected);
  return selectAllLayers(layers.filter((layer) => !holds(layer, chosen)));
}

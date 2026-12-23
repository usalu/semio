/** 🗂️ TypeScript twin of the layer arrangement planner: the tree each grouping, step, drop and selection leaves behind. */
export type LayerNode = {
  readonly id: string;
  readonly locked: boolean;
  readonly children?: LayerNode[];
  readonly kind?: string;
  readonly visible?: boolean;
  readonly opacity?: number;
  readonly blendMode?: string;
  readonly mask?: { readonly enabled: boolean } | null;
};
export type UngroupChange = "opacity" | "blend" | "mask" | "hidden" | "inner";
export type Arrangement = "group" | "ungroup" | "raise" | "lower" | "toTop" | "toBottom" | "drop" | "selectAbove" | "selectBelow" | "extendAbove" | "extendBelow";
export type Outcome = { readonly layers: LayerNode[]; readonly selected?: string[] };

type Place = { readonly siblings: LayerNode[]; readonly index: number; readonly parent: LayerNode | undefined };

const find = (layers: LayerNode[], id: string, parent?: LayerNode): Place | undefined => {
  for (const [index, layer] of layers.entries()) {
    if (layer.id === id) return { siblings: layers, index, parent };
    const found = layer.children && find(layer.children, id, layer);
    if (found) return found;
  }
  return undefined;
};

const lockedInside = (layer: LayerNode): boolean => layer.locked || (layer.children ?? []).some(lockedInside);
const lockedAbove = (layers: LayerNode[], id: string): boolean => {
  const place = find(layers, id);
  return !!place?.parent && (place.parent.locked || lockedAbove(layers, place.parent.id));
};
const editable = (layers: LayerNode[], id: string): boolean => {
  const place = find(layers, id)!;
  return !place.siblings[place.index]!.locked && !lockedAbove(layers, id);
};
const roots = (layers: LayerNode[], ids: readonly string[]): LayerNode[] => layers.flatMap((layer) => (ids.includes(layer.id) ? [layer] : roots(layer.children ?? [], ids)));
const listed = (layers: LayerNode[]): string[] => [...layers].reverse().flatMap((layer) => [layer.id, ...listed(layer.children ?? [])]);

const relocate = (layers: LayerNode[], id: string, parent: string | undefined, at: (siblings: LayerNode[]) => number): void => {
  const from = find(layers, id)!;
  const [lifted] = from.siblings.splice(from.index, 1);
  const destination = parent === undefined ? layers : find(layers, parent)!.siblings[find(layers, parent)!.index]!.children!;
  destination.splice(Math.min(at(destination), destination.length), 0, lifted!);
};

const shown = (layer: LayerNode): boolean => layer.visible !== false;
const blended = (layer: LayerNode): boolean => (layer.blendMode ?? "normal") !== "normal";
const changes: readonly [UngroupChange, (group: LayerNode) => boolean][] = [
  ["opacity", (group) => (group.opacity ?? 1) !== 1],
  ["blend", blended],
  ["mask", (group) => group.mask?.enabled === true],
  ["hidden", (group) => !shown(group)],
  ["inner", (group) => group.children!.some((layer) => shown(layer) && (layer.kind === "adjustment" || blended(layer)))],
];

/** 📣️ What ungrouping the selected groups stops applying to their layers. */
export function ungroupChanges(document: readonly LayerNode[], selection: readonly string[]): UngroupChange[] {
  const groups = roots(document as LayerNode[], selection).filter((layer) => layer.children);
  return changes.filter(([, applies]) => groups.some(applies)).map(([change]) => change);
}

export function arrangeLayers(document: readonly LayerNode[], selection: readonly string[], arrangement: Arrangement, drop?: { readonly target: string; readonly position: string }): Outcome {
  const layers = structuredClone(document) as LayerNode[];
  if (arrangement === "selectAbove" || arrangement === "selectBelow" || arrangement === "extendAbove" || arrangement === "extendBelow") {
    const order = listed(layers);
    const at = order.flatMap((id, index) => (selection.includes(id) ? [index] : []));
    if (!at.length) return { layers, selected: order.slice(0, 1) };
    const above = arrangement.endsWith("Above");
    const next = order[above ? Math.max(at[0]! - 1, 0) : Math.min(at.at(-1)! + 1, order.length - 1)]!;
    const kept = arrangement.startsWith("extend") ? at.map((index) => order[index]!) : [];
    return { layers, selected: kept.includes(next) ? kept : [...kept, next] };
  }
  if (drop?.target.endsWith(":empty")) return arrangeLayers(document, selection, arrangement, { target: drop.target.slice(0, -":empty".length), position: "inside" });
  const chosen = roots(layers, selection).filter((layer) => arrangement !== "ungroup" || layer.children);
  if (!chosen.length) throw new Error(arrangement === "ungroup" ? "raster-layer-group-required" : "raster-layer-selection-required");
  const ids = chosen.map((layer) => layer.id);
  if (drop && ids.includes(drop.target)) return { layers };
  for (const layer of chosen) if (lockedInside(layer) || lockedAbove(layers, layer.id)) throw new Error("raster-layer-locked");
  const parentOf = (id: string): string | undefined => find(layers, id)!.parent?.id;
  const step = (id: string, direction: 1 | -1): void => {
    const place = find(layers, id)!;
    const next = place.siblings[place.index + direction];
    if (next) {
      if (ids.includes(next.id)) return;
      if (next.children && editable(document as LayerNode[], next.id)) relocate(layers, id, next.id, (siblings) => (direction > 0 ? 0 : siblings.length));
      else relocate(layers, id, place.parent?.id, () => place.index + direction);
    } else if (place.parent) {
      const group = place.parent.id;
      relocate(layers, id, parentOf(group), () => find(layers, group)!.index + (direction > 0 ? 1 : 0));
    }
  };
  if (arrangement === "group") {
    const top = find(layers, ids.at(-1)!)!;
    const group: LayerNode = { id: "G", locked: false, children: [] };
    top.siblings.splice(top.index + 1, 0, group);
    ids.forEach((id, slot) => relocate(layers, id, "G", () => slot));
    return { layers, selected: ["G"] };
  }
  if (arrangement === "ungroup") {
    for (const layer of chosen) {
      const place = find(layers, layer.id)!;
      place.siblings.splice(place.index, 1, ...layer.children!);
    }
    return { layers, selected: chosen.flatMap((layer) => layer.children!.map((child) => child.id)) };
  }
  if (arrangement === "raise") for (const id of [...ids].reverse()) step(id, 1);
  if (arrangement === "lower") for (const id of ids) step(id, -1);
  if (arrangement === "toTop") for (const id of ids) relocate(layers, id, parentOf(id), (siblings) => siblings.length);
  if (arrangement === "toBottom") for (const id of [...ids].reverse()) relocate(layers, id, parentOf(id), () => 0);
  if (arrangement === "drop" && drop) {
    if (!find(layers, drop.target)) throw new Error("raster-layer-target-missing");
    if (chosen.some((layer) => find(layer.children ?? [], drop.target))) throw new Error("raster-layer-drop-cycle");
    const parent = drop.position === "inside" ? drop.target : parentOf(drop.target);
    if (parent !== undefined && !editable(layers, parent)) throw new Error("raster-layer-locked");
    let previous: string | undefined;
    for (const id of ids) {
      relocate(layers, id, parent, (siblings) => {
        const anchor = previous ?? (drop.position === "inside" ? undefined : drop.target);
        if (anchor === undefined) return siblings.length;
        return siblings.findIndex((layer) => layer.id === anchor) + (previous !== undefined || drop.position === "before" ? 1 : 0);
      });
      previous = id;
    }
  }
  return { layers };
}

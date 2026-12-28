/** 🚩️ Sets one flag of several layers in one edit, the TypeScript twin of the layer list's eye and lock command.
 * @see ./🧬️schema/🔣️.json */

export type LayerFlag = "visible" | "locked";
export type FlagLayer = Readonly<{ id: string; visible: boolean; locked: boolean; children?: readonly FlagLayer[] }>;
export type LayerFlagChange = Readonly<{ mutation: "setLayerVisible" | "setLayerLocked"; layerId: string; value: boolean }>;

function find(layers: readonly FlagLayer[], id: string): FlagLayer | undefined {
  for (const layer of layers) {
    const found = layer.id === id ? layer : find(layer.children ?? [], id);
    if (found) return found;
  }
  return undefined;
}

/** 🔀️ Turns `flag` of the first named layer around and gives every named layer that value. */
export function toggleLayerFlag(layers: readonly FlagLayer[], ids: readonly string[], flag: LayerFlag): readonly LayerFlagChange[] {
  const named = [...new Set(ids)].flatMap((id) => find(layers, id) ?? []);
  if (named.length === 0) return [];
  const value = !named[0]![flag];
  return named.filter((layer) => layer[flag] !== value).map((layer) => ({ mutation: flag === "visible" ? "setLayerVisible" : "setLayerLocked", layerId: layer.id, value }));
}

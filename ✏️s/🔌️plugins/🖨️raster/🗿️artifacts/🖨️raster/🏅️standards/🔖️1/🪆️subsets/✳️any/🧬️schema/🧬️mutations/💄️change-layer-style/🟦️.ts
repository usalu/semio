/** 💄️ The `change-layer-style` contract and its pure replay: one pixel or group layer gets a new style, its pixels stay. */
import { layerStyleFault, type LayerStyle } from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/🟦️.ts";

export type ChangeLayerStyle = { layerId: string; style: LayerStyle | null };

export type StyledNode = { id: string; kind: string; style?: LayerStyle | null; children?: StyledNode[] } & Record<string, unknown>;

function find(layers: readonly StyledNode[], id: string): StyledNode | undefined {
  for (const layer of layers) {
    const found = layer.id === id ? layer : layer.children && find(layer.children, id);
    if (found) return found;
  }
  return undefined;
}

function replace(layers: readonly StyledNode[], next: StyledNode): StyledNode[] {
  return layers.map(layer => (layer.id === next.id ? next : layer.children ? { ...layer, children: replace(layer.children, next) } : layer));
}

/** 🔁️ Replays the mutation; `undefined` is the refusal of a missing or adjustment layer and of an invalid or empty style. */
export function changeLayerStyle(layers: readonly StyledNode[], mutation: ChangeLayerStyle): StyledNode[] | undefined {
  const layer = find(layers, mutation.layerId);
  const { style } = mutation;
  if (!layer || layer.kind === "adjustment") return undefined;
  if (style && ((!style.dropShadow && !style.outline) || layerStyleFault(style))) return undefined;
  const { style: _previous, ...rest } = layer;
  return replace(layers, style ? { ...rest, style } : (rest as StyledNode));
}

/** ↩️ The mutation that restores what `layers` holds before `mutation` applies. */
export function invertChangeLayerStyle(layers: readonly StyledNode[], mutation: ChangeLayerStyle): ChangeLayerStyle | undefined {
  if (!changeLayerStyle(layers, mutation)) return undefined;
  return { layerId: mutation.layerId, style: find(layers, mutation.layerId)!.style ?? null };
}

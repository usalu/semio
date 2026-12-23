/** 🔤️ The `change-layer-content` contract and its pure replay: one pixel layer gets new content, pixels and placement, or stays as it is. */
import type { RasterLayerContent } from "../../🔤️content/🟦️.ts";

export type ContentTransform = { x: number; y: number; a: number; b: number; c: number; d: number };

export type ContentPixels = { imageKey: string | null; width: number | null; height: number | null };

export type ChangeLayerContent = { layerId: string; expectedImageKey: string | null; content: RasterLayerContent | null; pixels: ContentPixels; transform?: ContentTransform | null };

export type ContentNode = { id: string; kind: string; imageKey?: string | null; width?: number | null; height?: number | null; transform?: ContentTransform; content?: RasterLayerContent | null; children?: ContentNode[] } & Record<string, unknown>;

function find(layers: readonly ContentNode[], id: string): ContentNode | undefined {
  for (const layer of layers) {
    const found = layer.id === id ? layer : layer.children && find(layer.children, id);
    if (found) return found;
  }
  return undefined;
}

function replace(layers: readonly ContentNode[], next: ContentNode): ContentNode[] {
  return layers.map(layer => (layer.id === next.id ? next : layer.children ? { ...layer, children: replace(layer.children, next) } : layer));
}

function withContent(layer: ContentNode, content: RasterLayerContent | null): ContentNode {
  const { content: _previous, ...rest } = layer;
  return content ? { ...rest, content } : (rest as ContentNode);
}

/** 🔁️ Replays the mutation; `undefined` is the refusal of a missing or non-pixel layer, a stale image revision or content without pixels. */
export function changeLayerContent(layers: readonly ContentNode[], assets: ReadonlySet<string>, mutation: ChangeLayerContent): ContentNode[] | undefined {
  const layer = find(layers, mutation.layerId);
  const { imageKey, width, height } = mutation.pixels;
  if (!layer || layer.kind !== "pixel" || (layer.imageKey ?? null) !== mutation.expectedImageKey) return undefined;
  if ((mutation.content && imageKey === null) || (imageKey !== null && !assets.has(imageKey))) return undefined;
  return replace(layers, withContent({ ...layer, imageKey, width, height, transform: mutation.transform ?? layer.transform }, mutation.content));
}

/** ↩️ The mutation that restores what `layers` holds before `mutation` applies. */
export function invertChangeLayerContent(layers: readonly ContentNode[], mutation: ChangeLayerContent): ChangeLayerContent | undefined {
  const layer = find(layers, mutation.layerId);
  if (!layer || layer.kind !== "pixel") return undefined;
  return {
    layerId: mutation.layerId,
    expectedImageKey: mutation.pixels.imageKey,
    content: layer.content ?? null,
    pixels: { imageKey: layer.imageKey ?? null, width: layer.width ?? null, height: layer.height ?? null },
    transform: mutation.transform ? layer.transform : null,
  };
}

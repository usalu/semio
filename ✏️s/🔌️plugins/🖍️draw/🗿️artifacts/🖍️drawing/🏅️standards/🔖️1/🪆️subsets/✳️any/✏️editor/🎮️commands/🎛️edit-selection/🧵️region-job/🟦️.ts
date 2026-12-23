/** 🧵️ Publication of finished region results into the layer tree, twin of the Rust region job. */
import type { PathGeometrySegment } from "../../../../🧬️schema/🟦️.ts";
import { placed, type PathLayer } from "../🪡️paths/🟦️.ts";

export type RegionCommand = "outlineStroke" | "offsetPath" | "flattenBoolean" | "erasePaths" | "simplifyPaths";

function find(layers: readonly PathLayer[], id: string): PathLayer | null {
  for (const layer of layers) {
    if (layer.id === id) return layer;
    const found = layer.kind === "group" ? find(layer.children!, id) : null;
    if (found) return found;
  }
  return null;
}

const operandsOf = (layers: PathLayer[], layer: PathLayer): string[] => layer.kind !== "boolean" ? [] : (layer.children as unknown as string[]).flatMap(id => {
  const operand = find(layers, id);
  if (operand?.locked) throw new Error("Unlock the Boolean operands");
  return [id, ...(operand ? operandsOf(layers, operand) : [])];
});

/** 🧾️ Publishes every result as one edit; `results` are in the coordinates of the replaced layer. */
export function publishRegions(source: readonly PathLayer[], command: RegionCommand, ids: readonly string[], results: readonly PathGeometrySegment[][], fresh: () => string): { layers: PathLayer[]; selection: string[] } {
  const layers = structuredClone(source) as PathLayer[], selection: string[] = [], consumed: string[] = [];
  const isText = (id: string) => (find(layers, id)?.kind as string | undefined) === "text";
  [...ids.entries()].sort(([, a], [, b]) => Number(isText(b)) - Number(isText(a))).forEach(([at, id]) => {
    const found = placed(layers, id);
    if (!found) throw new Error("drawing.selection.a-selected-layer-no-longer-exists");
    const { layer, siblings } = found, segments = results[at]!, index = siblings.indexOf(layer);
    if (command === "erasePaths" || command === "simplifyPaths") {
      const kind = layer.kind as string;
      if (kind !== "path" && !(command === "erasePaths" && kind === "shape")) throw new Error(command === "erasePaths" ? "The eraser changes paths and shapes only" : "Select paths to simplify");
      if (!segments.length) { siblings.splice(index, 1); return; }
      const { id: name, name: label, visible, locked, opacity, blendMode, transform, attributes } = layer as PathLayer & Record<string, unknown>;
      siblings.splice(index, 1, { id: name, kind: "path", name: label, visible, locked, opacity, blendMode, transform, attributes, segments: [...segments] } as unknown as PathLayer);
      return;
    }
    if (!segments.length) throw new Error("Nothing remains of the path");
    if (command === "outlineStroke" && (layer.kind as string) === "text") {
      const { content: _content, x: _x, y: _y, size: _size, fontFamily: _fontFamily, typography: _typography, ...base } = layer as PathLayer & Record<string, unknown>;
      siblings.splice(index, 1, { ...base, kind: "path", segments: [...segments] } as PathLayer);
      selection.push(id);
      return;
    }
    const path = (name: string, attributes: PathLayer["attributes"]): PathLayer => {
      const { shapeKind: _shape, operation: _operation, children: _children, ...base } = layer;
      return { ...base, id: name, kind: "path", attributes, segments: [...segments] } as PathLayer;
    };
    if (command === "outlineStroke") {
      const stroke = layer.attributes.stroke as { color: number[]; paint?: unknown } | null | undefined;
      if (!stroke) throw new Error("Select layers with a stroke");
      const attributes = { fillRule: "nonzero", fill: stroke.paint ?? { kind: "solid", color: stroke.color }, stroke: null };
      if (layer.attributes.fill) {
        const name = fresh();
        layer.attributes.stroke = null;
        siblings.splice(index + 1, 0, path(name, attributes));
        selection.push(name);
      } else {
        siblings.splice(index, 1, path(id, attributes));
        selection.push(id);
      }
    } else if (command === "offsetPath") {
      const name = fresh();
      siblings.splice(index + 1, 0, path(name, { ...layer.attributes, fillRule: "evenodd" }));
      selection.push(name);
    } else {
      if (layer.kind !== "boolean") throw new Error("Select Boolean layers to flatten");
      consumed.push(...operandsOf(layers, layer));
      siblings.splice(index, 1, path(id, { ...layer.attributes, fillRule: "evenodd" }));
      selection.push(id);
    }
  });
  const shared = new Set<string>();
  const collect = (nodes: readonly PathLayer[]) => nodes.forEach(node => {
    if (node.kind === "boolean" && !consumed.includes(node.id)) for (const id of node.children as unknown as string[]) shared.add(id);
    else if (node.kind === "group") collect(node.children!);
  });
  collect(layers);
  const remove = (nodes: PathLayer[]): PathLayer[] => nodes.filter(node => !consumed.includes(node.id) || shared.has(node.id) || ids.includes(node.id)).map(node => node.kind === "group" ? { ...node, children: remove(node.children!) } : node);
  return { layers: remove(layers), selection };
}

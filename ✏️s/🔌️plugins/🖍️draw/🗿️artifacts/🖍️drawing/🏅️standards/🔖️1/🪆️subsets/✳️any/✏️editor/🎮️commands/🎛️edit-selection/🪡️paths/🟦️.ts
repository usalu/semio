/** 🪡️ Join, compound and scissors planning over a layer tree, twin of the Rust path planner. */
import type { DrawingTransform } from "../../../../🧬️schema/🧬️mutations/🟦️.ts";
import type { PathGeometrySegment } from "../../../../🧬️schema/🟦️.ts";
import { drawingTransformToMatrix } from "../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import { inverse, multiply, type Matrix } from "../../../../🧬️schema/🧮️geometry/🟦️.ts";
import { assemble, contours, cut, join } from "../../../../🧬️schema/🧮️geometry/🪡️contours/🟦️.ts";

export interface PathLayer {
  id: string; kind: string; visible: boolean; locked: boolean; transform: DrawingTransform;
  attributes: { fillRule: string; fill?: unknown; stroke?: unknown }; segments?: PathGeometrySegment[]; children?: PathLayer[]; [key: string]: unknown;
}
export interface Placed { layer: PathLayer; siblings: PathLayer[]; parent: Matrix; world: Matrix }

/** 🔐️ Resolves a layer of the tree, refusing locked or hidden layers and ancestors. */
export function placed(layers: PathLayer[], id: string, parent: Matrix = [1, 0, 0, 1, 0, 0], blocked = false): Placed | null {
  for (const layer of layers) {
    const world = multiply(parent, drawingTransformToMatrix(layer.transform)), refused = blocked || layer.locked || !layer.visible;
    if (layer.id === id) {
      if (refused) throw new Error("Unlock and show the selected layers and their groups");
      return { layer, siblings: layers, parent, world };
    }
    const found = layer.kind === "group" ? placed(layer.children!, id, world, refused) : null;
    if (found) return found;
  }
  return null;
}

/** 🌳️ The selected layers in document order. */
export const ordered = (layers: readonly PathLayer[], ids: ReadonlySet<string>): PathLayer[] =>
  layers.flatMap(layer => [...(ids.has(layer.id) ? [layer] : []), ...(layer.kind === "group" ? ordered(layer.children!, ids) : [])]);

const moved = (segments: readonly PathGeometrySegment[], m: Matrix): PathGeometrySegment[] => {
  const point = ([x, y]: readonly number[]): [number, number] => [m[0] * x! + m[2] * y! + m[4], m[1] * x! + m[3] * y! + m[5]];
  return segments.map(segment => {
    if (segment.kind === "close") return segment;
    if (segment.kind === "arc") throw new Error("The twin does not transform arcs");
    return { ...segment, to: point(segment.to), ...("ctrl" in segment ? { ctrl: point(segment.ctrl) } : {}), ...("ctrl1" in segment ? { ctrl1: point(segment.ctrl1), ctrl2: point(segment.ctrl2) } : {}) } as PathGeometrySegment;
  });
};

/** 🧭️ Plans one path operation and the layers to select afterwards; `fresh` names each new layer. */
export function planPaths(source: readonly PathLayer[], ids: readonly string[], operation: "joinPaths" | "combinePaths" | "releaseCompound" | "cutPath", anchors: readonly { layer: string; index: number }[], fresh: () => string): { layers: PathLayer[]; selection: string[] } {
  const layers = structuredClone(source) as PathLayer[];
  const locate = (id: string): Placed => { const found = placed(layers, id); if (!found) throw new Error("drawing.selection.a-selected-layer-no-longer-exists"); return found; };
  const selection: string[] = [];
  const separate = (id: string, pieces: PathGeometrySegment[][]) => {
    const { layer, siblings } = locate(id);
    const extra = pieces.slice(1).map(segments => ({ ...structuredClone(layer), id: fresh(), segments }));
    siblings.splice(siblings.indexOf(layer) + 1, 0, ...extra);
    layer.segments = pieces[0]!;
    selection.push(id, ...extra.map(piece => piece.id));
  };
  if (operation === "joinPaths" || operation === "combinePaths") {
    const targets = ordered(layers, new Set(ids)).map(layer => locate(layer.id));
    if (!targets.length || operation === "combinePaths" && targets.length < 2) throw new Error("Select the paths to combine");
    const target = targets[0]!, into = inverse(target.world);
    if (!into) throw new Error("drawing.transform.the-target-layer-has-a-singular-transform");
    const paths = targets.map((item, index) => {
      if (!item.layer.segments?.length) throw new Error("Select paths or shapes");
      return index === 0 ? item.layer.segments : moved(item.layer.segments, multiply(into, item.world));
    });
    target.layer.segments = operation === "joinPaths" ? join(paths) : paths.flat();
    if (operation === "combinePaths") target.layer.attributes.fillRule = "evenodd";
    for (const item of targets.slice(1)) item.siblings.splice(item.siblings.indexOf(item.layer), 1);
    selection.push(target.layer.id);
  } else if (operation === "releaseCompound") {
    for (const layer of ordered(layers, new Set(ids)).reverse()) {
      if (layer.kind !== "path") throw new Error("Select compound paths to release");
      const pieces = contours(layer.segments!).filter(contour => contour.edges.length).map(contour => assemble([contour]));
      if (pieces.length > 1) separate(layer.id, pieces);
    }
    if (!selection.length) throw new Error("The selection has no compound path");
  } else {
    if (!anchors.length) throw new Error("Select anchors to cut at");
    for (const layer of ordered(layers, new Set(anchors.map(anchor => anchor.layer))).reverse()) {
      const { kept, extra } = cut(locate(layer.id).layer.segments!, anchors.filter(anchor => anchor.layer === layer.id).map(anchor => anchor.index));
      separate(layer.id, [kept, ...extra]);
    }
  }
  return { layers, selection };
}

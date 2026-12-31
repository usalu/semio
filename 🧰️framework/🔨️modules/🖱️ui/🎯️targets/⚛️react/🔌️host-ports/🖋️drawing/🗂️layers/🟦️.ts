/** 🗂️ Maps the source layers of a model to the target layers of its drawing. */
import type { IconRenderRequest } from "@semio-tech/ui-styling";

type IconRenderLayerMapping = NonNullable<NonNullable<IconRenderRequest["drawing"]>["layerMappings"]>[number];

/** 🔖️ `userData` key under which a loaded primitive carries its source layer name. */
export const ICON_SOURCE_LAYER = "semio.sourceLayer";
/** 🔖️ `userData` key under which a loaded primitive carries the index of its glTF node. */
export const ICON_SOURCE_NODE = "semio.sourceNode";
/** 🗃️ Marks the root of one loaded glTF instance, whose node indices are local to it. */
export const ICON_SOURCE_ROOT = "semio.sourceRoot";
/** 🪓️ Associates a generated cut surface with the source that removed it. */
export const ICON_CUTTER_SOURCE = "semioIconCutterSource";

/** 🎯️ One target layer with the style its mappings give it. */
export interface TargetLayer {
  readonly name: string;
  color?: string;
  width?: number;
}

/** 📍️ Where one source layer is drawn; `undefined` when it is switched off. */
export interface SourcePlacement {
  readonly target: number;
  readonly fillColor?: string;
  readonly opacity: number;
}

/** 🧭️ Targets in order of first appearance and the placement of every source. */
export class LayerTable {
  private readonly lineScale: number;
  readonly targets: TargetLayer[] = [];
  private readonly placements = new Map<string, SourcePlacement | undefined>();
  private readonly mappings: ReadonlyMap<string, IconRenderLayerMapping>;

  constructor(sources: Iterable<string>, mappings: readonly IconRenderLayerMapping[] = [], lineScale = 1) {
    this.lineScale = lineScale;
    this.mappings = new Map(mappings.map((mapping) => [mapping.source, mapping]));
    for (const source of sources) this.place(source);
  }

  /** 🔎️ The placement of a source layer. */
  place(source: string): SourcePlacement | undefined {
    if (this.placements.has(source)) return this.placements.get(source);
    const mapping = this.mappings.get(source);
    let placement: SourcePlacement | undefined;
    if (mapping?.visible !== false) {
      const name = mapping?.target ?? source;
      let target = this.targets.findIndex((layer) => layer.name === name);
      if (target < 0) target = this.targets.push({ name }) - 1;
      const layer = this.targets[target]!;
      layer.color ??= mapping?.color;
      if (mapping?.width !== undefined) layer.width ??= Number((mapping.width * this.lineScale).toFixed(6));
      placement = { target, fillColor: mapping?.fillColor, opacity: mapping?.opacity ?? 1 };
    }
    this.placements.set(source, placement);
    return placement;
  }

  /** 🫥️ Whether the drawing has only the unnamed layer and therefore no target groups. */
  unnamed(): boolean {
    return this.targets.every((layer) => layer.name === "");
  }
}

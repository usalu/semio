import type {SetArtboard} from "../../../🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🦠️mutation/🟦️.ts";
import type {SetShapeCoordinate} from "../../../🔀️transform/🧬️schema/🧬️mutations/🔷️set-shape-coordinate/🦠️mutation/🟦️.ts";
import type {ImportImageAsset} from "../../../🧱️structure/🧬️schema/🧬️mutations/📥️import-image-asset/🦠️mutation/🟦️.ts";
import type {RemoveImageAsset} from "../../../🧱️structure/🧬️schema/🧬️mutations/🗑️remove-image-asset/🦠️mutation/🟦️.ts";
import type {UpdateImage} from "../../../🎨️style/🧬️schema/🧬️mutations/🖼️update-image/🦠️mutation/🟦️.ts";
import type {SetGroupIsolation} from "../../../🎨️style/🧬️schema/🧬️mutations/🧩️set-group-isolation/🦠️mutation/🟦️.ts";
import type {SetLayerFillRule} from "../../../🎨️style/🧬️schema/🧬️mutations/🌀️set-layer-fill-rule/🦠️mutation/🟦️.ts";
/** 🧩️ Drawing direct-mutation discriminated union — mirrors the Rust `DrawingMutation` dispatch enum
 * (sibling `🦀️.rs`, `#[serde(tag = "mutation", rename_all = "camelCase")]`), same
 * declaration order and camelCase discriminant per variant. Same shape as the jack reference
 * (`✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts`).
 *
 * Six verbs import their payload from an existing `<verb>/🦠️mutation/🟦️.ts` leaf. The
 * other eight (`renameLayer`, `updateLayerTransform`, `replaceLayerFill`, `replaceLayerStroke`,
 * `setLayerBooleanOperation`, `updateLayerTraceParams`, `createLayer`, `deleteLayer`) have no TS
 * mutation leaf on disk yet — `📓️ts-mirrors-drawing.md` found the repo's own
 * `policyMutationTsMirrorBreaches` gate (`📜️script.ts`) treats an absent leaf as "low" priority,
 * non-blocking advisory, so none were scaffolded — their payload shapes are inlined here instead,
 * each annotated with its Rust source. */
import type { SetLayerVisible } from "../../../🏷️metadata/🧬️schema/🧬️mutations/👁️set-layer-visible/🦠️mutation/🟦️.ts";
import type { SetLayerLocked } from "../../../🏷️metadata/🧬️schema/🧬️mutations/🔒️set-layer-locked/🦠️mutation/🟦️.ts";
import type { SetLayerOpacity } from "../../../🎨️style/🧬️schema/🧬️mutations/🌫️set-layer-opacity/🦠️mutation/🟦️.ts";
import type { SetLayerBlendMode } from "../../../🎨️style/🧬️schema/🧬️mutations/🌓️set-layer-blend-mode/🦠️mutation/🟦️.ts";
import type { DuplicateLayer } from "../../../🧱️structure/🧬️schema/🧬️mutations/📋️duplicate-layer/🦠️mutation/🟦️.ts";
import type { ReorderLayer } from "../../../🧱️structure/🧬️schema/🧬️mutations/🔃reorder-layer/🦠️mutation/🟦️.ts";
import type { DrawingLayerNode } from "../🟦️.ts";
import type { UpdatePathGeometry } from "../../../🔀️transform/🧬️schema/🧬️mutations/✏️update-path-geometry/🦠️mutation/🟦️.ts";
import type { UpdateText } from "../../../🎨️style/🧬️schema/🧬️mutations/📝️update-text/🦠️mutation/🟦️.ts";
import type { DragLayers } from "../../../🔀️transform/🧬️schema/🧬️mutations/✋️drag-layers/🦠️mutation/🟦️.ts";
import type { RotateLayers } from "../../../🔀️transform/🧬️schema/🧬️mutations/🧭️rotate-layers/🦠️mutation/🟦️.ts";
import type { ScaleLayers } from "../../../🔀️transform/🧬️schema/🧬️mutations/📐️scale-layers/🦠️mutation/🟦️.ts";
import type { DragPathPoints } from "../../../🔀️transform/🧬️schema/🧬️mutations/📍️drag-path-points/🦠️mutation/🟦️.ts";

/** ✏️ Mirrors Rust `RenameLayer` (`✏️rename-layer/🦠️mutation/🦀️.rs`). */
export interface RenameLayer {
  layerId: string;
  newName: string;
}

/** 🔄️ Mirrors Rust `DrawingTransform` (`🗿️artifacts/🖍️drawing/🦀️.rs`). */
export interface DrawingTransform {
  x: number;
  y: number;
  scaleX: number;
  scaleY: number;
  shear: number;
  rotation: number;
}

/** 🔄️ Mirrors Rust `UpdateLayerTransform` (`🔄️update-layer/🦠️mutation/🦀️.rs`). */
export interface UpdateLayerTransform {
  layerId: string;
  transform: DrawingTransform;
}

/** 🎨️ Mirrors Rust `GradientStop` (`🗿️artifacts/🖍️drawing/🦀️.rs`). */
export interface GradientStop {
  offset: number;
  color: [number, number, number, number];
}

/** 🎨️ Mirrors Rust `FillStyle` (`🗿️artifacts/🖍️drawing/🦀️.rs`), tagged on `kind`. */
export type FillStyle =
  | { kind: "solid"; color: [number, number, number, number] }
  | { kind: "linearGradient"; x1: number; y1: number; x2: number; y2: number; stops: GradientStop[] }
  | { kind: "radialGradient"; cx: number; cy: number; r: number; stops: GradientStop[] }
  | { kind: "conicGradient"; cx: number; cy: number; angle: number; stops: GradientStop[] }
  | { kind: "pattern"; asset: string; width: number; height: number; transform: [number, number, number, number, number, number]; opacity?: number };

/** 🔁 Mirrors Rust `ReplaceLayerFill` (`🎨️replace-layer-fill/🦠️mutation/🦀️.rs`). */
export interface ReplaceLayerFill {
  layerId: string;
  fill?: FillStyle;
}

/** ✏️ Mirrors Rust `StrokeStyle` (`🗿️artifacts/🖍️drawing/🦀️.rs`). */
export interface StrokeStyle {
  color: [number, number, number, number];
  width: number;
  cap: import("../🖊️stroke/🟦️.ts").StrokeCap;
  join: import("../🖊️stroke/🟦️.ts").StrokeJoin;
  dash?: number[];
  miterLimit?: number;
  dashOffset?: number;
  align?: import("../🖊️stroke/🟦️.ts").StrokeAlignment;
  startArrow?: import("../🖊️stroke/🟦️.ts").StrokeArrowhead;
  endArrow?: import("../🖊️stroke/🟦️.ts").StrokeArrowhead;
  paint?: import("../🟦️.ts").DrawingFill;
}

/** ♻️ Mirrors Rust `ReplaceLayerStroke` (`🖊️replace-layer-stroke/🦠️mutation/🦀️.rs`). */
export interface ReplaceLayerStroke {
  layerId: string;
  stroke?: StrokeStyle;
}

/** ✨️ Mirrors Rust `ReplaceLayerCompositing` (`✨️replace-layer-compositing/🦠️mutation/🦀️.rs`). */
export interface ReplaceLayerCompositing {
  layerId: string;
  compositing?: import("../✨️compositing/🟦️.ts").DrawingCompositing;
}

/** 🧵️ Mirrors Rust `ReplaceTextPath` (`🧵️replace-text-path/🦠️mutation/🦀️.rs`). */
export interface ReplaceTextPath {
  layerId: string;
  path?: import("../📝️text/🧵️path/🟦️.ts").DrawingTextPath;
}

/** 🔀 Mirrors Rust `SetLayerBooleanOperation` (`🔀set-layer-boolean/🦠️mutation/🦀️.rs`). */
export interface SetLayerBooleanOperation {
  layerId: string;
  booleanOperation: string;
}

/** 🔧 Mirrors Rust `DrawingTraceParams` (`🗿️artifacts/🖍️drawing/🦀️.rs`). */
export interface DrawingTraceParams {
  threshold: number;
  simplifyEpsilon: number;
}

/** 🔧 Mirrors Rust `UpdateLayerTraceParams` (`🔍️update-layer/🦠️mutation/🦀️.rs`). */
export interface UpdateLayerTraceParams {
  layerId: string;
  params: DrawingTraceParams;
}

/** 🌱 Mirrors Rust `CreateLayer` (`➕️create-layer/🦠️mutation/🦀️.rs`). */
export interface CreateLayer {
  parentId?: string;
  index?: number;
  layer: DrawingLayerNode;
}

/** 🗑️ Mirrors Rust `DeleteLayer` (`🗑️delete-layer/🦠️mutation/🦀️.rs`). */
export interface DeleteLayer {
  layerId: string;
}

/** 🧩️ One arm per `DrawingMutation` variant, same declaration order as the Rust enum. */
export type DrawingMutation =
  | ({mutation:"setArtboard"}&SetArtboard)
  | ({ mutation: "setLayerVisible" } & SetLayerVisible)
  | ({ mutation: "setLayerLocked" } & SetLayerLocked)
  | ({ mutation: "setLayerOpacity" } & SetLayerOpacity)
  | ({ mutation: "setLayerBlendMode" } & SetLayerBlendMode)
  | ({ mutation: "renameLayer" } & RenameLayer)
  | ({ mutation: "updateLayerTransform" } & UpdateLayerTransform)
  | ({ mutation: "replaceLayerFill" } & ReplaceLayerFill)
  | ({ mutation: "replaceLayerStroke" } & ReplaceLayerStroke)
  | ({ mutation: "replaceLayerCompositing" } & ReplaceLayerCompositing)
  | ({ mutation: "replaceTextPath" } & ReplaceTextPath)
  | ({ mutation: "setLayerBooleanOperation" } & SetLayerBooleanOperation)
  | ({ mutation: "updateLayerTraceParams" } & UpdateLayerTraceParams)
  | ({ mutation: "createLayer" } & CreateLayer)
  | ({ mutation: "duplicateLayer" } & DuplicateLayer)
  | ({ mutation: "deleteLayer" } & DeleteLayer)
  | ({ mutation: "reorderLayer" } & ReorderLayer)
  | ({ mutation: "updatePathGeometry" } & UpdatePathGeometry)
  | ({ mutation: "updateText" } & UpdateText)
  | ({mutation:"updateImage"}&UpdateImage)
  | ({mutation:"setShapeCoordinate"}&SetShapeCoordinate)
  | ({ mutation: "setLayerFillRule" } & SetLayerFillRule)
  | ({ mutation: "setGroupIsolation" } & SetGroupIsolation)
  | ({ mutation: "dragLayers" } & DragLayers)
  | ({ mutation: "rotateLayers" } & RotateLayers)
  | ({ mutation: "scaleLayers" } & ScaleLayers)
  | ({ mutation: "dragPathPoints" } & DragPathPoints)
  | ({mutation:"importImageAsset"}&ImportImageAsset)
  | ({mutation:"removeImageAsset"}&RemoveImageAsset);

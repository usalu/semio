/** 🧬️ The schema of resize, free transform and canvas placement (`🔣️.json`). */
export type ResampleFilterV1 = "nearest" | "bilinear" | "bicubic" | "lanczos3";
export type SampleKindV1 = "pixels" | "mask";
export type AnchorV1 = "topLeft" | "top" | "topRight" | "left" | "center" | "right" | "bottomLeft" | "bottom" | "bottomRight";
export type ResampleRect = Readonly<{ x: number; y: number; width: number; height: number }>;
export type MatrixV1 = readonly [number, number, number, number, number, number];
export type TransformControlsV1 = Readonly<{
  pivotX: number; pivotY: number; translateX: number; translateY: number;
  scaleX: number; scaleY: number; rotationDegrees: number; skewXDegrees: number; skewYDegrees: number;
  flipHorizontal: boolean; flipVertical: boolean; constrainProportions: boolean;
}>;
export type ResampleRequestV1 =
  | Readonly<{ operation: "resize"; width: number; height: number; filter: ResampleFilterV1 }>
  | Readonly<{ operation: "transform"; matrix: MatrixV1; filter: ResampleFilterV1 }>
  | Readonly<{ operation: "canvas"; width: number; height: number; anchor: AnchorV1 }>;
export type ResampleProgress = Readonly<{ completed: number; total: number; done: boolean }>;
export type ResampleErrorCode = "extent" | "matrix" | "window" | "samples" | "cancelled";
export const MAXIMUM_SIDE = 16_384;
export const MAXIMUM_PIXELS = 67_108_864;
export const MAXIMUM_RESIZE_REDUCTION = 64;
export const MAXIMUM_TRANSFORM_FOOTPRINT = 16;

/** 🧬️ The schema of an export size request and its refusals (`🔣️.json`). */
export const MAXIMUM_PERCENT = 1600;

export interface ScaleRequestV1 {
  percent?: number;
  width?: number;
  height?: number;
  pixelated?: boolean;
}

export type ScaleErrorCode = "raster.export.scale-invalid" | "raster.export.scale-too-large" | "raster.export.scale-too-small";

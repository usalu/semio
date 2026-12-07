/** 🎭️ Options for the app's paint target. */
export interface RasterPaintTargetOptions {
  paintTarget: "pixels" | "mask";
  maskValue: number;
}

export const RASTER_PLAY_TARGET_OPTIONS_GROUP_ID = "raster-tool-options-target" as const;

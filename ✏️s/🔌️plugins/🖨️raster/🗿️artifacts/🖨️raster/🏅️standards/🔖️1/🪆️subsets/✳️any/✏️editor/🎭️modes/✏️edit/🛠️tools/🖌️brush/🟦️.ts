/** 🖌️ Brush and Eraser settings in the app tool picker. */
export interface RasterBrushOptions {
  size: number;
  opacity: number;
  hardness: number;
  color: string;
}

export const RASTER_PLAY_BRUSH_OPTIONS_GROUP_ID = "raster-tool-options-brush" as const;

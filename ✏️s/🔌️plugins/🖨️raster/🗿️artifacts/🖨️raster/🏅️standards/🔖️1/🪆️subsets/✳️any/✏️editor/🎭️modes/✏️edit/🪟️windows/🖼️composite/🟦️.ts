/** 🖼️ The Composite view receives the effective input tool and shared paint settings,
 * together with its own pixel selection merge preference. */
export interface RasterCompositeViewModel {
  windowKindId: "raster-composite";
  bodyKey: "raster.play.composite";
  surfaceId: "raster.play.composite";
  viewMode: "composite";
  activeUtilityId: string;
  selectionMerge: "replace" | "add" | "subtract" | "intersect";
  brushSize: number;
  brushOpacity: number;
  brushColor: string;
  brushHardness: number;
  readonly paintTarget:"pixels"|"mask";
  readonly maskValue:number;
  readonly fillTolerance:number;
}

export const RASTER_PLAY_WINDOW_COMPOSITE = "raster-composite" as const;
export const RASTER_PLAY_BODY_COMPOSITE = "raster.play.composite" as const;
export const RASTER_PLAY_SURFACE_COMPOSITE = "raster.play.composite" as const;

import { parseViewport2d, type Viewport2d } from "@semio-tech/framework/ui/viewport/2d/schema";

export const DRAWING_FIT_SCOPES = ["scene","artboard","drawing","selection"] as const;
export type DrawingFitScope = typeof DRAWING_FIT_SCOPES[number];

/** 🎚️ Persisted navigation for one exact Drawing Canvas window. */
export interface DrawingCanvasWindowConfig {
  viewport: Viewport2d;
  framed: boolean;
  gridVisible: boolean;
  gridSpacing: number;
  rulersVisible: boolean;
  fitScope: DrawingFitScope;
  fitSequence: number;
  snapToObjects: boolean;
  snapToGrid: boolean;
  cornerRadius: number;
  polygonSides: number;
  starPoints: number;
  starInnerRatio: number;
  arcSweep: number;
  spiralTurns: number;
  brushSize: number;
  brushSmoothing: number;
  brushThinning: number;
  brushThinningRestore: number;
  eraserSize: number;
  keepToolActive: boolean;
}

/** 🧬️ Drawing Canvas window configuration set-fields mutation. */
export type DrawingCanvasWindowConfigMutation = { kind: "set"; viewport: Viewport2d; framed: boolean; gridVisible: boolean; gridSpacing: number; rulersVisible: boolean; fitScope: DrawingFitScope; fitSequence: number; snapToObjects: boolean; snapToGrid: boolean; cornerRadius: number; polygonSides: number; starPoints: number; starInnerRatio: number; arcSweep: number; spiralTurns: number; brushSize: number; brushSmoothing: number; brushThinning: number; brushThinningRestore: number; eraserSize: number; keepToolActive: boolean };

/** 🚪️ Parses one exact Drawing Canvas window configuration. */
export function parseDrawingCanvasWindowConfig(value: unknown): DrawingCanvasWindowConfig {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError("$ must be an object");
  const row = value as Record<string, unknown>;
  const keys = Object.keys(row);
  const flags = ["framed", "gridVisible", "rulersVisible", "snapToObjects", "snapToGrid", "keepToolActive"];
  const numbers = ["gridSpacing", "fitSequence", "cornerRadius", "polygonSides", "starPoints", "starInnerRatio", "arcSweep", "spiralTurns", "brushSize", "brushSmoothing", "brushThinning", "brushThinningRestore", "eraserSize"];
  if (keys.length !== 21 || keys.some(key => key !== "viewport" && key !== "fitScope" && !flags.includes(key) && !numbers.includes(key)) || flags.some(key => typeof row[key] !== "boolean") || numbers.some(key => !Number.isFinite(row[key]))) throw new TypeError("$ must contain viewport, framed, snapToObjects, snapToGrid and the shape tool numbers");
  const gridSpacing = row.gridSpacing as number,fitSequence = row.fitSequence as number;
  if (!(gridSpacing >= 1 && gridSpacing <= 100000)) throw new TypeError("$.gridSpacing must lie in 1..100000");
  if (!DRAWING_FIT_SCOPES.includes(row.fitScope as DrawingFitScope)) throw new TypeError("$.fitScope is unknown");
  if (!Number.isSafeInteger(fitSequence) || fitSequence < 0) throw new TypeError("$.fitSequence must be a non-negative integer");
  return { gridVisible: row.gridVisible as boolean,gridSpacing,rulersVisible: row.rulersVisible as boolean,fitScope: row.fitScope as DrawingFitScope,fitSequence,viewport: parseViewport2d(row.viewport),framed: row.framed as boolean,snapToObjects: row.snapToObjects as boolean,snapToGrid: row.snapToGrid as boolean,cornerRadius: row.cornerRadius as number,polygonSides: row.polygonSides as number,starPoints: row.starPoints as number,starInnerRatio: row.starInnerRatio as number,arcSweep: row.arcSweep as number,spiralTurns: row.spiralTurns as number,brushSize: row.brushSize as number,brushSmoothing: row.brushSmoothing as number,brushThinning: row.brushThinning as number,brushThinningRestore: row.brushThinningRestore as number,eraserSize: row.eraserSize as number,keepToolActive: row.keepToolActive as boolean };
}

/** 🔁️ Applies one exact Drawing Canvas configuration mutation. */
export function applyDrawingCanvasWindowConfigMutation(_base: DrawingCanvasWindowConfig, mutation: DrawingCanvasWindowConfigMutation): DrawingCanvasWindowConfig {
  return parseDrawingCanvasWindowConfig({ viewport: mutation.viewport, framed: mutation.framed, gridVisible: mutation.gridVisible, gridSpacing: mutation.gridSpacing, rulersVisible: mutation.rulersVisible, fitScope: mutation.fitScope, fitSequence: mutation.fitSequence, snapToObjects: mutation.snapToObjects, snapToGrid: mutation.snapToGrid, cornerRadius: mutation.cornerRadius, polygonSides: mutation.polygonSides, starPoints: mutation.starPoints, starInnerRatio: mutation.starInnerRatio, arcSweep: mutation.arcSweep, spiralTurns: mutation.spiralTurns, brushSize: mutation.brushSize, brushSmoothing: mutation.brushSmoothing, brushThinning: mutation.brushThinning, brushThinningRestore: mutation.brushThinningRestore, eraserSize: mutation.eraserSize, keepToolActive: mutation.keepToolActive });
}

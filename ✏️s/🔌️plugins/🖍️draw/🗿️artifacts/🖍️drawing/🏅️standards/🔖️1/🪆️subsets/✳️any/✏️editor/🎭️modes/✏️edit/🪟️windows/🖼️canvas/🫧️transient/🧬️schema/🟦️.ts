/** 📏️ One mounted Canvas pane's CSS dimensions and display scale. */
export interface DrawingCanvasViewportMeasurement {
  readonly cssWidth: number;
  readonly cssHeight: number;
  readonly dpr: number;
}

/** 🫧️ Ephemeral interaction state for one exact Drawing Canvas window. */
export interface DrawingCanvasWindowTransient {
  engagementInput: string;
  tracePointerGeneration: number;
  tracePointerCompletedWork: number;
  tracePointerPendingWork: number;
  styleClipboard: string;
  textEdit: string;
  viewportMeasurement: DrawingCanvasViewportMeasurement | null;
  viewportSequence: number;
}

/** 🧬️ Whole-record Drawing Canvas window transient mutation. */
export type DrawingCanvasWindowTransientMutation = { kind: "snapshot"; transient: DrawingCanvasWindowTransient };

/** 🚪️ Parses one exact Drawing Canvas transient value. */
export function parseDrawingCanvasWindowTransient(value: unknown): DrawingCanvasWindowTransient {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError("$ must be an object");
  const row = value as Record<string, unknown>;
  const counters = ["tracePointerGeneration", "tracePointerCompletedWork", "tracePointerPendingWork", "viewportSequence"] as const;
  const keys = ["engagementInput", ...counters, "styleClipboard", "textEdit", "viewportMeasurement"] as const;
  if (Object.keys(row).length !== keys.length || keys.some((key) => !(key in row))) throw new TypeError("$ must contain the exact Drawing Canvas transient fields");
  if (typeof row.engagementInput !== "string") throw new TypeError("$.engagementInput must be a string");
  if (typeof row.styleClipboard !== "string") throw new TypeError("$.styleClipboard must be a string");
  if (typeof row.textEdit !== "string") throw new TypeError("$.textEdit must be a string");
  for (const key of counters) if (!Number.isSafeInteger(row[key]) || (row[key] as number) < 0) throw new TypeError(`$.${key} must be a non-negative safe integer`);
  if (row.viewportMeasurement !== null) checkViewportMeasurement(row.viewportMeasurement);
  return row as unknown as DrawingCanvasWindowTransient;
}

function checkViewportMeasurement(value: unknown): void {
  if (value === null || typeof value !== "object" || Array.isArray(value) || Object.keys(value).length !== 3) {
    throw new TypeError("$.viewportMeasurement must be an exact measurement");
  }
  const { cssWidth, cssHeight, dpr } = value as Record<string, unknown>;
  if (typeof cssWidth !== "number" || typeof cssHeight !== "number" || typeof dpr !== "number"
    || !(cssWidth > 0 && cssHeight > 0 && dpr > 0)
    || !Number.isFinite(cssWidth * dpr) || !Number.isFinite(cssHeight * dpr)) {
    throw new TypeError("$.viewportMeasurement must contain finite positive dimensions and display scale");
  }
}

/** 🔁️ Applies one exact Drawing Canvas transient mutation. */
export function applyDrawingCanvasWindowTransientMutation(_base: DrawingCanvasWindowTransient, mutation: DrawingCanvasWindowTransientMutation): DrawingCanvasWindowTransient {
  return parseDrawingCanvasWindowTransient(mutation.transient);
}

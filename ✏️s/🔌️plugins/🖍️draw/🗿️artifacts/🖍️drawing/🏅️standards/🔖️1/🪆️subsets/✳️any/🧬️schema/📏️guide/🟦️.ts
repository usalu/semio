/** 📏️ Authored ruler guides: document lines that layers snap to and that no export contains. */
import { binary64Value, type Binary64 } from "@semio-tech/framework/value/ieee754";

/** 🔢️ Most guides one drawing holds. */
export const DRAWING_GUIDE_LIMIT = 1_024;
/** 🌐️ Largest distance of a guide from the origin in document units. */
export const DRAWING_GUIDE_POSITION_MAXIMUM = 10_000_000;
/** 🆔️ Longest guide identity in bytes. */
export const DRAWING_GUIDE_ID_BYTES = 4_096;

export type DrawingGuideAxis = "x" | "y";
export interface DrawingGuide { axis: DrawingGuideAxis; position: Binary64; locked: boolean }
export type DrawingGuides = Readonly<Record<string, DrawingGuide>>;

/** ✅️ Whether the position is finite and within reach. */
export function drawingGuideValid(guide: DrawingGuide): boolean {
  const position = binary64Value(guide.position);
  return Number.isFinite(position) && Math.abs(position) <= DRAWING_GUIDE_POSITION_MAXIMUM;
}

/** ✅️ Whether `id` can name a guide. */
export function drawingGuideIdValid(id: string): boolean {
  const bytes = new TextEncoder().encode(id).length;
  return bytes > 0 && bytes <= DRAWING_GUIDE_ID_BYTES;
}

/** 🚪️ Reads one authored guide. */
export function parseDrawingGuide(value: unknown, at = "$"): DrawingGuide {
  const row = value as Record<string, unknown> | null;
  if (row === null || typeof row !== "object" || Object.keys(row).some(key => !["axis", "position", "locked"].includes(key))) throw new Error(`${at}: not a guide`);
  if (row["axis"] !== "x" && row["axis"] !== "y") throw new Error(`${at}.axis: expected x or y`);
  if (typeof row["locked"] !== "boolean") throw new Error(`${at}.locked: expected a boolean`);
  const guide: DrawingGuide = { axis: row["axis"], position: row["position"] as Binary64, locked: row["locked"] };
  if (!drawingGuideValid(guide)) throw new Error(`${at}.position: out of range`);
  return guide;
}

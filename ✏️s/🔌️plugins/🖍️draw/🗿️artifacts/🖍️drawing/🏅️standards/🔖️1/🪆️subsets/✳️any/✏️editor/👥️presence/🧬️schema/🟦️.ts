import { parseViewport2d, type Viewport2d } from "@semio-tech/framework/ui/viewport/2d/schema";

/** 👥️ Shareable live Drawing presence. */
export interface DrawingPresence {
  engagementInput: string;
  camera: Viewport2d;
  outline: number[];
  breaks: number[];
  transform: number[];
}

/** 📏️ Parses a bounded list of finite coordinates. */
function coordinates(value: unknown, path: string, limit: number): number[] {
  if (!Array.isArray(value) || value.length > limit || !value.every((entry) => typeof entry === "number" && Number.isFinite(entry))) throw new TypeError(`${path} must be at most ${limit} finite numbers`);
  return value as number[];
}

/** 🚪️ Parses one exact Drawing presence value. */
export function parseDrawingPresence(value: unknown): DrawingPresence {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError("$ must be an object");
  const row = value as Record<string, unknown>;
  const keys = Object.keys(row);
  const fields = ["engagementInput", "camera", "outline", "breaks", "transform"];
  if (keys.length !== fields.length || !fields.every((field) => keys.includes(field))) throw new TypeError(`$ must contain only ${fields.join(", ")}`);
  if (typeof row.engagementInput !== "string") throw new TypeError("$.engagementInput must be a string");
  return { engagementInput: row.engagementInput, camera: parseViewport2d(row.camera), outline: coordinates(row.outline, "$.outline", 512), breaks: coordinates(row.breaks, "$.breaks", 31), transform: coordinates(row.transform, "$.transform", 6) };
}

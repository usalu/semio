/** 💡️ Semio image inference schema — header-derived raster geometry. */

export interface SemioImageDimensions {
  width: number;
  height: number;
  bitDepth: number;
  hasAlpha: boolean;
  pixelCount: number;
  frameCount: number;
}

export interface SemioImageInference {
  /** 📏️ @derived */
  dimensions: SemioImageDimensions;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioSemioV1ImageInferenceGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioSemioV1ImageInferenceGuardReject = (at: string, why: string): never => {
  throw new stdioSemioV1ImageInferenceGuardRefusal(at, why);
};

type stdioSemioV1ImageInferenceGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioSemioV1ImageInferenceGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioSemioV1ImageInferenceGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioSemioV1ImageInferenceGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioSemioV1ImageInferenceGuardReject(at, "value is not an object");
export const stdioSemioV1ImageInferenceGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) stdioSemioV1ImageInferenceGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const stdioSemioV1ImageInferenceGuardArray = (value: unknown, at: string, bounds: stdioSemioV1ImageInferenceGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioSemioV1ImageInferenceGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioSemioV1ImageInferenceGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioSemioV1ImageInferenceGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioSemioV1ImageInferenceGuardString = (value: unknown, at: string, bounds: stdioSemioV1ImageInferenceGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioSemioV1ImageInferenceGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioSemioV1ImageInferenceGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioSemioV1ImageInferenceGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioSemioV1ImageInferenceGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioSemioV1ImageInferenceGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioSemioV1ImageInferenceGuardReject(at, "value is not a boolean"));
export const stdioSemioV1ImageInferenceGuardNumber = (value: unknown, at: string, bounds: stdioSemioV1ImageInferenceGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioSemioV1ImageInferenceGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioSemioV1ImageInferenceGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioSemioV1ImageInferenceGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioSemioV1ImageInferenceGuardInteger = (value: unknown, at: string, bounds: stdioSemioV1ImageInferenceGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioSemioV1ImageInferenceGuardNumber(value, at, bounds) : stdioSemioV1ImageInferenceGuardReject(at, "value is not an integer");
export const stdioSemioV1ImageInferenceGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioSemioV1ImageInferenceGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioSemioV1ImageInferenceGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioSemioV1ImageInferenceGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseSemioImageInference(value: unknown, at = "$"): SemioImageInference {
  const row = stdioSemioV1ImageInferenceGuardClosed(stdioSemioV1ImageInferenceGuardObject(value, at), at, ["dimensions"]);
  return {
    dimensions: parseSemioImageDimensions(row["dimensions"], `${at}.dimensions`),
  };
}

export function parseSemioImageDimensions(value: unknown, at = "$"): SemioImageDimensions {
  const row = stdioSemioV1ImageInferenceGuardClosed(stdioSemioV1ImageInferenceGuardObject(value, at), at, ["width", "height", "bitDepth", "hasAlpha", "pixelCount", "frameCount"]);
  return {
    width: stdioSemioV1ImageInferenceGuardInteger(row["width"], `${at}.width`, {"minimum": 0}),
    height: stdioSemioV1ImageInferenceGuardInteger(row["height"], `${at}.height`, {"minimum": 0}),
    bitDepth: stdioSemioV1ImageInferenceGuardInteger(row["bitDepth"], `${at}.bitDepth`, {"minimum": 0}),
    hasAlpha: stdioSemioV1ImageInferenceGuardBoolean(row["hasAlpha"], `${at}.hasAlpha`),
    pixelCount: stdioSemioV1ImageInferenceGuardInteger(row["pixelCount"], `${at}.pixelCount`, {"minimum": 0}),
    frameCount: stdioSemioV1ImageInferenceGuardInteger(row["frameCount"], `${at}.frameCount`, {"minimum": 0}),
  };
}

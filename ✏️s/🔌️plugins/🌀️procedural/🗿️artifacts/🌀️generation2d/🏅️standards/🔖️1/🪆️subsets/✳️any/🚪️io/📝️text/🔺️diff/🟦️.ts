/** 📝️ Text representation for `procedural.generation2d.diff`. */
export type Generation2dDiffText = string;

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class proceduralGeneration2dDiffTextGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const proceduralGeneration2dDiffTextGuardReject = (at: string, why: string): never => {
  throw new proceduralGeneration2dDiffTextGuardRefusal(at, why);
};

type proceduralGeneration2dDiffTextGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type proceduralGeneration2dDiffTextGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type proceduralGeneration2dDiffTextGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const proceduralGeneration2dDiffTextGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : proceduralGeneration2dDiffTextGuardReject(at, "value is not an object");
export const proceduralGeneration2dDiffTextGuardArray = (value: unknown, at: string, bounds: proceduralGeneration2dDiffTextGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return proceduralGeneration2dDiffTextGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) proceduralGeneration2dDiffTextGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) proceduralGeneration2dDiffTextGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const proceduralGeneration2dDiffTextGuardString = (value: unknown, at: string, bounds: proceduralGeneration2dDiffTextGuardTextBounds = {}): string => {
  if (typeof value !== "string") return proceduralGeneration2dDiffTextGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) proceduralGeneration2dDiffTextGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) proceduralGeneration2dDiffTextGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) proceduralGeneration2dDiffTextGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const proceduralGeneration2dDiffTextGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : proceduralGeneration2dDiffTextGuardReject(at, "value is not a boolean"));
export const proceduralGeneration2dDiffTextGuardNumber = (value: unknown, at: string, bounds: proceduralGeneration2dDiffTextGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return proceduralGeneration2dDiffTextGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) proceduralGeneration2dDiffTextGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) proceduralGeneration2dDiffTextGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const proceduralGeneration2dDiffTextGuardInteger = (value: unknown, at: string, bounds: proceduralGeneration2dDiffTextGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? proceduralGeneration2dDiffTextGuardNumber(value, at, bounds) : proceduralGeneration2dDiffTextGuardReject(at, "value is not an integer");
export const proceduralGeneration2dDiffTextGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : proceduralGeneration2dDiffTextGuardReject(at, `value is not one of ${members.join(", ")}`);
export const proceduralGeneration2dDiffTextGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : proceduralGeneration2dDiffTextGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseGeneration2dDiffText(value: unknown, at = "$"): Generation2dDiffText {
  return proceduralGeneration2dDiffTextGuardString(value, `${at}`);
}

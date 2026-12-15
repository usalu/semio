/** 📝️ Text representation for `procedural.generation2d.mutations`. */
export type Generation2dMutationsText = string;

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class proceduralGeneration2dMutationsTextGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const proceduralGeneration2dMutationsTextGuardReject = (at: string, why: string): never => {
  throw new proceduralGeneration2dMutationsTextGuardRefusal(at, why);
};

type proceduralGeneration2dMutationsTextGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type proceduralGeneration2dMutationsTextGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type proceduralGeneration2dMutationsTextGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const proceduralGeneration2dMutationsTextGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : proceduralGeneration2dMutationsTextGuardReject(at, "value is not an object");
export const proceduralGeneration2dMutationsTextGuardArray = (value: unknown, at: string, bounds: proceduralGeneration2dMutationsTextGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return proceduralGeneration2dMutationsTextGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) proceduralGeneration2dMutationsTextGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) proceduralGeneration2dMutationsTextGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const proceduralGeneration2dMutationsTextGuardString = (value: unknown, at: string, bounds: proceduralGeneration2dMutationsTextGuardTextBounds = {}): string => {
  if (typeof value !== "string") return proceduralGeneration2dMutationsTextGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) proceduralGeneration2dMutationsTextGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) proceduralGeneration2dMutationsTextGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) proceduralGeneration2dMutationsTextGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const proceduralGeneration2dMutationsTextGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : proceduralGeneration2dMutationsTextGuardReject(at, "value is not a boolean"));
export const proceduralGeneration2dMutationsTextGuardNumber = (value: unknown, at: string, bounds: proceduralGeneration2dMutationsTextGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return proceduralGeneration2dMutationsTextGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) proceduralGeneration2dMutationsTextGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) proceduralGeneration2dMutationsTextGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const proceduralGeneration2dMutationsTextGuardInteger = (value: unknown, at: string, bounds: proceduralGeneration2dMutationsTextGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? proceduralGeneration2dMutationsTextGuardNumber(value, at, bounds) : proceduralGeneration2dMutationsTextGuardReject(at, "value is not an integer");
export const proceduralGeneration2dMutationsTextGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : proceduralGeneration2dMutationsTextGuardReject(at, `value is not one of ${members.join(", ")}`);
export const proceduralGeneration2dMutationsTextGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : proceduralGeneration2dMutationsTextGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseGeneration2dMutationsText(value: unknown, at = "$"): Generation2dMutationsText {
  return proceduralGeneration2dMutationsTextGuardString(value, `${at}`);
}

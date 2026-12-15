/** 📝️ Text representation for `s.stdio.ifc.inference`. */
export type IfcInferenceText = string;

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioIfc4AnyInferenceTextGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioIfc4AnyInferenceTextGuardReject = (at: string, why: string): never => {
  throw new stdioIfc4AnyInferenceTextGuardRefusal(at, why);
};

type stdioIfc4AnyInferenceTextGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioIfc4AnyInferenceTextGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioIfc4AnyInferenceTextGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioIfc4AnyInferenceTextGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioIfc4AnyInferenceTextGuardReject(at, "value is not an object");
export const stdioIfc4AnyInferenceTextGuardArray = (value: unknown, at: string, bounds: stdioIfc4AnyInferenceTextGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioIfc4AnyInferenceTextGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioIfc4AnyInferenceTextGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioIfc4AnyInferenceTextGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioIfc4AnyInferenceTextGuardString = (value: unknown, at: string, bounds: stdioIfc4AnyInferenceTextGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioIfc4AnyInferenceTextGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioIfc4AnyInferenceTextGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioIfc4AnyInferenceTextGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioIfc4AnyInferenceTextGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioIfc4AnyInferenceTextGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioIfc4AnyInferenceTextGuardReject(at, "value is not a boolean"));
export const stdioIfc4AnyInferenceTextGuardNumber = (value: unknown, at: string, bounds: stdioIfc4AnyInferenceTextGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioIfc4AnyInferenceTextGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioIfc4AnyInferenceTextGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioIfc4AnyInferenceTextGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioIfc4AnyInferenceTextGuardInteger = (value: unknown, at: string, bounds: stdioIfc4AnyInferenceTextGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioIfc4AnyInferenceTextGuardNumber(value, at, bounds) : stdioIfc4AnyInferenceTextGuardReject(at, "value is not an integer");
export const stdioIfc4AnyInferenceTextGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioIfc4AnyInferenceTextGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioIfc4AnyInferenceTextGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioIfc4AnyInferenceTextGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseIfcInferenceText(value: unknown, at = "$"): IfcInferenceText {
  return stdioIfc4AnyInferenceTextGuardString(value, `${at}`);
}

/** 📝️ Text representation for `demonstrator.playground.inference`. */
export type PlaygroundInferenceText = string;

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class demonstratorPlaygroundInferenceTextGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const demonstratorPlaygroundInferenceTextGuardReject = (at: string, why: string): never => {
  throw new demonstratorPlaygroundInferenceTextGuardRefusal(at, why);
};

type demonstratorPlaygroundInferenceTextGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type demonstratorPlaygroundInferenceTextGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type demonstratorPlaygroundInferenceTextGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const demonstratorPlaygroundInferenceTextGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : demonstratorPlaygroundInferenceTextGuardReject(at, "value is not an object");
export const demonstratorPlaygroundInferenceTextGuardArray = (value: unknown, at: string, bounds: demonstratorPlaygroundInferenceTextGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return demonstratorPlaygroundInferenceTextGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) demonstratorPlaygroundInferenceTextGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) demonstratorPlaygroundInferenceTextGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const demonstratorPlaygroundInferenceTextGuardString = (value: unknown, at: string, bounds: demonstratorPlaygroundInferenceTextGuardTextBounds = {}): string => {
  if (typeof value !== "string") return demonstratorPlaygroundInferenceTextGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) demonstratorPlaygroundInferenceTextGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) demonstratorPlaygroundInferenceTextGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) demonstratorPlaygroundInferenceTextGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const demonstratorPlaygroundInferenceTextGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : demonstratorPlaygroundInferenceTextGuardReject(at, "value is not a boolean"));
export const demonstratorPlaygroundInferenceTextGuardNumber = (value: unknown, at: string, bounds: demonstratorPlaygroundInferenceTextGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return demonstratorPlaygroundInferenceTextGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) demonstratorPlaygroundInferenceTextGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) demonstratorPlaygroundInferenceTextGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const demonstratorPlaygroundInferenceTextGuardInteger = (value: unknown, at: string, bounds: demonstratorPlaygroundInferenceTextGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? demonstratorPlaygroundInferenceTextGuardNumber(value, at, bounds) : demonstratorPlaygroundInferenceTextGuardReject(at, "value is not an integer");
export const demonstratorPlaygroundInferenceTextGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : demonstratorPlaygroundInferenceTextGuardReject(at, `value is not one of ${members.join(", ")}`);
export const demonstratorPlaygroundInferenceTextGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : demonstratorPlaygroundInferenceTextGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parsePlaygroundInferenceText(value: unknown, at = "$"): PlaygroundInferenceText {
  return demonstratorPlaygroundInferenceTextGuardString(value, at);
}

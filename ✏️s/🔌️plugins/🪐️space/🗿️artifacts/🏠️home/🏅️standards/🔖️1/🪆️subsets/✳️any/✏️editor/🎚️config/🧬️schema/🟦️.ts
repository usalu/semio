/** 🧬️ HomeConfig */
export interface HomeConfig {
  /** ➖️ @state config */
  retiredLocalStudioIds: string[];
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class spaceHomeConfigGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const spaceHomeConfigGuardReject = (at: string, why: string): never => {
  throw new spaceHomeConfigGuardRefusal(at, why);
};

type spaceHomeConfigGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type spaceHomeConfigGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type spaceHomeConfigGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const spaceHomeConfigGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : spaceHomeConfigGuardReject(at, "value is not an object");
export const spaceHomeConfigGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) spaceHomeConfigGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const spaceHomeConfigGuardArray = (value: unknown, at: string, bounds: spaceHomeConfigGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return spaceHomeConfigGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) spaceHomeConfigGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) spaceHomeConfigGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const spaceHomeConfigGuardString = (value: unknown, at: string, bounds: spaceHomeConfigGuardTextBounds = {}): string => {
  if (typeof value !== "string") return spaceHomeConfigGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) spaceHomeConfigGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) spaceHomeConfigGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) spaceHomeConfigGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const spaceHomeConfigGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : spaceHomeConfigGuardReject(at, "value is not a boolean"));
export const spaceHomeConfigGuardNumber = (value: unknown, at: string, bounds: spaceHomeConfigGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return spaceHomeConfigGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) spaceHomeConfigGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) spaceHomeConfigGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const spaceHomeConfigGuardInteger = (value: unknown, at: string, bounds: spaceHomeConfigGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? spaceHomeConfigGuardNumber(value, at, bounds) : spaceHomeConfigGuardReject(at, "value is not an integer");
export const spaceHomeConfigGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : spaceHomeConfigGuardReject(at, `value is not one of ${members.join(", ")}`);
export const spaceHomeConfigGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : spaceHomeConfigGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseHomeConfig(value: unknown, at = "$"): HomeConfig {
  const row = spaceHomeConfigGuardClosed(spaceHomeConfigGuardObject(value, at), at, ["retiredLocalStudioIds"]);
  return {
    retiredLocalStudioIds: row["retiredLocalStudioIds"] === undefined ? [] : spaceHomeConfigGuardArray(row["retiredLocalStudioIds"], `${at}.retiredLocalStudioIds`, {"maxItems": 256}).map((item, index) => spaceHomeConfigGuardString(item, `${at}.retiredLocalStudioIds[${index}]`, {"minLength": 1})),
  };
}

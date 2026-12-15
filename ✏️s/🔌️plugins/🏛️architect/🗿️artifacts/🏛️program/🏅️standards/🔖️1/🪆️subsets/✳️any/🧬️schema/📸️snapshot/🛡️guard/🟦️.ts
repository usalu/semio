/** 🛡️ Program snapshot: the instance guards every `parse<Export>` rejects with. */

/** 🛑️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class architectProgramSnapshotGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const architectProgramSnapshotGuardReject = (at: string, why: string): never => {
  throw new architectProgramSnapshotGuardRefusal(at, why);
};

type architectProgramSnapshotGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type architectProgramSnapshotGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number; readonly exclusiveMinimum?: number; readonly exclusiveMaximum?: number };
type architectProgramSnapshotGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const architectProgramSnapshotGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : architectProgramSnapshotGuardReject(at, "value is not an object");
export const architectProgramSnapshotGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) architectProgramSnapshotGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const architectProgramSnapshotGuardExactObject = (value: unknown, at: string, fields: readonly string[], required: readonly string[] = fields): Readonly<Record<string, unknown>> => {
  const row = architectProgramSnapshotGuardClosed(architectProgramSnapshotGuardObject(value, at), at, fields);
  for (const field of required) if (!Object.hasOwn(row, field)) architectProgramSnapshotGuardReject(`${at}.${field}`, "field is missing");
  return row;
};
export const architectProgramSnapshotGuardArray = (value: unknown, at: string, bounds: architectProgramSnapshotGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return architectProgramSnapshotGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) architectProgramSnapshotGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) architectProgramSnapshotGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const architectProgramSnapshotGuardString = (value: unknown, at: string, bounds: architectProgramSnapshotGuardTextBounds = {}): string => {
  if (typeof value !== "string") return architectProgramSnapshotGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) architectProgramSnapshotGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) architectProgramSnapshotGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) architectProgramSnapshotGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const architectProgramSnapshotGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : architectProgramSnapshotGuardReject(at, "value is not a boolean"));
export const architectProgramSnapshotGuardNumber = (value: unknown, at: string, bounds: architectProgramSnapshotGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return architectProgramSnapshotGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) architectProgramSnapshotGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) architectProgramSnapshotGuardReject(at, `number is above ${bounds.maximum}`);
  if (bounds.exclusiveMinimum !== undefined && value <= bounds.exclusiveMinimum) architectProgramSnapshotGuardReject(at, `number is not above ${bounds.exclusiveMinimum}`);
  if (bounds.exclusiveMaximum !== undefined && value >= bounds.exclusiveMaximum) architectProgramSnapshotGuardReject(at, `number is not below ${bounds.exclusiveMaximum}`);
  return value;
};
export const architectProgramSnapshotGuardInteger = (value: unknown, at: string, bounds: architectProgramSnapshotGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? architectProgramSnapshotGuardNumber(value, at, bounds) : architectProgramSnapshotGuardReject(at, "value is not an integer");
export const architectProgramSnapshotGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : architectProgramSnapshotGuardReject(at, `value is not one of ${members.join(", ")}`);
export const architectProgramSnapshotGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : architectProgramSnapshotGuardReject(at, `value is not ${String(expected)}`);

/** 🧬️ LowpolyPresence */
export interface LowpolyPresence {
  /** 🗺️ @state presence */
  worldCameraPosition: [number, number, number];
  /** 🌍️ @state presence */
  worldCameraTarget: [number, number, number];
  /** 🏔️ @state presence */
  worldCameraFov: number;
  /** 🎨️ @state presence */
  paintUtility: string;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class lowpolyLowpolyPresenceGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const lowpolyLowpolyPresenceGuardReject = (at: string, why: string): never => {
  throw new lowpolyLowpolyPresenceGuardRefusal(at, why);
};

type lowpolyLowpolyPresenceGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type lowpolyLowpolyPresenceGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type lowpolyLowpolyPresenceGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const lowpolyLowpolyPresenceGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : lowpolyLowpolyPresenceGuardReject(at, "value is not an object");
export const lowpolyLowpolyPresenceGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) lowpolyLowpolyPresenceGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const lowpolyLowpolyPresenceGuardArray = (value: unknown, at: string, bounds: lowpolyLowpolyPresenceGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return lowpolyLowpolyPresenceGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) lowpolyLowpolyPresenceGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) lowpolyLowpolyPresenceGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const lowpolyLowpolyPresenceGuardString = (value: unknown, at: string, bounds: lowpolyLowpolyPresenceGuardTextBounds = {}): string => {
  if (typeof value !== "string") return lowpolyLowpolyPresenceGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) lowpolyLowpolyPresenceGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) lowpolyLowpolyPresenceGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) lowpolyLowpolyPresenceGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const lowpolyLowpolyPresenceGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : lowpolyLowpolyPresenceGuardReject(at, "value is not a boolean"));
export const lowpolyLowpolyPresenceGuardNumber = (value: unknown, at: string, bounds: lowpolyLowpolyPresenceGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return lowpolyLowpolyPresenceGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) lowpolyLowpolyPresenceGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) lowpolyLowpolyPresenceGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const lowpolyLowpolyPresenceGuardInteger = (value: unknown, at: string, bounds: lowpolyLowpolyPresenceGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? lowpolyLowpolyPresenceGuardNumber(value, at, bounds) : lowpolyLowpolyPresenceGuardReject(at, "value is not an integer");
export const lowpolyLowpolyPresenceGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : lowpolyLowpolyPresenceGuardReject(at, `value is not one of ${members.join(", ")}`);
export const lowpolyLowpolyPresenceGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : lowpolyLowpolyPresenceGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseLowpolyPresence(value: unknown, at = "$"): LowpolyPresence {
  const row = lowpolyLowpolyPresenceGuardClosed(lowpolyLowpolyPresenceGuardObject(value, at), at, ["worldCameraPosition", "worldCameraTarget", "worldCameraFov", "paintUtility"]);
  return {
    worldCameraPosition: ((items0): [number, number, number] => [lowpolyLowpolyPresenceGuardNumber(items0[0], `${at}.worldCameraPosition[0]`), lowpolyLowpolyPresenceGuardNumber(items0[1], `${at}.worldCameraPosition[1]`), lowpolyLowpolyPresenceGuardNumber(items0[2], `${at}.worldCameraPosition[2]`)])(lowpolyLowpolyPresenceGuardArray(row["worldCameraPosition"], `${at}.worldCameraPosition`, {"minItems": 3, "maxItems": 3})),
    worldCameraTarget: ((items0): [number, number, number] => [lowpolyLowpolyPresenceGuardNumber(items0[0], `${at}.worldCameraTarget[0]`), lowpolyLowpolyPresenceGuardNumber(items0[1], `${at}.worldCameraTarget[1]`), lowpolyLowpolyPresenceGuardNumber(items0[2], `${at}.worldCameraTarget[2]`)])(lowpolyLowpolyPresenceGuardArray(row["worldCameraTarget"], `${at}.worldCameraTarget`, {"minItems": 3, "maxItems": 3})),
    worldCameraFov: lowpolyLowpolyPresenceGuardNumber(row["worldCameraFov"], `${at}.worldCameraFov`),
    paintUtility: lowpolyLowpolyPresenceGuardString(row["paintUtility"], `${at}.paintUtility`),
  };
}

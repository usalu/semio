/** 🧬️ LowpolyConfig */
export interface LowpolyConfig {
  /** 🟢️ @state config */
  activeObjectId: string;
  /** 🎨️ @state config */
  paintUtility: string;
  /** ⚡️ @state config */
  activePaintLayer: number;
  /** 🛠️ @state config */
  utilityParamsJson: string;
  /** 🌈️ @state config */
  paintColorR: number;
  /** 🖌️ @state config */
  paintColorG: number;
  /** 🖍️ @state config */
  paintColorB: number;
  /** 🪣️ @state config */
  paintColorA: number;
  /** 🗺️ @state config */
  worldCameraPosition: [number, number, number];
  /** 🌍️ @state config */
  worldCameraTarget: [number, number, number];
  /** 🏔️ @state config */
  worldCameraFov: number;
  /** 🤝️ @state config */
  engagementInput: string;
  /** 👁️ @state config */
  showEdges: boolean;
  /** 💡️ @state config */
  sunEnabled: boolean;
  /** ☀️ @state config */
  sunAzimuth: number;
  /** 🔦️ @state config */
  sunElevation: number;
  /** 🌞️ @state config */
  sunIntensity: number;
  /** 🕯️ @state config */
  sunColor: string;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class lowpolyLowpolyConfigGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const lowpolyLowpolyConfigGuardReject = (at: string, why: string): never => {
  throw new lowpolyLowpolyConfigGuardRefusal(at, why);
};

type lowpolyLowpolyConfigGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type lowpolyLowpolyConfigGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type lowpolyLowpolyConfigGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const lowpolyLowpolyConfigGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : lowpolyLowpolyConfigGuardReject(at, "value is not an object");
export const lowpolyLowpolyConfigGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) lowpolyLowpolyConfigGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const lowpolyLowpolyConfigGuardArray = (value: unknown, at: string, bounds: lowpolyLowpolyConfigGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return lowpolyLowpolyConfigGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) lowpolyLowpolyConfigGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) lowpolyLowpolyConfigGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const lowpolyLowpolyConfigGuardString = (value: unknown, at: string, bounds: lowpolyLowpolyConfigGuardTextBounds = {}): string => {
  if (typeof value !== "string") return lowpolyLowpolyConfigGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) lowpolyLowpolyConfigGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) lowpolyLowpolyConfigGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) lowpolyLowpolyConfigGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const lowpolyLowpolyConfigGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : lowpolyLowpolyConfigGuardReject(at, "value is not a boolean"));
export const lowpolyLowpolyConfigGuardNumber = (value: unknown, at: string, bounds: lowpolyLowpolyConfigGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return lowpolyLowpolyConfigGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) lowpolyLowpolyConfigGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) lowpolyLowpolyConfigGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const lowpolyLowpolyConfigGuardInteger = (value: unknown, at: string, bounds: lowpolyLowpolyConfigGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? lowpolyLowpolyConfigGuardNumber(value, at, bounds) : lowpolyLowpolyConfigGuardReject(at, "value is not an integer");
export const lowpolyLowpolyConfigGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : lowpolyLowpolyConfigGuardReject(at, `value is not one of ${members.join(", ")}`);
export const lowpolyLowpolyConfigGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : lowpolyLowpolyConfigGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseLowpolyConfig(value: unknown, at = "$"): LowpolyConfig {
  const row = lowpolyLowpolyConfigGuardClosed(lowpolyLowpolyConfigGuardObject(value, at), at, ["activeObjectId", "paintUtility", "activePaintLayer", "utilityParamsJson", "paintColorR", "paintColorG", "paintColorB", "paintColorA", "worldCameraPosition", "worldCameraTarget", "worldCameraFov", "engagementInput", "showEdges", "sunEnabled", "sunAzimuth", "sunElevation", "sunIntensity", "sunColor"]);
  return {
    activeObjectId: lowpolyLowpolyConfigGuardString(row["activeObjectId"], `${at}.activeObjectId`),
    paintUtility: lowpolyLowpolyConfigGuardString(row["paintUtility"], `${at}.paintUtility`),
    activePaintLayer: lowpolyLowpolyConfigGuardInteger(row["activePaintLayer"], `${at}.activePaintLayer`, {"minimum": 0}),
    utilityParamsJson: lowpolyLowpolyConfigGuardString(row["utilityParamsJson"], `${at}.utilityParamsJson`),
    paintColorR: lowpolyLowpolyConfigGuardInteger(row["paintColorR"], `${at}.paintColorR`, {"minimum": 0, "maximum": 255}),
    paintColorG: lowpolyLowpolyConfigGuardInteger(row["paintColorG"], `${at}.paintColorG`, {"minimum": 0, "maximum": 255}),
    paintColorB: lowpolyLowpolyConfigGuardInteger(row["paintColorB"], `${at}.paintColorB`, {"minimum": 0, "maximum": 255}),
    paintColorA: lowpolyLowpolyConfigGuardInteger(row["paintColorA"], `${at}.paintColorA`, {"minimum": 0, "maximum": 255}),
    worldCameraPosition: ((items0): [number, number, number] => [lowpolyLowpolyConfigGuardNumber(items0[0], `${at}.worldCameraPosition[0]`), lowpolyLowpolyConfigGuardNumber(items0[1], `${at}.worldCameraPosition[1]`), lowpolyLowpolyConfigGuardNumber(items0[2], `${at}.worldCameraPosition[2]`)])(lowpolyLowpolyConfigGuardArray(row["worldCameraPosition"], `${at}.worldCameraPosition`, {"minItems": 3, "maxItems": 3})),
    worldCameraTarget: ((items0): [number, number, number] => [lowpolyLowpolyConfigGuardNumber(items0[0], `${at}.worldCameraTarget[0]`), lowpolyLowpolyConfigGuardNumber(items0[1], `${at}.worldCameraTarget[1]`), lowpolyLowpolyConfigGuardNumber(items0[2], `${at}.worldCameraTarget[2]`)])(lowpolyLowpolyConfigGuardArray(row["worldCameraTarget"], `${at}.worldCameraTarget`, {"minItems": 3, "maxItems": 3})),
    worldCameraFov: lowpolyLowpolyConfigGuardNumber(row["worldCameraFov"], `${at}.worldCameraFov`),
    engagementInput: lowpolyLowpolyConfigGuardString(row["engagementInput"], `${at}.engagementInput`),
    showEdges: lowpolyLowpolyConfigGuardBoolean(row["showEdges"], `${at}.showEdges`),
    sunEnabled: lowpolyLowpolyConfigGuardBoolean(row["sunEnabled"], `${at}.sunEnabled`),
    sunAzimuth: lowpolyLowpolyConfigGuardNumber(row["sunAzimuth"], `${at}.sunAzimuth`),
    sunElevation: lowpolyLowpolyConfigGuardNumber(row["sunElevation"], `${at}.sunElevation`),
    sunIntensity: lowpolyLowpolyConfigGuardNumber(row["sunIntensity"], `${at}.sunIntensity`),
    sunColor: lowpolyLowpolyConfigGuardString(row["sunColor"], `${at}.sunColor`),
  };
}

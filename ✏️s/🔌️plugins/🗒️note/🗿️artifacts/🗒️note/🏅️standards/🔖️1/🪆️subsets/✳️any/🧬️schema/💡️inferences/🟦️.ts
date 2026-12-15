/** 💡️ Note inference schema — block outline (flattened block names + word/block counts). */

export interface NoteOutline {
  sectionOutline: string[];
  blockCount: number;
  wordCount: number;
}

export interface NoteInference {
  /** 🖼️ @derived */
  outline: NoteOutline;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class noteNoteInferenceGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const noteNoteInferenceGuardReject = (at: string, why: string): never => {
  throw new noteNoteInferenceGuardRefusal(at, why);
};

type noteNoteInferenceGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type noteNoteInferenceGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type noteNoteInferenceGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const noteNoteInferenceGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : noteNoteInferenceGuardReject(at, "value is not an object");
export const noteNoteInferenceGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) noteNoteInferenceGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const noteNoteInferenceGuardArray = (value: unknown, at: string, bounds: noteNoteInferenceGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return noteNoteInferenceGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) noteNoteInferenceGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) noteNoteInferenceGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const noteNoteInferenceGuardString = (value: unknown, at: string, bounds: noteNoteInferenceGuardTextBounds = {}): string => {
  if (typeof value !== "string") return noteNoteInferenceGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) noteNoteInferenceGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) noteNoteInferenceGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) noteNoteInferenceGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const noteNoteInferenceGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : noteNoteInferenceGuardReject(at, "value is not a boolean"));
export const noteNoteInferenceGuardNumber = (value: unknown, at: string, bounds: noteNoteInferenceGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return noteNoteInferenceGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) noteNoteInferenceGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) noteNoteInferenceGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const noteNoteInferenceGuardInteger = (value: unknown, at: string, bounds: noteNoteInferenceGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? noteNoteInferenceGuardNumber(value, at, bounds) : noteNoteInferenceGuardReject(at, "value is not an integer");
export const noteNoteInferenceGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : noteNoteInferenceGuardReject(at, `value is not one of ${members.join(", ")}`);
export const noteNoteInferenceGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : noteNoteInferenceGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseNoteInference(value: unknown, at = "$"): NoteInference {
  const row = noteNoteInferenceGuardClosed(noteNoteInferenceGuardObject(value, at), at, ["outline"]);
  return {
    outline: parseNoteOutline(row["outline"], `${at}.outline`),
  };
}

export function parseNoteOutline(value: unknown, at = "$"): NoteOutline {
  const row = noteNoteInferenceGuardClosed(noteNoteInferenceGuardObject(value, at), at, ["sectionOutline", "blockCount", "wordCount"]);
  return {
    sectionOutline: noteNoteInferenceGuardArray(row["sectionOutline"], `${at}.sectionOutline`).map((item, index) => noteNoteInferenceGuardString(item, `${at}.sectionOutline[${index}]`)),
    blockCount: noteNoteInferenceGuardInteger(row["blockCount"], `${at}.blockCount`),
    wordCount: noteNoteInferenceGuardInteger(row["wordCount"], `${at}.wordCount`),
  };
}

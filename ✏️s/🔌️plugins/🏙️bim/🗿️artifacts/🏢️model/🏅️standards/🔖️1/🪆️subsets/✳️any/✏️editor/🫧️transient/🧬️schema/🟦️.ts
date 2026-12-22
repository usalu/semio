const exact = (value: unknown, at: string, keys: readonly string[]): Record<string, unknown> => {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError(`${at} must be an object`);
  const row = value as Record<string, unknown>;
  for (const key of Object.keys(row)) if (!keys.includes(key)) throw new TypeError(`${at}.${key} is unknown`);
  for (const key of keys) if (!(key in row)) throw new TypeError(`${at}.${key} is required`);
  return row;
};
const text = (value: unknown, at: string): string => { if (typeof value !== "string") throw new TypeError(`${at} must be a string`); return value; };
const num = (value: unknown, at: string): number => { if (typeof value !== "number" || !Number.isFinite(value)) throw new TypeError(`${at} must be a finite number`); return value; };
const count = (value: unknown, at: string): number => { if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) throw new TypeError(`${at} must be a non-negative safe integer`); return value; };
const flag = (value: unknown, at: string): boolean => { if (typeof value !== "boolean") throw new TypeError(`${at} must be a boolean`); return value; };
const list = <T,>(value: unknown, at: string, item: (entry: unknown, at: string) => T): T[] => { if (!Array.isArray(value)) throw new TypeError(`${at} must be an array`); return value.map((entry, index) => item(entry, `${at}[${index}]`)); };
export type BimMarkShape = "Path" | "Dot" | "Label" | "Snap";
export type BimMarkStyle = "Ghost" | "Guide" | "Snap" | "Handle" | "Warning" | "Selection";
const SHAPES: readonly BimMarkShape[] = ["Path", "Dot", "Label", "Snap"];
const STYLES: readonly BimMarkStyle[] = ["Ghost", "Guide", "Snap", "Handle", "Warning", "Selection"];
/** 🫧️ One mark over a window: a path (flat `x, y` pairs), a dot, a label or a snap marker. */
export interface BimMark {
  shape: BimMarkShape;
  style: BimMarkStyle;
  closed: boolean;
  points: number[];
  text: string;
}
/** 🫧️ The marks a tool shows over its window. */
export interface BimPreview {
  marks: BimMark[];
}
const member = <T extends string>(value: unknown, at: string, allowed: readonly T[]): T => { if (typeof value !== "string" || !(allowed as readonly string[]).includes(value)) throw new TypeError(`${at} must be one of ${allowed.join(", ")}`); return value as T; };
const parseMark = (value: unknown, at: string): BimMark => {
  const row = exact(value, at, ["shape", "style", "closed", "points", "text"]);
  return { shape: member(row.shape, `${at}.shape`, SHAPES), style: member(row.style, `${at}.style`, STYLES), closed: flag(row.closed, `${at}.closed`), points: list(row.points, `${at}.points`, num), text: text(row.text, `${at}.text`) };
};
const parsePreview = (value: unknown, at: string): BimPreview => {
  const row = exact(value, at, ["marks"]);
  return { marks: list(row.marks, `${at}.marks`, parseMark) };
};
/** 🪜️ The step the gesture of one tool has reached. */
export interface BimGestureStage {
  utility: string;
  stage: number;
}
const parseGesture = (value: unknown, at: string): BimGestureStage => {
  const row = exact(value, at, ["utility", "stage"]);
  return { utility: text(row.utility, `${at}.utility`), stage: count(row.stage, `${at}.stage`) };
};
/** 🎚️ Ephemeral local interaction state of one exact BIM window. */
export interface BimWindowTransient {
  engagementInput: string;
  pointerGeneration: number;
  preview: BimPreview;
  gesture: BimGestureStage;
}
/** 🧬️ The one `set` mutation of BimWindowTransient: every field. */
export type BimWindowTransientMutation = { kind: "set" } & BimWindowTransient;
/** 🚪️ Parses one exact BimWindowTransient. */
export function parseBimWindowTransient(value: unknown): BimWindowTransient {
  const row = exact(value, "$", ["engagementInput", "pointerGeneration", "preview", "gesture"]);
  return {
    engagementInput: text(row.engagementInput, "$.engagementInput"),
    pointerGeneration: count(row.pointerGeneration, "$.pointerGeneration"),
    preview: parsePreview(row.preview, "$.preview"),
    gesture: parseGesture(row.gesture, "$.gesture"),
  };
}
/** 🔁️ Applies one exact BimWindowTransient mutation. */
export function applyBimWindowTransientMutation(_base: BimWindowTransient, mutation: BimWindowTransientMutation): BimWindowTransient {
  const { kind: _kind, ...fields } = mutation;
  return parseBimWindowTransient(fields);
}

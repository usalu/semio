const exact = (value: unknown, at: string, keys: readonly string[], optional: readonly string[] = []): Record<string, unknown> => {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new TypeError(`${at} must be an object`);
  const row = value as Record<string, unknown>;
  for (const key of Object.keys(row)) if (!keys.includes(key) && !optional.includes(key)) throw new TypeError(`${at}.${key} is unknown`);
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
  heights?: number[];
}
/** 🔤️ A text being edited where it stands. */
export interface BimTextEdit {
  element: string;
  at: number[];
  text: string;
  multiline: boolean;
  name: string;
}
/** 🫧️ The marks a tool shows over its window, whether a gesture runs and the text being edited. */
export interface BimPreview {
  marks: BimMark[];
  running: boolean;
  surface?: boolean;
  edit?: BimTextEdit;
}
const member = <T extends string>(value: unknown, at: string, allowed: readonly T[]): T => { if (typeof value !== "string" || !(allowed as readonly string[]).includes(value)) throw new TypeError(`${at} must be one of ${allowed.join(", ")}`); return value as T; };
const parseMark = (value: unknown, at: string): BimMark => {
  const row = exact(value, at, ["shape", "style", "closed", "points", "text"], ["heights"]);
  return { ...("heights" in row ? { heights: list(row.heights, `${at}.heights`, num) } : {}), shape: member(row.shape, `${at}.shape`, SHAPES), style: member(row.style, `${at}.style`, STYLES), closed: flag(row.closed, `${at}.closed`), points: list(row.points, `${at}.points`, num), text: text(row.text, `${at}.text`) };
};
const parseEdit = (value: unknown, at: string): BimTextEdit => {
  const row = exact(value, at, ["element", "at", "text", "multiline", "name"]);
  const place = list(row.at, `${at}.at`, num);
  if (place.length !== 2) throw new TypeError(`${at}.at must hold two numbers`);
  return { element: text(row.element, `${at}.element`), at: place, text: text(row.text, `${at}.text`), multiline: flag(row.multiline, `${at}.multiline`), name: text(row.name, `${at}.name`) };
};
const parsePreview = (value: unknown, at: string): BimPreview => {
  const row = exact(value, at, ["marks", "running"], ["edit", "surface"]);
  return { marks: list(row.marks, `${at}.marks`, parseMark), running: flag(row.running, `${at}.running`), ...("surface" in row ? { surface: flag(row.surface, `${at}.surface`) } : {}), ...("edit" in row ? { edit: parseEdit(row.edit, `${at}.edit`) } : {}) };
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
  enteredGroup: string;
  stepGeneration: number;
  entryGeneration: number;
}
/** 🧬️ The one `set` mutation of BimWindowTransient: every field. */
export type BimWindowTransientMutation = { kind: "set" } & BimWindowTransient;
/** 🚪️ Parses one exact BimWindowTransient. */
export function parseBimWindowTransient(value: unknown): BimWindowTransient {
  const row = exact(value, "$", ["engagementInput", "pointerGeneration", "preview", "gesture", "enteredGroup", "stepGeneration", "entryGeneration"]);
  return {
    engagementInput: text(row.engagementInput, "$.engagementInput"),
    pointerGeneration: count(row.pointerGeneration, "$.pointerGeneration"),
    preview: parsePreview(row.preview, "$.preview"),
    gesture: parseGesture(row.gesture, "$.gesture"),
    enteredGroup: text(row.enteredGroup, "$.enteredGroup"),
    stepGeneration: count(row.stepGeneration, "$.stepGeneration"),
    entryGeneration: count(row.entryGeneration, "$.entryGeneration"),
  };
}
/** 🔁️ Applies one exact BimWindowTransient mutation. */
export function applyBimWindowTransientMutation(_base: BimWindowTransient, mutation: BimWindowTransientMutation): BimWindowTransient {
  const { kind: _kind, ...fields } = mutation;
  return parseBimWindowTransient(fields);
}

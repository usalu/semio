import { parseViewport2d, type Viewport2d } from "@semio-tech/framework/ui/viewport/2d/schema";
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
/** 🧩️ The option a window shows of one authored option group. */
export interface BimOptionSelection {
  group: string;
  option: string;
}
/** 🚪️ Parses one exact option selection. */
export function parseBimOptionSelection(value: unknown, at = "$"): BimOptionSelection {
  const row = exact(value, at, ["group", "option"]);
  return { group: text(row.group, `${at}.group`), option: text(row.option, `${at}.option`) };
}
/** 👁️ One local visibility override of an authored workset. */
export interface BimWorksetVisibility {
  workset: string;
  visible: boolean;
}
/** 🚪️ Parses one exact workset override. */
export function parseBimWorksetVisibility(value: unknown, at = "$"): BimWorksetVisibility {
  const row = exact(value, at, ["workset", "visible"]);
  return { workset: text(row.workset, `${at}.workset`), visible: flag(row.visible, `${at}.visible`) };
}
/** 🎥️ The camera a window last had on one view. */
export interface BimViewPose {
  view: string;
  x: number;
  y: number;
  zoom: number;
}
/** 🚪️ Parses one exact remembered camera. */
export function parseBimViewPose(value: unknown, at = "$"): BimViewPose {
  const row = exact(value, at, ["view", "x", "y", "zoom"]);
  return { view: text(row.view, `${at}.view`), x: num(row.x, `${at}.x`), y: num(row.y, `${at}.y`), zoom: num(row.zoom, `${at}.zoom`) };
}
/** 🎚️ Persisted section or elevation view and navigation of one exact BIM section window. */
export interface BimSectionWindowConfig {
  view: string;
  framed: boolean;
  viewport: Viewport2d;
  isolatedElements: string[];
  hiddenElements: string[];
  selectedOptions: BimOptionSelection[];
  worksetVisibility: BimWorksetVisibility[];
  cameras: BimViewPose[];
}
/** 🧬️ The one `replace` mutation of BimSectionWindowConfig: its payload is the window's whole configuration; its diff names only the fields that differ from the base. */
export type BimSectionWindowConfigMutation = { kind: "replace"; config: BimSectionWindowConfig };
/** 🔺️ Sparse diff of BimSectionWindowConfig: exactly the fields a mutation changes. */
export type BimSectionWindowConfigDiff = Partial<BimSectionWindowConfig>;
/** 🚪️ Parses one exact BimSectionWindowConfig. */
export function parseBimSectionWindowConfig(value: unknown): BimSectionWindowConfig {
  const row = exact(value, "$", ["view", "framed", "viewport", "isolatedElements", "hiddenElements", "selectedOptions", "worksetVisibility", "cameras"]);
  return {
    view: text(row.view, "$.view"),
    framed: flag(row.framed, "$.framed"),
    viewport: parseViewport2d(row.viewport),
    isolatedElements: list(row.isolatedElements, "$.isolatedElements", text),
    hiddenElements: list(row.hiddenElements, "$.hiddenElements", text),
    selectedOptions: list(row.selectedOptions, "$.selectedOptions", parseBimOptionSelection),
    worksetVisibility: list(row.worksetVisibility, "$.worksetVisibility", parseBimWorksetVisibility),
    cameras: list(row.cameras, "$.cameras", parseBimViewPose),
  };
}
/** 🔺️ The sparse diff one exact BimSectionWindowConfig mutation produces over `base`. */
export function diffBimSectionWindowConfigMutation(base: BimSectionWindowConfig, mutation: BimSectionWindowConfigMutation): BimSectionWindowConfigDiff {
  const next = parseBimSectionWindowConfig(mutation.config);
  const diff: Record<string, unknown> = {};
  for (const key of Object.keys(next) as (keyof BimSectionWindowConfig)[]) if (JSON.stringify(next[key]) !== JSON.stringify(base[key])) diff[key] = next[key];
  return diff as BimSectionWindowConfigDiff;
}
/** 🔁️ Applies one exact BimSectionWindowConfig mutation through its sparse diff. */
export function applyBimSectionWindowConfigMutation(base: BimSectionWindowConfig, mutation: BimSectionWindowConfigMutation): BimSectionWindowConfig {
  return { ...base, ...diffBimSectionWindowConfigMutation(base, mutation) };
}

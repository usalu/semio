import type { ArtifactDialect } from "@semio-tech/schema-ts/artifact-reference";
import type { AppRef, AppRole } from "@semio-tech/framework-manifest/schema";
import type { WindowLayout } from "@semio-tech/framework-manifest";
/** 🧬️ Canonical OS configuration schemas. */


export type UiAppearance = "system" | "light" | "dark";
export type UiChromeLayout = "desktop" | "tablet";
export type UiLocale = "en" | "de";

export interface UiDriver {
  driverId: string;
  label: string;
  config: unknown;
}

export interface UiTheme {
  themeId: string;
  label: string;
  config: unknown;
}

/** 🗂️ One layout the user saved (`$defs.UserNamedLayout`): its label and the window arrangement it restores; its id is the
 * key it is stored under. */
export interface UserNamedLayout {
  label: string;
  layout: WindowLayout;
}

export interface UiPreferences {
  appearance: UiAppearance | null;
  layout: UiChromeLayout | null;
  driverId: string | null;
  customDrivers: Record<string, UiDriver>;
  locale: UiLocale | null;
  terminology: string | null;
  /** ⏳️ Milliseconds before an operation's progress group is revealed; `null` selects the schema default (`$product 🎚️config 🎨️ui-preferences` `operationRevealDelay`). */
  operationRevealDelay: number | null;
  themeId: string | null;
  customThemes: Record<string, UiTheme>;
  keybindingOverrides: Record<string, string>;
  namedLayouts: Record<string, Record<string, UserNamedLayout>>;
}

export const OS_UI_PREFERENCES_SCHEMA_ID = "https://json.schemas.assets.semio-tech.com/os/config/ui-preferences.json";

/** 🗂️ One UiPreferences key. */
export type UiPreferenceKey = keyof UiPreferences;

/** 🗂️ Where a preference lives (AGENTS: persisted shared vs persisted local-only): `persistedShared` follows the signed-in
 * user to every device through the hub's per-user preference lane, `persistedLocalOnly` stays on this device. */
export type UiPreferenceDataClass = "persistedShared" | "persistedLocalOnly";

export class OsConfigSchemaError extends Error {
  readonly exportId: string;readonly problems: readonly string[];
  constructor(exportId: string, problems: readonly string[]) {
    super(`${exportId} does not satisfy ${OS_UI_PREFERENCES_SCHEMA_ID}: ${problems.join("; ")}`);
    this.exportId = exportId;
    this.problems = problems;
    this.name = "OsConfigSchemaError";
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const owns = (value: Record<string, unknown>, key: string): boolean => Object.prototype.hasOwnProperty.call(value, key);

function parseEnum<T extends string>(exportId: string, value: unknown, values: readonly T[]): T {
  if (typeof value === "string" && values.includes(value as T)) return value as T;
  throw new OsConfigSchemaError(exportId, [`value must be one of ${JSON.stringify(values)}`]);
}

function parseRecord<T>(exportId: string, value: unknown, parseValue: (entry: unknown) => T): Record<string, T> {
  if (!isRecord(value)) throw new OsConfigSchemaError(exportId, ["value must be an object"]);
  const result: Record<string, T> = {};
  for (const [key, entry] of Object.entries(value)) result[key] = parseValue(entry);
  return result;
}

function parseUiExtension<T extends "driverId" | "themeId">(exportId: string, id: T, value: unknown): Record<T, string> & { label: string; config: unknown } {
  if (!isRecord(value)) throw new OsConfigSchemaError(exportId, ["value must be an object"]);
  const allowed = new Set([id, "label", "config"]);
  const problems = Object.keys(value).filter((key) => !allowed.has(key)).map((key) => `value has unexpected property '${key}'`);
  if (typeof value[id] !== "string") problems.push(`value.${id} must be a string`);
  if (typeof value.label !== "string") problems.push("value.label must be a string");
  if (!owns(value, "config")) problems.push("value is missing required property 'config'");
  if (problems.length > 0) throw new OsConfigSchemaError(exportId, problems);
  return value as Record<T, string> & { label: string; config: unknown };
}

export const parseUiAppearance = (value: unknown): UiAppearance => parseEnum("UiAppearance", value, ["system", "light", "dark"]);
export const parseUiChromeLayout = (value: unknown): UiChromeLayout => parseEnum("UiChromeLayout", value, ["desktop", "tablet"]);
export const parseUiLocale = (value: unknown): UiLocale => parseEnum("UiLocale", value, ["en", "de"]);
export const parseUiDriver = (value: unknown): UiDriver => parseUiExtension("UiDriver", "driverId", value) as UiDriver;
export const parseUiTheme = (value: unknown): UiTheme => parseUiExtension("UiTheme", "themeId", value) as UiTheme;

const windowLayoutNodeKeys: Readonly<Record<string, readonly string[]>> = {
  window: ["kind", "windowKindId", "title", "instanceId", "templateId", "corner"],
  stack: ["kind", "size", "activeWindowId", "children"],
  split: ["kind", "axis", "size", "children"],
};

function parseWindowLayoutNode(value: unknown, allowed: readonly string[]): void {
  if (!isRecord(value) || typeof value.kind !== "string" || !allowed.includes(value.kind)) throw new OsConfigSchemaError("WindowLayout", [`node must be one of ${JSON.stringify(allowed)}`]);
  if (Object.keys(value).some((key) => !windowLayoutNodeKeys[value.kind as string]!.includes(key))) throw new OsConfigSchemaError("WindowLayout", [`${value.kind} node is invalid`]);
  if (value.size !== undefined && (typeof value.size !== "number" || !(value.size > 0 && value.size <= 1))) throw new OsConfigSchemaError("WindowLayout", ["node.size must be a fraction in (0, 1]"]);
  if (value.kind === "window") {
    if (typeof value.windowKindId !== "string") throw new OsConfigSchemaError("WindowLayout", ["window node is invalid"]);
    for (const key of ["title", "instanceId", "templateId"] as const) if (value[key] !== undefined && typeof value[key] !== "string") throw new OsConfigSchemaError("WindowLayout", [`window node.${key} must be a string`]);
    if (value.corner !== undefined) parseEnum("WindowStackCorner", value.corner, ["topLeft", "topRight", "bottomLeft", "bottomRight"]);
    return;
  }
  if (!Array.isArray(value.children)) throw new OsConfigSchemaError("WindowLayout", [`${value.kind} node is invalid`]);
  if (value.kind === "stack") {
    if (value.activeWindowId !== undefined && typeof value.activeWindowId !== "string") throw new OsConfigSchemaError("WindowLayout", ["stack node.activeWindowId must be a string"]);
  } else {
    parseEnum("WindowLayoutAxis", value.axis, ["horizontal", "vertical"]);
    if (value.children.length < 2) throw new OsConfigSchemaError("WindowLayout", ["split node needs at least 2 children"]);
  }
  for (const child of value.children) parseWindowLayoutNode(child, value.kind === "stack" ? ["window"] : ["stack", "split"]);
}

/** 🗂️ One saved layout, checked against `$defs.UserNamedLayout` (label 1..=256 characters, a well-formed window tree). */
export function parseUserNamedLayout(value: unknown): UserNamedLayout {
  if (!isRecord(value) || Object.keys(value).some((key) => key !== "label" && key !== "layout")) throw new OsConfigSchemaError("UserNamedLayout", ["value must be { label, layout }"]);
  if (typeof value.label !== "string" || value.label.length === 0 || value.label.length > 256) throw new OsConfigSchemaError("UserNamedLayout", ["value.label must be 1..=256 characters"]);
  if (!isRecord(value.layout) || Object.keys(value.layout).some((key) => key !== "root")) throw new OsConfigSchemaError("UserNamedLayout", ["value.layout must be { root }"]);
  parseWindowLayoutNode(value.layout.root, ["stack", "split"]);
  return value as unknown as UserNamedLayout;
}

export function parseUiPreferences(value: unknown): UiPreferences {
  if (!isRecord(value)) throw new OsConfigSchemaError("UiPreferences", ["value must be an object"]);
  const required = ["appearance", "layout", "driverId", "customDrivers", "locale", "terminology", "operationRevealDelay", "themeId", "customThemes", "keybindingOverrides", "namedLayouts"] as const;
  const problems = Object.keys(value).filter((key) => !required.includes(key as (typeof required)[number])).map((key) => `value has unexpected property '${key}'`);
  for (const key of required) if (!owns(value, key)) problems.push(`value is missing required property '${key}'`);
  const nullableString = (key: "driverId" | "terminology" | "themeId") => {
    if (value[key] !== null && typeof value[key] !== "string") problems.push(`value.${key} must be a string or null`);
  };
  nullableString("driverId");
  nullableString("terminology");
  nullableString("themeId");
  if (value.operationRevealDelay !== null && !(Number.isInteger(value.operationRevealDelay) && (value.operationRevealDelay as number) >= 0)) problems.push("value.operationRevealDelay must be a non-negative integer or null");
  try { if (value.appearance !== null) parseUiAppearance(value.appearance); } catch { problems.push("value.appearance is invalid"); }
  try { if (value.layout !== null) parseUiChromeLayout(value.layout); } catch { problems.push("value.layout is invalid"); }
  try { if (value.locale !== null) parseUiLocale(value.locale); } catch { problems.push("value.locale is invalid"); }
  try { parseRecord("UiPreferences.customDrivers", value.customDrivers, parseUiDriver); } catch { problems.push("value.customDrivers is invalid"); }
  try { parseRecord("UiPreferences.customThemes", value.customThemes, parseUiTheme); } catch { problems.push("value.customThemes is invalid"); }
  try { parseRecord("UiPreferences.keybindingOverrides", value.keybindingOverrides, (entry) => {
    if (typeof entry !== "string") throw new Error();
    return entry;
  }); } catch { problems.push("value.keybindingOverrides is invalid"); }
  try { parseRecord("UiPreferences.namedLayouts", value.namedLayouts, (layouts) => parseRecord("UiPreferences.namedLayouts.app", layouts, parseUserNamedLayout)); } catch { problems.push("value.namedLayouts is invalid"); }
  if (problems.length > 0) throw new OsConfigSchemaError("UiPreferences", problems);
  return value as unknown as UiPreferences;
}

export interface DefaultApp {
  dialect: ArtifactDialect;
  role: AppRole;
  app: AppRef;
}

export interface OpeningPreferences {
  /** 🌱️ @state config */
  defaults: DefaultApp[];
}

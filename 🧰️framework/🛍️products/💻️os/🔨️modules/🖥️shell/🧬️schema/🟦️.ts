/** 🧬️ `os.shell` schema module, TypeScript face. `🔣️.json` (draft-07) is the authority; this file
 * is its hand-written consumer: it re-exports the owned type mirror the Rust registry in `🦀️.rs`
 * renders into `🧰️framework/🔨️modules/🐚️shell/🤖️generated/🟦️.ts` (beside the TypeScript reducer), and adds one `parse<ExportId>()` per `$defs` export that
 * validates an untrusted value against that very document at runtime.
 *
 * The validator below covers exactly the draft-07 vocabulary `🔣️.json` uses (`$ref`, `type`,
 * `enum`, `const`, `properties`, `required`, `additionalProperties`, `items`, `anyOf`, `oneOf`,
 * `allOf`, `minimum`, `maximum`) — no external JSON Schema library is pulled into the runtime, per
 * CLAUDE.md. `repo run @semio-tech/framework-os-shell-rs:schema-check` is what keeps this file's
 * export set, `🔣️.json`'s `$defs` and the Rust registry in lockstep.
 *
 * @see ./🔣️.json
 * @see ./🦀️.rs
 */
import { OsConfigSchemaError, parseUiLocale } from "@semio-tech/framework/config/schema";
import type { ActiveSession, Anchor, AppRole, ArtifactSyncStatus, ByAnchor, CapabilityText, Conflict, DialogState, DockSkeleton, DockTab, DockUiState, ExtraWindowInstance, IconName, InferencePortStatus, LayoutNode, LoadedPlugin, MergePolicy, NoticeKind, ObservedKeybinding, ObservedWindow, PluginPanelStatus, PluginSupervisorState, SelectionRoute, ShellCapability, ShellCommand, ShellError, ShellEvent, ShellScope, ShellState, SplitOrientation, SyncCardKind, TransientNotice } from "@semio-tech/framework/shell/generated";
import schemaDocument from "./🔣️.json" with { type: "json" };

export { OsConfigSchemaError, parseUiAppearance, parseUiChromeLayout, parseUiDriver, parseUiLocale, parseUiPreferences, parseUiTheme } from "@semio-tech/framework/config/schema";
export type { UiAppearance, UiChromeLayout, UiDriver, UiLocale, UiPreferences, UiTheme } from "@semio-tech/framework/config/schema";
export * from "@semio-tech/framework/shell/generated";

//#region 🪪️Authority
/** 🪪️ The `$id` `🔣️.json` declares — the identity every consumer resolves `#/$defs/<ExportId>` against. */
export const OS_SHELL_SCHEMA_ID = "https://json.schemas.assets.semio-tech.com/os/shell/component.json";

/** 🧬️ The draft-07 authority document itself, for consumers that want to feed it to a validator. */
export const osShellSchemaDocument: JsonSchemaDocument = schemaDocument as unknown as JsonSchemaDocument;

/** 🧾️ Every `$defs` export id, in document order. */
export const OS_SHELL_SCHEMA_EXPORT_IDS: readonly string[] = Object.keys(osShellSchemaDocument.$defs);

interface JsonSchemaDocument {
  $schema: string;
  $id: string;
  $defs: Record<string, JsonSchemaNode>;
}

interface JsonSchemaNode {
  [keyword: string]: unknown;
}
//#endregion 🪪️Authority

//#region 🔍️Validator
/** 🚨️ Raised by every `parse<ExportId>()` when a value does not satisfy its `$defs` export. */
export class ShellSchemaError extends Error {
  readonly exportId: string;
  readonly problems: readonly string[];

  constructor(exportId: string, problems: readonly string[]) {
    super(`${exportId} does not satisfy ${OS_SHELL_SCHEMA_ID}#/$defs/${exportId}: ${problems.join("; ")}`);
    this.name = "ShellSchemaError";
    this.exportId = exportId;
    this.problems = problems;
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);

const matchesType = (type: string, value: unknown): boolean => {
  switch (type) {
    case "string":
      return typeof value === "string";
    case "number":
      return typeof value === "number" && Number.isFinite(value);
    case "integer":
      return typeof value === "number" && Number.isInteger(value);
    case "boolean":
      return typeof value === "boolean";
    case "null":
      return value === null;
    case "array":
      return Array.isArray(value);
    case "object":
      return isRecord(value);
    default:
      return false;
  }
};

const dereference = (node: JsonSchemaNode): JsonSchemaNode => {
  const reference = node.$ref;
  if (typeof reference !== "string") return node;
  const exportId = reference.slice("#/$defs/".length);
  const target = osShellSchemaDocument.$defs[exportId];
  if (target === undefined) throw new Error(`${OS_SHELL_SCHEMA_ID} has no $defs entry for '${exportId}'`);
  return target;
};

const collect = (schema: JsonSchemaNode, value: unknown, path: string): string[] => {
  const problems: string[] = [];
  inspect(schema, value, path, problems);
  return problems;
};

function inspect(schema: JsonSchemaNode, value: unknown, path: string, problems: string[]): void {
  const node = dereference(schema);
  const at = path === "" ? "value" : path;

  if ("const" in node && value !== node.const) problems.push(`${at} must equal ${JSON.stringify(node.const)}`);
  if (Array.isArray(node.enum) && !node.enum.includes(value)) problems.push(`${at} must be one of ${JSON.stringify(node.enum)}`);
  if (node.type !== undefined) {
    const types = Array.isArray(node.type) ? (node.type as string[]) : [node.type as string];
    if (!types.some((type) => matchesType(type, value))) problems.push(`${at} must be ${types.join(" | ")}`);
  }
  if (typeof node.minimum === "number" && typeof value === "number" && value < node.minimum) problems.push(`${at} must be >= ${node.minimum}`);
  if (typeof node.maximum === "number" && typeof value === "number" && value > node.maximum) problems.push(`${at} must be <= ${node.maximum}`);
  if (Array.isArray(node.allOf)) for (const branch of node.allOf as JsonSchemaNode[]) inspect(branch, value, path, problems);
  if (Array.isArray(node.anyOf) && !(node.anyOf as JsonSchemaNode[]).some((branch) => collect(branch, value, path).length === 0)) problems.push(`${at} matches no anyOf branch`);
  if (Array.isArray(node.oneOf)) {
    const matched = (node.oneOf as JsonSchemaNode[]).filter((branch) => collect(branch, value, path).length === 0).length;
    if (matched !== 1) problems.push(`${at} matches ${matched} oneOf branches, expected exactly 1`);
  }
  if (isRecord(value)) {
    const properties = isRecord(node.properties) ? (node.properties as Record<string, JsonSchemaNode>) : undefined;
    const required = Array.isArray(node.required) ? (node.required as string[]) : [];
    for (const key of required) if (!Object.prototype.hasOwnProperty.call(value, key)) problems.push(`${at} is missing required property '${key}'`);
    for (const [key, entry] of Object.entries(value)) {
      const child = properties?.[key];
      if (child !== undefined) inspect(child, entry, `${at}.${key}`, problems);
      else if (node.additionalProperties === false) problems.push(`${at} has unexpected property '${key}'`);
      else if (isRecord(node.additionalProperties)) inspect(node.additionalProperties as JsonSchemaNode, entry, `${at}.${key}`, problems);
    }
  }
  if (Array.isArray(value) && isRecord(node.items)) value.forEach((entry, index) => inspect(node.items as JsonSchemaNode, entry, `${at}[${index}]`, problems));
}

/** 🏭️ Builds the `parse<ExportId>()` for one `$defs` export — validate, then narrow. */
const defineParser =
  <T,>(exportId: string) =>
  (value: unknown): T => {
    const schema = osShellSchemaDocument.$defs[exportId];
    if (schema === undefined) throw new Error(`${OS_SHELL_SCHEMA_ID} has no $defs entry for '${exportId}'`);
    const problems = collect(schema, value, "");
    if (problems.length > 0) throw new ShellSchemaError(exportId, problems);
    return value as T;
  };
//#endregion 🔍️Validator

//#region 🧬️Parsers
/** 🧬️ Validates an untrusted value against `#/$defs/ActiveSession`. */
export const parseActiveSession = defineParser<ActiveSession>("ActiveSession");

/** 🧬️ Validates an untrusted value against `#/$defs/Anchor`. */
export const parseAnchor = defineParser<Anchor>("Anchor");

/** 🧬️ Validates an untrusted value against `#/$defs/AppRole`. */
export const parseAppRole = defineParser<AppRole>("AppRole");

/** 🧬️ Validates an untrusted value against `#/$defs/ArtifactSyncStatus`. */
export const parseArtifactSyncStatus = defineParser<ArtifactSyncStatus>("ArtifactSyncStatus");

/** 🧬️ Validates an untrusted value against `#/$defs/ByAnchor`. */
export const parseByAnchor = defineParser<ByAnchor<unknown>>("ByAnchor");

/** 🧬️ Validates an untrusted value against `#/$defs/Conflict`. */
export const parseConflict = defineParser<Conflict>("Conflict");

/** 🧬️ Validates an untrusted value against `#/$defs/DialogState`. */
export const parseDialogState = defineParser<DialogState>("DialogState");

/** 🧬️ Validates an untrusted value against `#/$defs/DockSkeleton`. */
export const parseDockSkeleton = defineParser<DockSkeleton>("DockSkeleton");

/** 🧬️ Validates an untrusted value against `#/$defs/DockTab`. */
export const parseDockTab = defineParser<DockTab>("DockTab");

/** 🧬️ Validates an untrusted value against `#/$defs/DockUiState`. */
export const parseDockUiState = defineParser<DockUiState>("DockUiState");

/** 🧬️ Validates an untrusted value against `#/$defs/ExtraWindowInstance`. */
export const parseExtraWindowInstance = defineParser<ExtraWindowInstance>("ExtraWindowInstance");

/** 🧬️ Validates an untrusted value against `#/$defs/ObservedKeybinding`. */
export const parseObservedKeybinding = defineParser<ObservedKeybinding>("ObservedKeybinding");

/** 🧬️ Validates an untrusted value against `#/$defs/ObservedWindow`. */
export const parseObservedWindow = defineParser<ObservedWindow>("ObservedWindow");

/** 🧬️ Validates an untrusted value against `#/$defs/SelectionRoute`. */
export const parseSelectionRoute = defineParser<SelectionRoute>("SelectionRoute");

/** 🧬️ Validates an untrusted value against `#/$defs/IconName`. */
export const parseIconName = defineParser<IconName>("IconName");


/** 🧬️ Validates an untrusted value against `#/$defs/InferencePortStatus`. */
export const parseInferencePortStatus = defineParser<InferencePortStatus>("InferencePortStatus");

/** 🧬️ Validates an untrusted value against `#/$defs/LayoutNode`. */
export const parseLayoutNode = defineParser<LayoutNode>("LayoutNode");

/** 🧬️ Validates an untrusted value against `#/$defs/LoadedPlugin`. */
export const parseLoadedPlugin = defineParser<LoadedPlugin>("LoadedPlugin");

/** 🧬️ Validates an untrusted value against `#/$defs/MergePolicy`. */
export const parseMergePolicy = defineParser<MergePolicy>("MergePolicy");

/** 🧬️ Validates an untrusted value against `#/$defs/NoticeKind`. */
export const parseNoticeKind = defineParser<NoticeKind>("NoticeKind");

/** 🧬️ Validates an untrusted value against `#/$defs/PluginPanelStatus`. */
export const parsePluginPanelStatus = defineParser<PluginPanelStatus>("PluginPanelStatus");

/** 🧬️ Validates an untrusted value against `#/$defs/PluginSupervisorState`. */
export const parsePluginSupervisorState = defineParser<PluginSupervisorState>("PluginSupervisorState");

/** 🧬️ Validates an untrusted value against `#/$defs/CapabilityText`. */
export const parseCapabilityText = defineParser<CapabilityText>("CapabilityText");

/** 🧬️ Validates an untrusted value against `#/$defs/ShellCapability`. */
export const parseShellCapability = defineParser<ShellCapability>("ShellCapability");

/** 🧬️ Validates an untrusted value against `#/$defs/ShellCommand`. */
export const parseShellCommand = defineParser<ShellCommand>("ShellCommand");

/** 🧬️ Validates an untrusted value against `#/$defs/ShellError`. */
export const parseShellError = defineParser<ShellError>("ShellError");

/** 🧬️ Validates an untrusted value against `#/$defs/ShellEvent`. */
export const parseShellEvent = defineParser<ShellEvent>("ShellEvent");

/** 🧬️ Validates an untrusted value against `#/$defs/ShellScope`. */
export const parseShellScope = defineParser<ShellScope>("ShellScope");

/** 🧬️ Validates an untrusted value against `#/$defs/ShellState`. */
export const parseShellState = defineParser<ShellState>("ShellState");

/** 🧬️ Validates an untrusted value against `#/$defs/SplitOrientation`. */
export const parseSplitOrientation = defineParser<SplitOrientation>("SplitOrientation");

/** 🧬️ Validates an untrusted value against `#/$defs/SyncCardKind`. */
export const parseSyncCardKind = defineParser<SyncCardKind>("SyncCardKind");

/** 🧬️ Validates an untrusted value against `#/$defs/TransientNotice`. */
export const parseTransientNotice = defineParser<TransientNotice>("TransientNotice");

//#endregion 🧬️Parsers

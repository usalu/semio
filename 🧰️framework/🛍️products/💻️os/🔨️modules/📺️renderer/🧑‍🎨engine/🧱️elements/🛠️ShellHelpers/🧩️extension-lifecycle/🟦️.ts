/** 🧩️ The rules of a runtime-installed extension's life in the shell, apart from React: which announced modules are loaded or
 * removed, when the contributions push is due again, which extensions are refused for their required versions, and the
 * remembered ledger of installed and disabled extensions.
 *
 * 🧱️ Child module of the ShellHost helpers; `🏛️ShellHost` is its only caller.
 */

import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { OsShellConfig, pluginGraphErrorMessage, validatePluginDependencyGraph, type PluginGraphError, type PluginSourceEvent, type StoragePort } from "@semio-tech/framework";
import { contributionRevisionV1 } from "../🧩️contributions/🟦️.ts";
import type { ExtensionLedgerEntry } from "../../🏛️ShellHost/🚀️plugin-lifecycle/🧰️lifecycle-types/🟦️.ts";

type LoadedExtensionProgram = {
  readonly pluginId: string;
  readonly manifest: { readonly version: string; readonly dependencies?: readonly { readonly pluginId: string; readonly version?: string }[]; readonly topicContributions?: readonly { readonly topic: string }[] };
};

/** 📡️ What one availability event asks of the shell. A module no build catalog lists counts when the event names where it is. */
export function pluginSourceActionsV1(event: PluginSourceEvent, catalogIds: ReadonlySet<string>): { readonly load: readonly { readonly pluginId: string; readonly rebuiltAt: number | undefined; readonly moduleUrl?: string }[]; readonly remove: readonly string[] } {
  if (event.kind === "removed") return { load: [], remove: [event.pluginId] };
  const rows = event.kind === "snapshot" ? event.plugins : [event];
  return { load: rows.filter((row) => catalogIds.has(row.pluginId) || row.moduleUrl !== undefined).map((row) => ({ pluginId: row.pluginId, rebuiltAt: row.rebuiltAt, ...(row.moduleUrl === undefined ? {} : { moduleUrl: row.moduleUrl }) })), remove: [] };
}

/** ⛔️ Every loaded extension that requires another version of a loaded plugin than the one that runs. */
export function extensionDependencyRefusalsV1(loaded: readonly LoadedExtensionProgram[], topic = "flow.extension"): readonly PluginGraphError[] {
  const extensions = new Set(loaded.filter((entry) => entry.manifest.topicContributions?.some((contribution) => contribution.topic === topic)).map((entry) => entry.pluginId));
  const nodes = loaded.map((entry) => ({ pluginId: entry.pluginId, version: entry.manifest.version, dependencies: entry.manifest.dependencies }));
  return validatePluginDependencyGraph(nodes).filter((error) => error.code === "transaction.version-mismatch" && extensions.has(error.pluginId));
}

/** 💬️ The refusals said in the interface language. */
export function extensionRefusalTextsV1(refusals: readonly PluginGraphError[], language: string): readonly string[] {
  return refusals.map((refusal) => localizedLabelTextV1({ en: pluginGraphErrorMessage(refusal, "en"), de: pluginGraphErrorMessage(refusal, "de") }, language));
}

/** 🚫️ Says why a package was not installed; the reason is the store's own text. */
export function extensionInstallRefusalTextV1(reason: string, language: string): string {
  return localizedLabelTextV1({ en: `The extension was not installed: ${reason}`, de: `Die Erweiterung wurde nicht installiert: ${reason}` }, language);
}

/** 🚪️ The loaded programs whose contributions count: enabled and not refused. */
export function contributingProgramsV1<T extends LoadedExtensionProgram>(loaded: readonly T[], disabled: ReadonlySet<string>): readonly T[] {
  const refused = new Set(extensionDependencyRefusalsV1(loaded).map((refusal) => ("pluginId" in refusal ? refusal.pluginId : "")));
  return loaded.filter((entry) => !disabled.has(entry.pluginId) && !refused.has(entry.pluginId));
}

/** 🔢️ One key per state of the contributing programs: it moves when one is installed, updated, disabled, enabled or removed. */
export function contributionsGenerationV1(loaded: readonly { readonly pluginId: string; readonly manifest: object }[], disabled: ReadonlySet<string>): string {
  return `${loaded.map((entry) => `${entry.pluginId}#${contributionRevisionV1(entry.manifest)}`).join(",")}|${[...disabled].sort().join(",")}`;
}

/** 📒️ One change of the extension ledger. */
export type ExtensionLedgerEventV1 =
  | { readonly event: "recorded"; readonly entry: ExtensionLedgerEntry }
  | { readonly event: "enabledSet"; readonly extensionId: string; readonly enabled: boolean; readonly extendsHost: string }
  | { readonly event: "forgotten"; readonly extensionId: string };

/** 🗝️ The local-only preference that holds the ledger's event log. */
export const EXTENSION_LEDGER_CONFIG_SCHEMA = "os.config.extension-ledger";

/** 🧮️ The ledger after one event. */
export function applyExtensionLedgerEventV1(ledger: readonly ExtensionLedgerEntry[], change: ExtensionLedgerEventV1): readonly ExtensionLedgerEntry[] {
  if (change.event === "forgotten") return ledger.filter((entry) => entry.extensionId !== change.extensionId);
  if (change.event === "recorded") return [...ledger.filter((entry) => entry.extensionId !== change.entry.extensionId), change.entry];
  if (ledger.some((entry) => entry.extensionId === change.extensionId)) return ledger.map((entry) => (entry.extensionId === change.extensionId ? { ...entry, enabled: change.enabled } : entry));
  return [...ledger, { extensionId: change.extensionId, version: "0.0.0", sourceUri: "", packageHash: "", enabled: change.enabled, extendsHost: change.extendsHost }];
}

function extensionLedgerEvents(storage: StoragePort): readonly ExtensionLedgerEventV1[] {
  const raw = new OsShellConfig(storage).getPreference(EXTENSION_LEDGER_CONFIG_SCHEMA);
  if (raw === undefined) return [];
  try {
    const value = JSON.parse(raw) as { readonly events?: unknown };
    return Array.isArray(value.events) ? (value.events as readonly ExtensionLedgerEventV1[]) : [];
  } catch {
    return [];
  }
}

/** 📖️ The ledger this device remembers. */
export function readExtensionLedgerV1(storage: StoragePort): readonly ExtensionLedgerEntry[] {
  return extensionLedgerEvents(storage).reduce(applyExtensionLedgerEventV1, []);
}

/** ✍️ Appends one event to the local-only log. */
export function commitExtensionLedgerEventV1(storage: StoragePort, change: ExtensionLedgerEventV1): void {
  new OsShellConfig(storage).setPreference(EXTENSION_LEDGER_CONFIG_SCHEMA, JSON.stringify({ events: [...extensionLedgerEvents(storage), change] }));
}

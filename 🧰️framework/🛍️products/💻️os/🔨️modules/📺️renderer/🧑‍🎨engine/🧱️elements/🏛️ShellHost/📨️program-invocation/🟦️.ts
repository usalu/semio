import { naturalBindV1, type NaturalBindV1 } from "../📥️open-and-bind/🟦️.ts";
import { EXPORT_MEDIA_FILE_ACTION_ID, EXPORT_SNAPSHOT_FILE_ACTION_ID, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID, parseResolvedPluginViewState, resolveProgramCommandAddressV1, type CommandResolutionTargetV1, type PluginViewState, type ResolvedPluginViewState } from "@semio-tech/framework";
import { guestWindowIdV1, spawnedIdOfWindowInstanceV1 } from "../🪟️spawned-program/🟦️.ts";
/** 📨️ Selects the declared typed input channel while preserving the shell's operation lifecycle. */
import type { ShellInputActionV1, InputOutcomeV1 } from "../🎯️input-ledger/🟦️.ts";

type CommandV1 = Readonly<{ id: string; kind?: string; semantics?: { readonly effects?: { readonly writes?: readonly string[] } }; args?: readonly Readonly<{ id: string; presentation?: Readonly<{ kind?: string }> }>[] }>;
export type ProgramDispatchOwnerV1 = Readonly<{
  pluginId: string;
  app: Readonly<{
    id: string;
    commands?: readonly CommandV1[];
    actions?: readonly CommandV1[];
    windowKinds?: readonly Readonly<{ id: string; actions?: readonly CommandV1[] }>[];
    modes?: readonly Readonly<{ id: string; commands?: readonly CommandV1[] }>[];
  }>;
  pluginCommands?: readonly CommandV1[];
}>;
type OwnerV1 = ProgramDispatchOwnerV1;

/** 📦️ Preserves actual guest output only after the input has settled successfully. */
export function programInputResultV1(outcome: InputOutcomeV1, output: unknown): InputOutcomeV1 {
  return outcome.kind === "applied" && output !== undefined ? { ...outcome, output } : outcome;
}

/** 🏁️ Uses actual terminal job output instead of its initial admission token. */
export function settledProgramOutputV1(immediate: unknown, pending: boolean, completion: Readonly<{ terminalOutput?: unknown }> | null): unknown {
  return pending ? completion?.terminalOutput : immediate;
}

/** 🧲️ The verb id of an input: the addressed command's id, else the action id — what shell-owned special cases and example switching key on. */
export function programVerbV1(action: Pick<ShellInputActionV1, "action" | "commandAddress">): string {
  return action.commandAddress?.commandId ?? action.action;
}

/** 🧭️ The ONE place a surface dispatch without `commandAddress` whose id is a declared command of the target program (active mode, then app, then plugin) gains that address; every surface (panel row, inspector, canvas, context menu, drop, MCP agent route, keybinding) then goes through the typed command port. */
export function withDeclaredCommandAddressV1<A extends Pick<ShellInputActionV1, "action" | "commandAddress">>(action: A, target: CommandResolutionTargetV1): A {
  if (action.commandAddress) return action;
  const commandAddress = resolveProgramCommandAddressV1(target, action.action);
  return commandAddress && commandAddress.owner !== "os" ? { ...action, commandAddress: commandAddress as NonNullable<ShellInputActionV1["commandAddress"]> } : action;
}

/** 🪪️ Resolves a command only against the addressed program's declarations. */
export function declaredProgramCommandV1(action: Pick<ShellInputActionV1, "commandAddress">, target: OwnerV1): CommandV1 | null {
  const address = action.commandAddress;
  if (!address) return null;
  const owner = address.owner;
  if ("plugin" in owner) return owner.plugin.pluginId === target.pluginId ? target.pluginCommands?.find(command => command.id === address.commandId) ?? null : null;
  const scoped = "mode" in owner ? owner.mode : owner.app;
  if (scoped.pluginId !== target.pluginId || scoped.appId !== target.app.id) return null;
  const commands = "mode" in owner ? target.app.modes?.find(mode => mode.id === owner.mode.modeId)?.commands : target.app.commands;
  return commands?.find(command => command.id === address.commandId) ?? null;
}

/** 🚀️ Calls the actual action or command port with the same view and causal dispatch authority. */
export function invokeProgramInputV1<T, V, D>(plugin: Readonly<{ handleAction: (instanceId: number, invocation: string, view: V, dispatch: D) => Promise<T>; handleCommand?: (instanceId: number, invocation: string, view: V, dispatch: D) => Promise<T> }>, instanceId: number, action: ShellInputActionV1, actionInvocation: () => string, view: V, dispatch: D): Promise<T> {
  if (!action.commandAddress) return plugin.handleAction(instanceId, actionInvocation(), view, dispatch);
  if (!plugin.handleCommand) return Promise.reject(new Error("program exposes no typed command port"));
  return plugin.handleCommand(instanceId, JSON.stringify({ address: action.commandAddress, arguments: action.args ?? {} }), view, dispatch);
}

/** 🖼️ Projects shell window coordinates into their owned guest context and preserves actual surface authority. */
export function ownedCallerViewContextV1(caller: ResolvedPluginViewState, retained: PluginViewState, spawnedId: string | null, spawnedIds: readonly string[]): ResolvedPluginViewState | null {
  let actual: ResolvedPluginViewState;
  try { actual = parseResolvedPluginViewState(retained); } catch { return null; }
  const ids = [caller.windowId, caller.focusedWindowId, ...(caller.windowInstances ?? []).map(window => window.id), ...Object.keys(caller.activeUtilityByWindowId ?? {}), ...Object.keys(caller.toolRunTraceCursorByWindowId ?? {})].filter((id): id is string => id !== undefined);
  if (ids.some(id => { const owner = spawnedIdOfWindowInstanceV1(id, spawnedIds); return owner !== null && owner !== spawnedId; })) return null;
  const guestId = (id: string): string => guestWindowIdV1(id, spawnedIds) ?? id;
  const { recentWindowIds: _callerRecentWindowIds, ...callerView } = caller;
  const normalized: ResolvedPluginViewState = {
    ...callerView,
    ...(caller.windowId === undefined ? {} : { windowId: guestId(caller.windowId) }),
    ...(caller.focusedWindowId === undefined ? {} : { focusedWindowId: guestId(caller.focusedWindowId) }),
    ...(caller.windowInstances === undefined ? {} : { windowInstances: caller.windowInstances.map(window => ({ ...window, id: guestId(window.id) })) }),
    ...(caller.activeUtilityByWindowId === undefined ? {} : { activeUtilityByWindowId: Object.fromEntries(Object.entries(caller.activeUtilityByWindowId).map(([id, utility]) => [guestId(id), utility])) }),
    ...(caller.toolRunTraceCursorByWindowId === undefined ? {} : { toolRunTraceCursorByWindowId: Object.fromEntries(Object.entries(caller.toolRunTraceCursorByWindowId).map(([id, cursor]) => [guestId(id), cursor])) }),
  };
  const ownWindow = (id: string): boolean => (actual.windowInstances ?? []).some(window => window.id === id);
  if (normalized.focusedWindowId !== undefined && !ownWindow(normalized.focusedWindowId)
    || Object.keys(normalized.activeUtilityByWindowId ?? {}).some(id => !ownWindow(id))
    || Object.keys(normalized.toolRunTraceCursorByWindowId ?? {}).some(id => !ownWindow(id))
    || normalized.windowId !== undefined && normalized.windowId !== actual.windowId
    || normalized.activeModeId !== undefined && normalized.activeModeId !== actual.activeModeId
    || normalized.activeWindowKindId !== undefined && normalized.activeWindowKindId !== actual.activeWindowKindId
    || normalized.sessionIdentity !== undefined && JSON.stringify(normalized.sessionIdentity) !== JSON.stringify(actual.sessionIdentity)
    || (normalized.windowInstances ?? []).some(window => !(actual.windowInstances ?? []).some(owned => owned.id === window.id && owned.windowKindId === window.windowKindId))) return null;
  return {
    ...actual,
    ...normalized,
    sessionIdentity: actual.sessionIdentity,
    windowInstances: actual.windowInstances,
    activeToolId: actual.activeToolId,
    activeUtilityByWindowId: actual.activeUtilityByWindowId,
    activeUtilityId: actual.activeUtilityId,
  };
}

/** 🐚️ Whether the shell, never the program, performs the document transfer verb of an input: a surface that dispatched it as an action (the program declares it among its actions) or as a declared command; an undeclared command address is refused by the funnel instead. */
export function shellPerformsDocumentTransferV1(action: Pick<ShellInputActionV1, "action" | "commandAddress">, target: OwnerV1): boolean {
  const verb = programVerbV1(action);
  return (verb === "exportArtifactDocument" || verb === "importArtifactDocument") && (!action.commandAddress || declaredProgramCommandV1(action, target) !== null);
}

/** 📂️ Accepts natural-file transfers declared by the target surface or addressed to its command. */
export function shellPerformsNaturalFileTransferV1(action: Pick<ShellInputActionV1, "action" | "commandAddress">, target: OwnerV1 & Readonly<{ app: OwnerV1["app"] & Readonly<{ actions?: readonly CommandV1[]; windowKinds?: readonly Readonly<{ actions?: readonly CommandV1[] }>[] }> }>): boolean {
  const verb = programVerbV1(action);
  if (verb !== SAVE_ARTIFACT_FILE_ACTION_ID && verb !== OPEN_ARTIFACT_FILE_ACTION_ID) return false;
  if (action.commandAddress) return declaredProgramCommandV1(action, target) !== null;
  return (target.app.actions ?? []).some(entry => entry.id === verb) || (target.app.windowKinds ?? []).some(kind => (kind.actions ?? []).some(entry => entry.id === verb));
}

/** 📇️ Whether a verb hands the whole document to the shell, which the command history then has to be told about. */
export function isShellTransferVerbV1(verb: string): boolean {
  return [EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID].includes(verb);
}

/** 🖼️ Identifies media exports owned by the shell input funnel. */
export function isShellMediaExportV1(verb: string): boolean {
  return verb === EXPORT_MEDIA_FILE_ACTION_ID || verb === EXPORT_SNAPSHOT_FILE_ACTION_ID;
}

/** 🚢️ Performs the document transfer verb the shell itself owns for a declared program command (document archive export and import, natural file save and open) and tells whether the verb was one of them. */
export function performShellOwnedTransferV1(verb: string, transfer: Readonly<{ exportDocumentArchive: () => unknown; importDocumentArchive: () => unknown; saveNaturalFile: () => unknown; openNaturalFile: (dropped?: File, bind?: NaturalBindV1 | null) => unknown }>, args?: unknown): boolean {
  switch (verb) {
    case EXPORT_ARTIFACT_DOCUMENT_ACTION_ID:
      void transfer.exportDocumentArchive();
      return true;
    case IMPORT_ARTIFACT_DOCUMENT_ACTION_ID:
      void transfer.importDocumentArchive();
      return true;
    case SAVE_ARTIFACT_FILE_ACTION_ID:
      void transfer.saveNaturalFile();
      return true;
    case OPEN_ARTIFACT_FILE_ACTION_ID:
      void transfer.openNaturalFile(undefined, naturalBindV1(args));
      return true;
    default:
      return false;
  }
}

/** 🎯️ The program that owns a dispatch, the remote undo route and the dispatched view state of the input funnel.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}: each function is one stage of the shell input funnel (`onAction`), moved verbatim. */
import { directorySessionAuthorityIsCurrentV1 } from "@semio-tech/framework/directory/session-refresh";
import { CLEAR_SELECTION_ACTION_ID, SET_ACTIVE_TOOL_ACTION_ID } from "@semio-tech/framework";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { focusedProgramKeyV1, programHistoryKeyV1, programHistoryProjectionV1, spawnedProgramViewStateV1, spawnedIdOfWindowInstanceV1, windowProgramGoneV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { inputActionWindowV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { type ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ViewModel } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { mountedProgramV1, presentWindowIdV1, programUtilitiesV1 } from "../🎯️program-of-window/🟦️.ts";
import { shellHistoryUndoRouteV1 } from "../../../🪪️host-bootstrap/🟦️.tsx";
import { liveNoteTargetV1, type SealedInstanceLedgerV1 } from "../../../🔀️surface-switch/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";
import { NOTE_SHELL_COMMAND_ACTION_ID } from "../../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";

/**
 * 🧲️ Resolves the spawned program that owns a dispatch from its controller and its window.
 *
 * Typed commands follow their declared owner and tools follow their app controller.
 * Focus may disambiguate instances of that app.
 *
 * 🪟️ A WINDOW-scoped dispatch belongs to the program that owns that window, whatever
 * controller raised it. Shell chrome (the navbar's history verbs, a keybinding, a panel row)
 * raises actions with the SESSION's controller id while the active window belongs to a
 * spawned program — measured on the live `s` host as
 * `noteShellCommand refused: view-state-unresolved (user window=space-2::s-workflow)`, because
 * the host app has no window by that name. This is the "panel actions dispatch in the ACTIVE
 * window" rule, stated once for every route below instead of per call site.
 */
export function resolveDispatchTarget({ hostMode, panel, loadedPlugins, activeWindowIdRef, spawnedIdsRef, contributorInstancesRef, session, action }: Pick<ShellCoreAfterShellUriAndDocuments, "hostMode" | "panel" | "loadedPlugins" | "activeWindowIdRef" | "spawnedIdsRef" | "contributorInstancesRef"> & {
  readonly session: ActiveSession;
  readonly action: ShellInputActionV1;
}) {
  /** 🪟️ Which spawned instance this dispatch belongs to — `null` for the session's own app. It
   * decides BOTH the target instance and the host↔guest window-id translation below. */
  let targetSpawnedId: string | null = null;
  const captured = action.targetProgram;
  if (captured !== undefined) {
    const ownsWindow = (id: string) => !windowProgramGoneV1(id, spawnedIdsRef.current) && spawnedIdOfWindowInstanceV1(id, spawnedIdsRef.current) === captured.spawnedId;
    const issuedWindowId = action.shortcutWindow ? action.shortcutWindow.id : action.commandAddress ? null : action.provenance?.windowId;
    const foreign = issuedWindowId != null && !ownsWindow(issuedWindowId);
    const toolWindow = !action.shortcutWindow && !action.commandAddress && action.action === SET_ACTIVE_TOOL_ACTION_ID
      ? inputActionWindowV1(action, activeWindowIdRef.current)
      : null;
    const hostWindowId = issuedWindowId ?? (toolWindow !== null && ownsWindow(toolWindow) ? toolWindow : undefined);
    const matches = (entry: { pluginId: string; instanceId: number; appId: string }) => entry.pluginId === captured.pluginId && entry.instanceId === captured.instanceId && entry.appId === captured.appId;
    if (captured.spawnedId === null) {
      const targetMissing = foreign || !matches({ pluginId: session.pluginId, instanceId: session.instanceId, appId: session.app.id }) || session.app.controllerId !== action.controllerId;
      return { targetSession: session, hostWindowId, targetSpawnedId, targetContributor: undefined, targetMissing };
    }
    const spawned = hostMode && spawnedIdsRef.current.includes(captured.spawnedId) ? panel?.spawnedApps.find(entry => entry.id === captured.spawnedId && matches(entry)) : undefined;
    const app = spawned && loadedPlugins.find(entry => entry.handle.pluginId === spawned.pluginId)?.manifest.apps.find(entry => entry.id === spawned.appId && entry.controllerId === action.controllerId);
    return { targetSession: spawned && app ? { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app) } : session, hostWindowId, targetSpawnedId: spawned && app ? spawned.id : null, targetContributor: undefined, targetMissing: foreign || !spawned || !app };
  }
  const targetContributor = [...contributorInstancesRef.current.values()].find(entry => entry.dispatchControllerId === action.controllerId && entry.instanceId !== undefined && entry.viewState !== undefined);
  const contributorApp = targetContributor === undefined ? undefined : loadedPlugins.find(entry => entry.handle.pluginId === targetContributor.pluginId)?.manifest.apps.find(app => app.id === targetContributor.appId);
  if (targetContributor && contributorApp) return {
    targetSession: { pluginId: targetContributor.pluginId, instanceId: targetContributor.instanceId!, app: contributorApp, viewState: targetContributor.viewState! },
    hostWindowId: inputActionWindowV1(action, activeWindowIdRef.current) ?? undefined,
    targetSpawnedId,
    targetContributor,
    targetMissing: false,
  };
  const owner = action.commandAddress?.owner;
  const scoped = owner && ("app" in owner ? owner.app : "mode" in owner ? owner.mode : owner.plugin);
  const appWide = !!owner || action.action === SET_ACTIVE_TOOL_ACTION_ID;
  const windowId = inputActionWindowV1(action, activeWindowIdRef.current) ?? undefined;
  const windowOwner = windowId === undefined ? null : spawnedIdOfWindowInstanceV1(windowId, spawnedIdsRef.current);
  const matches = (pluginId: string, appId: string, controllerId: string) => scoped
    ? scoped.pluginId === pluginId && (!("appId" in scoped) || scoped.appId === appId)
    : controllerId === action.controllerId;
  let targetSession = session;
  if (hostMode) {
    const candidates = panel?.spawnedApps ?? [];
    const appFor = (entry: typeof candidates[number]) => loadedPlugins.find(plugin => plugin.handle.pluginId === entry.pluginId)?.manifest.apps.find(app => app.id === entry.appId);
    const addressed = (entry: typeof candidates[number]) => matches(entry.pluginId, entry.appId, appFor(entry)?.controllerId ?? "");
    const focused = candidates.find(entry => entry.id === windowOwner);
    const spawned = focused && (!appWide || addressed(focused)) ? focused
      : matches(session.pluginId, session.app.id, session.app.controllerId) ? undefined : candidates.find(addressed);
    const app = spawned && appFor(spawned);
    if (spawned && app) {
      targetSpawnedId = spawned.id;
      targetSession = { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app) };
    }
  }
  const hostWindowId = appWide && windowOwner !== targetSpawnedId ? undefined : windowId;
  return { targetSession, hostWindowId, targetSpawnedId, targetContributor: undefined, targetMissing: false };
}

/** 🔧️ Pending presses and committed tool choices share the target program's register. */
export function dispatchProgramKey({ targetSession, targetSpawnedId }: ReturnType<typeof resolveDispatchTarget>): string {
  return focusedProgramKeyV1({ pluginId: targetSession.pluginId, appId: targetSession.app.id, instanceId: targetSession.instanceId, spawnedId: targetSpawnedId });
}

/** 🪦️ The program instance a shell-chrome input (a window note, an automatic check-in) may address, resolved exactly as the funnel resolves it but from LIVE state: `null` when the window it names belongs to a program that left the roster, or when the instance that owns it is sealed. Chrome that gets `null` emits nothing, so no input is ever addressed to a sealed instance. */
export function liveChromeTargetV1(ports: Parameters<typeof resolveDispatchTarget>[0] & Readonly<{ sealed: SealedInstanceLedgerV1 }>): ActiveSession | null {
  const { targetSession, hostWindowId, targetSpawnedId, targetMissing } = resolveDispatchTarget(ports);
  if (targetMissing) return null;
  const ids = ports.spawnedIdsRef.current;
  if (hostWindowId !== undefined && (windowProgramGoneV1(hostWindowId, ids) || spawnedIdOfWindowInstanceV1(hostWindowId, ids) !== targetSpawnedId)) return null;
  const handle = ports.loadedPlugins.find((entry) => entry.handle.pluginId === targetSession.pluginId)?.handle ?? null;
  return liveNoteTargetV1(targetSession, handle, ports.sealed);
}

/** ⏪️ Sends an undo to the mounted remote history owner when the undo route is remote. */
const NOTHING_TO_UNDO = { en: "There is nothing to undo.", de: "Es gibt nichts rückgängig zu machen." } as const;

export function routeRemoteUndo({ say, inferenceHistoryByRuntimeKeyRef, openDocumentSessionsRef, historyStore, historyOrderByProgramRef, verifiedSessionAuthorityRef, ensureBackboneWorker, targetSession, documentActorOwnsHistory, refuse, applied }: Pick<ShellCoreAfterShellUriAndDocuments, "inferenceHistoryByRuntimeKeyRef" | "openDocumentSessionsRef" | "historyStore" | "historyOrderByProgramRef" | "verifiedSessionAuthorityRef" | "ensureBackboneWorker"> & {
  readonly documentActorOwnsHistory: boolean;
  readonly say: (text: Readonly<Record<"en" | "de", string>>) => void;
  readonly targetSession: ActiveSession;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}) {
  const mounted = Object.entries(inferenceHistoryByRuntimeKeyRef.current).filter(([runtimeKey, history]) => {
    const document = openDocumentSessionsRef.current.get(runtimeKey);
    return document?.session.pluginId === targetSession.pluginId && document.session.instanceId === targetSession.instanceId && document.clientInstanceId === history.clientInstanceId && history.sessionInstanceId === targetSession.instanceId;
  });
  const history = mounted.length === 1 ? mounted[0]?.[1] : undefined;
  const key = programHistoryKeyV1(targetSession);
  const local = {
    canUndo: programHistoryProjectionV1(historyStore.get(), key, EMPTY_SHELL_HISTORY_PROJECTION_V1).canUndo,
    order: historyOrderByProgramRef.current.get(key) ?? 0,
  };
  const route = shellHistoryUndoRouteV1(history ? { ...history.status, order: history.order } : null, local);
  if (route === "blocked" && !documentActorOwnsHistory) {
    say(NOTHING_TO_UNDO);
    return refuse("dispatch-failed", "undo route blocked: nothing to undo", true);
  }
  if (route === "remote" && history) {
    if (!directorySessionAuthorityIsCurrentV1(history.authority, verifiedSessionAuthorityRef.current)) return refuse("owner-mismatch", "undo: directory session authority is not current");
    ensureBackboneWorker().postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: history.owner, serviceId: history.serviceId, action: "undo", operationEpoch: history.historyEpoch, payload: { historyEpoch: history.historyEpoch, clientInstanceId: history.clientInstanceId, scope: history.scope } }) });
    return applied();
  }
}

/** 🧮️ Builds the guest window id, the declared instances and the view state projection a dispatch carries. The scroll state
 * of the trees is not part of it: only the refresh that draws a tree reads it, and the guest decodes and clones a command's
 * view state field by field, so 16 open folders took 135 ms of every command. */
export function buildDispatchViewState({ extraWindowInstancesRef, applyLeftoverInteractionView, uiLocale, uiTerminology, identityRef, activeUtilityByWindowIdRef, activeWindowIdRef, mountedWindowIds, hostWindowId, targetSpawnedId, targetSession, action, spawnedWindows }: Pick<ShellCoreAfterShellUriAndDocuments, "extraWindowInstancesRef" | "applyLeftoverInteractionView" | "uiLocale" | "uiTerminology" | "identityRef" | "activeUtilityByWindowIdRef" | "activeWindowIdRef"> & {
  readonly mountedWindowIds: ReadonlySet<string>;
  readonly hostWindowId: string | undefined;
  readonly targetSpawnedId: string | null;
  readonly targetSession: ActiveSession;
  readonly action: ShellInputActionV1;
  readonly spawnedWindows: readonly { readonly id: string; readonly windowKindId: string; readonly bodyKey: string }[] | null;
}) {
  const program = mountedProgramV1({ session: targetSession, spawnedId: targetSpawnedId, spawnedWindows, extraInstances: extraWindowInstancesRef.current, mountedWindowIds });
  const focusedWindowId = presentWindowIdV1(undefined, program.windows, activeWindowIdRef.current ?? undefined, program.hostId);
  const dispatchWindowId = presentWindowIdV1(hostWindowId, program.windows, undefined, program.hostId);
  if (action.action === CLEAR_SELECTION_ACTION_ID && (hostWindowId === undefined || dispatchWindowId)) {
    applyLeftoverInteractionView({ interactionView: { selectedIds: [], selectionCleared: true } }, hostWindowId, targetSession);
  }
  const { treeWindows: _treeWindows, treeViewportRows: _treeViewportRows, ...sessionViewState } = targetSession.viewState;
  const baseDispatchViewState: ViewModel = {
    ...sessionViewState,
    locale: uiLocale,
    terminology: uiTerminology,
    sessionIdentity: identityRef.current ? { userId: identityRef.current.userId, displayName: identityRef.current.displayName } : undefined,
    windowInstances: program.windows.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
    activeUtilityByWindowId: programUtilitiesV1(program, activeUtilityByWindowIdRef.current),
    focusedWindowId,
  };
  return { baseDispatchViewState, dispatchWindowId, dispatchExtraInstances: program.extraInstances };
}

/** 🪟️ What becomes of an input for a program that has windows but shows none: a program only answers from a window, so a shell
 * note is left out and anything else is refused in words. Typed commands and extension actors need no window.
 * @see ../../🧪️tests/🟦️.test.ts */
export function windowlessInputV1(input: Readonly<{ action: string; commandAddressed: boolean; contributor: boolean; windowKinds: number; openWindows: number }>): "send" | "drop" | "refuse" {
  if (input.contributor || input.commandAddressed || input.windowKinds === 0 || input.openWindows > 0) return "send";
  return input.action === NOTE_SHELL_COMMAND_ACTION_ID ? "drop" : "refuse";
}


/** 🎯️ The program that owns a dispatch, the remote undo route and the dispatched view state of the input funnel.
 *
 * 🧱️ Child module of {@link ../../🟦️.ts | useShellActions}: each function is one stage of the shell input funnel (`onAction`), moved verbatim. */
import { directorySessionAuthorityIsCurrentV1 } from "@semio-tech/framework/directory/session-refresh";
import { CLEAR_SELECTION_ACTION_ID } from "@semio-tech/framework";
import { encodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { spawnedProgramViewStateV1, guestActiveUtilityByWindowIdV1, guestWindowIdV1, spawnedWindowInstanceIdV1, spawnedIdOfWindowInstanceV1, windowProgramGoneV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { inputActionWindowV1, type InputCommitReceiptV1, type InputDiagnosticV1, type InputDraftDispositionV1, type InputOutcomeV1, type InputRefusalReasonV1, type ShellInputActionV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { type ActiveSession } from "../../../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { ViewModel } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { mountedFocusWindowId, sessionWindowInstances } from "../../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { shellHistoryUndoRouteV1 } from "../../../🪪️host-bootstrap/🟦️.tsx";
import { liveNoteTargetV1, type SealedInstanceLedgerV1 } from "../../../🔀️surface-switch/🟦️.ts";
import type { ShellCoreAfterShellUriAndDocuments } from "../../../🗄️shell-uri-documents/🟦️.ts";
import { NOTE_SHELL_COMMAND_ACTION_ID } from "../../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";

/**
 * 🧲️ Resolves the spawned program that owns a dispatch from its controller and its window.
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
  const targetContributor = [...contributorInstancesRef.current.values()].find(entry => entry.dispatchControllerId === action.controllerId && entry.instanceId !== undefined && entry.viewState !== undefined);
  const contributorApp = targetContributor === undefined ? undefined : loadedPlugins.find(entry => entry.handle.pluginId === targetContributor.pluginId)?.manifest.apps.find(app => app.id === targetContributor.appId);
  if (targetContributor && contributorApp) return {
    targetSession: { pluginId: targetContributor.pluginId, instanceId: targetContributor.instanceId!, app: contributorApp, viewState: targetContributor.viewState! },
    hostWindowId: inputActionWindowV1(action, activeWindowIdRef.current) ?? undefined,
    targetSpawnedId,
    targetContributor,
  };
  let targetSession =
    hostMode && action.controllerId !== session.app.controllerId
      ? (() => {
          const spawned = panel?.spawnedApps.find((entry) => {
            const app = loadedPlugins.find((p) => p.handle.pluginId === entry.pluginId)?.manifest.apps.find((a) => a.id === entry.appId);
            return app?.controllerId === action.controllerId;
          });
          if (!spawned) return session;
          const app = loadedPlugins.find((p) => p.handle.pluginId === spawned.pluginId)?.manifest.apps.find((a) => a.id === spawned.appId);
          if (!app) return session;
          targetSpawnedId = spawned.id;
          return { pluginId: spawned.pluginId, instanceId: spawned.instanceId, app, viewState: spawnedProgramViewStateV1(session.viewState, app) };
        })()
      : session;
  /** 🧷️ The window id in the SHELL's namespace — what the canvas, the utility map and the
   * leftover-overlay lane are keyed by. */
  const hostWindowId = inputActionWindowV1(action, activeWindowIdRef.current) ?? undefined;
  if (hostMode && hostWindowId !== undefined) {
    const windowOwnerId = spawnedIdOfWindowInstanceV1(hostWindowId, spawnedIdsRef.current);
    if (windowOwnerId !== null && windowOwnerId !== targetSpawnedId) {
      const owner = panel?.spawnedApps.find((entry) => entry.id === windowOwnerId);
      const ownerApp = owner ? loadedPlugins.find((entry) => entry.handle.pluginId === owner.pluginId)?.manifest.apps.find((candidate) => candidate.id === owner.appId) : undefined;
      if (owner && ownerApp) {
        targetSpawnedId = owner.id;
        targetSession = { pluginId: owner.pluginId, instanceId: owner.instanceId, app: ownerApp, viewState: spawnedProgramViewStateV1(session.viewState, ownerApp) };
      }
    }
  }
  return { targetSession, hostWindowId, targetSpawnedId, targetContributor: undefined };
}

/** 🪦️ The program instance a shell-chrome input (a window note, an automatic check-in) may address, resolved exactly as the funnel resolves it but from LIVE state: `null` when the window it names belongs to a program that left the roster, or when the instance that owns it is sealed. Chrome that gets `null` emits nothing, so no input is ever addressed to a sealed instance. */
export function liveChromeTargetV1(ports: Parameters<typeof resolveDispatchTarget>[0] & Readonly<{ sealed: SealedInstanceLedgerV1 }>): ActiveSession | null {
  const { targetSession, hostWindowId } = resolveDispatchTarget(ports);
  if (hostWindowId !== undefined && windowProgramGoneV1(hostWindowId, ports.spawnedIdsRef.current)) return null;
  const handle = ports.loadedPlugins.find((entry) => entry.handle.pluginId === targetSession.pluginId)?.handle ?? null;
  return liveNoteTargetV1(targetSession, handle, ports.sealed);
}

/** ⏪️ Sends an undo to the mounted remote history owner when the undo route is remote. */
const NOTHING_TO_UNDO = { en: "There is nothing to undo.", de: "Es gibt nichts rückgängig zu machen." } as const;

export function routeRemoteUndo({ say, inferenceHistoryByRuntimeKeyRef, openDocumentSessionsRef, historyCanUndo, localHistoryOrderRef, verifiedSessionAuthorityRef, ensureBackboneWorker, action, targetSession, documentActorOwnsHistory, refuse, applied }: Pick<ShellCoreAfterShellUriAndDocuments, "inferenceHistoryByRuntimeKeyRef" | "openDocumentSessionsRef" | "historyCanUndo" | "localHistoryOrderRef" | "verifiedSessionAuthorityRef" | "ensureBackboneWorker"> & {
  readonly action: ShellInputActionV1;
  readonly documentActorOwnsHistory: boolean;
  readonly say: (text: Readonly<Record<"en" | "de", string>>) => void;
  readonly targetSession: ActiveSession;
  readonly refuse: (reason: InputRefusalReasonV1, detail?: string, alreadyNotified?: boolean, diagnostic?: InputDiagnosticV1, draftDisposition?: InputDraftDispositionV1) => InputOutcomeV1;
  readonly applied: (commit?: InputCommitReceiptV1) => InputOutcomeV1;
}) {
  if (action.action === "undo") {
    const mounted = Object.entries(inferenceHistoryByRuntimeKeyRef.current).filter(([runtimeKey, history]) => {
      const document = openDocumentSessionsRef.current.get(runtimeKey);
      return document?.session.pluginId === targetSession.pluginId && document.session.instanceId === targetSession.instanceId && document.clientInstanceId === history.clientInstanceId && history.sessionInstanceId === targetSession.instanceId;
    });
    const remote = mounted.length === 1 ? mounted[0] : undefined;
    const route = shellHistoryUndoRouteV1(remote?.[1] === undefined ? null : { ...remote[1].status, order: remote[1].order }, { canUndo: historyCanUndo, order: localHistoryOrderRef.current });
    if (route === "blocked" && !documentActorOwnsHistory) {
      say(NOTHING_TO_UNDO);
      return refuse("dispatch-failed", "undo route blocked: nothing to undo", true);
    }
    if (route === "remote") {
      const history = remote![1];
      if (!directorySessionAuthorityIsCurrentV1(history.authority, verifiedSessionAuthorityRef.current)) return refuse("owner-mismatch", "undo: directory session authority is not current");
      ensureBackboneWorker().postMessage({ wire: encodeBackboneWorkerRequest({ kind: "service-operation", owner: history.owner, serviceId: history.serviceId, action: "undo", operationEpoch: history.historyEpoch, payload: { historyEpoch: history.historyEpoch, clientInstanceId: history.clientInstanceId, scope: history.scope } }) });
      return applied();
    }
  }
}

/** 🧮️ Builds the guest window id, the declared instances and the view state projection a dispatch carries. The scroll state
 * of the trees is not part of it: only the refresh that draws a tree reads it, and the guest decodes and clones a command's
 * view state field by field, so 16 open folders took 135 ms of every command. */
export function buildDispatchViewState({ spawnedIdsRef, extraWindowInstancesRef, applyLeftoverInteractionView, uiLocale, uiTerminology, identityRef, activeUtilityByWindowIdRef, activeWindowIdRef, mountedWindowIds, hostWindowId, targetSpawnedId, targetSession, action, spawnedWindows }: Pick<ShellCoreAfterShellUriAndDocuments, "spawnedIdsRef" | "extraWindowInstancesRef" | "applyLeftoverInteractionView" | "uiLocale" | "uiTerminology" | "identityRef" | "activeUtilityByWindowIdRef" | "activeWindowIdRef"> & {
  readonly mountedWindowIds: ReadonlySet<string>;
  readonly hostWindowId: string | undefined;
  readonly targetSpawnedId: string | null;
  readonly targetSession: ActiveSession;
  readonly action: ShellInputActionV1;
  readonly spawnedWindows: readonly { readonly id: string; readonly windowKindId: string; readonly bodyKey: string }[] | null;
}) {
  /** 🔗️ The window id the GUEST knows. A spawned instance owns exactly one set of windows, so
   * its instance ids are its window KIND ids; the `${spawnedId}::` namespace is the shell's.
   * Without this strip the guest is addressed at a window it never declared and
   * `undeclaredActionDiagnostic` drops the action — the shape that made every foreign-kind verb
   * unreachable inside `s` (`🪟️spawned-program`). */
  const dispatchWindowId = guestWindowIdV1(hostWindowId, spawnedIdsRef.current);
  const dispatchExtraInstances = targetSpawnedId === null ? extraWindowInstancesRef.current : (spawnedWindows ?? []).filter(instance => instance.id !== instance.windowKindId);
  if (action.action === CLEAR_SELECTION_ACTION_ID) applyLeftoverInteractionView({ interactionView: { selectedIds: [], selectionCleared: true } }, hostWindowId);
  const liveInstances = (targetSpawnedId === null ? sessionWindowInstances(targetSession.app, dispatchExtraInstances) : spawnedWindows ?? [])
    .filter((instance) => mountedWindowIds.has(targetSpawnedId === null ? instance.id : spawnedWindowInstanceIdV1(targetSpawnedId, instance.id)));
  const { treeWindows: _treeWindows, treeViewportRows: _treeViewportRows, ...sessionViewState } = targetSession.viewState;
  const baseDispatchViewState: ViewModel = {
    ...sessionViewState,
    locale: uiLocale,
    terminology: uiTerminology,
    sessionIdentity: identityRef.current ? { userId: identityRef.current.userId, displayName: identityRef.current.displayName } : undefined,
    windowInstances: liveInstances.map((instance) => ({ id: instance.id, windowKindId: instance.windowKindId })),
    activeUtilityByWindowId: guestActiveUtilityByWindowIdV1(activeUtilityByWindowIdRef.current, targetSpawnedId, spawnedIdsRef.current),
    focusedWindowId: mountedFocusWindowId(liveInstances, guestWindowIdV1(activeWindowIdRef.current, spawnedIdsRef.current)),
  };
  return { baseDispatchViewState, dispatchWindowId, dispatchExtraInstances };
}

/** 🎯️ The window an input acts in. A window that is no longer open counts as none, and an input that names none acts in
 * the focused window or else the first open one.
 * @see ../../🧪️tests/🟦️.test.ts */
export function presentWindowIdV1(named: string | undefined, open: readonly Readonly<{ id: string }>[], focused: string | undefined): string | undefined {
  return open.some((window) => window.id === named) ? named : focused ?? open[0]?.id;
}

/** 🪟️ What becomes of an input for a program that has windows but shows none: a program only answers from a window, so a shell
 * note is left out and anything else is refused in words. Typed commands and extension actors need no window.
 * @see ../../🧪️tests/🟦️.test.ts */
export function windowlessInputV1(input: Readonly<{ action: string; commandAddressed: boolean; contributor: boolean; windowKinds: number; openWindows: number }>): "send" | "drop" | "refuse" {
  if (input.contributor || input.commandAddressed || input.windowKinds === 0 || input.openWindows > 0) return "send";
  return input.action === NOTE_SHELL_COMMAND_ACTION_ID ? "drop" : "refuse";
}


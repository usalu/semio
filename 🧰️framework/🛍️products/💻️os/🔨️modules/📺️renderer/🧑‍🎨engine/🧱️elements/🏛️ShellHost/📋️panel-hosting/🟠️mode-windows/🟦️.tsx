/** 🟠️ The mode windows phase of usePanelHosting. */
import { PendingPictureWindowV1 } from "../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import { windowInputReadersV1 } from "../🖱️input-registers/🟦️.ts";
import { focusedProgramKeyV1 } from "../../🪟️spawned-program/🟦️.ts";
import { windowOwnedDispatchV1 } from "../../🎯️input-ledger/🟦️.ts";
import { mountedWindowDocumentV1, spawnedWindowTabIdentityAttributesV1, windowIdentityAttributesV1 } from "../🪪️window-identity/🟦️.ts";
import type { ShellCoreAfterDockAssembly } from "../../🏗️dock-assembly/🟦️.ts";
import { CurrentDocumentUnsavedMarker } from "../../🚪️close-guard/🟦️.tsx";
import { type CSSProperties, useLayoutEffect, useMemo, useState } from "../../../⚛️react-port/🟦️.ts";
import { type AppDefinition, type LocalizedLabel } from "@semio-tech/framework";
import { spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import { childElementId, ChromeAwareWindowScrollSurface, type ModeWindowDescriptor, WindowBodySkeleton } from "@semio-tech/ui-react";
import { surfaceContentLayout } from "../../../🗣️Interpreter/🖼️surface-views/content-layout";
import { InteractionSelectionContextV1, interactionSelectionPortV1 } from "../../../🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { interactionSelectionIdsV1 } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { InterpretedUiNode } from "../../../🗣️Interpreter/🟦️.tsx";
import { TreeWindowContext } from "../../../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { MediaTransportOwnerScope } from "../../../🎬️MediaTransportHost/🔗️owner-scope/🟦️.tsx";
import type { MediaTransportOwnerV1 } from "@semio-tech/framework-os/modules/renderer/engine/media/lifecycle";
import { ShellFaultBoundary } from "../../../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { KeptViewDocumentContext } from "../../../💾️kept-view/🟦️.ts";
import { useKeptPaneFoldsV1 } from "../../🪟️pane-folds/🟦️.ts";
import { allowsWorld3dCameraSync, allowsWorld3dHoverSync, World3dCameraSyncContext, World3dHoverSyncContext, World3dWindowViewStoreContext } from "../../../🌐️World3dHost/🪟️window-view-store/🟦️.tsx";
import { allowsCanvas2dCameraSync, Canvas2dCameraSyncContext, Canvas2dWindowInputContext, resolveCanvas2dWindowInput } from "../../../📐️Canvas2dHost/📷️camera-owner/🟦️.ts";
import { wireLabel, WindowInstanceIdContext, WindowProgramIdContext, windowProgramIdV1 } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { appBreadcrumb, appWindowLabel, resolveAppBreadcrumb, resolveFrameworkLayoutSeed, resolveWindowEngagement, spawnedWindowChromeForKind, windowEngagementToSearchSpec, otherWindowToolCommandsV1, toolNamesV1, windowSearchCommandsV1, windowEngagementToSpec } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { introductionTargetsWindow } from "../../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { resolveAppLabel, resolveManifestLabel, shellLabel } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { resolveUtilityNodes } from "../../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import { utilityBarNode } from "../../../🛠️ShellHelpers/🪟️window-panes/🪛️utility-bar-options/🟦️.tsx";
import { windowActionPaneNode, type ActionPaneSlice } from "../../../🛠️ShellHelpers/🪟️window-panes/🟦️.tsx";
import { windowMeasuresChrome } from "../../../🛠️ShellHelpers/🪟️window-panes/🎚️window-measures/🟦️.tsx";
import { WindowFaultStatus } from "../../🎚️shell-model/🟦️.tsx";
import { windowHostEventHandlersV1 } from "../../📨️window-invocation/🟦️.ts";
import { PENDING_WINDOW_UI_NODE, withLocalizedWindowKindLabels } from "../../🧱️built-node-stores/🟦️.ts";
import type { useBrandState } from "../🔶️brand/🟦️.tsx";
import { createWindowDescriptorCacheV1 } from "./♻️descriptor-cache/🟦️.ts";
import { browserXlsxDraftQuery, mountedXlsxDraftQuery } from "./draft-query.ts";
import { actorArgumentOptions, argumentOptionsScope, mountedArgumentOptions } from "./argument-options.tsx";

/** 🖐️ Whether an armed utility or tool may hold an open gesture; a selection one never does. */
const armedForGesture = (armed: string | null | undefined): boolean => !!armed && !armed.startsWith("select");

/** 🟡 Builds modeWindows of usePanelHosting. */
export function useModeWindows({ scope, programInteractions, focusedModeId, utilityRegisterCell, toolRegisters, searchWindows, commandSearchItems, openDocumentSessionsRef, session, loadedPlugins, actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, activeUtilityByWindowId, introductionActionWindowSegment, actionPaneFoldedByWindowId, introductionUtilityWindowId, introductionMeasureWindowId, dispatch, hostMode, activeSpawnedEntry, activeSpawnedApp, focusedSpawnedId, world3dWindowViewRegistry, appLabelsOverlay, uiTerminology, uiLocale, spawnedWindowEngagements, spawnedWindowMeasures, onActionStable, utilityGenerationFor, spawnedWindowActivityByWindowId, builtNodeStoreCacheRef, windowIconsById, timeTravelIndicator, introductionUtilityId, localPrograms, selectedSpaceArtifactKinds, onIntentStable, spawnedWindowFaults, currentBrowserActorUi, builtNodeStoreFor, windowMeasuresByWindowId, windowEngagementsByWindowId, windowTitlesById, windowUiByWindowId, primaryWorld3dOwner, world3dWindowViews, instanceFault, windowTreeContext, currentLocalDocumentOwner, currentDocumentRuntimeKey, onBrowserActorIntent, extraWindowInstances, registerRevision, browserActorUiVersion, panel, spawnedWorkspacesRef, spawnedWorkspaceGeneration }: Pick<ShellCoreAfterDockAssembly, "programInteractions" | "scope" | "focusedModeId" | "utilityRegisterCell" | "toolRegisters"> & Pick<ReturnType<typeof useBrandState>, "session" | "loadedPlugins" | "actionPaneExpandedByWindowId" | "actionPaneStagedArgsByKey" | "activeUtilityByWindowId" | "introductionActionWindowSegment" | "actionPaneFoldedByWindowId" | "introductionUtilityWindowId" | "introductionMeasureWindowId" | "dispatch" | "hostMode" | "activeSpawnedEntry" | "activeSpawnedApp" | "focusedSpawnedId" | "world3dWindowViewRegistry" | "appLabelsOverlay" | "uiTerminology" | "uiLocale" | "spawnedWindowEngagements" | "spawnedWindowMeasures" | "onActionStable" | "utilityGenerationFor" | "spawnedWindowActivityByWindowId" | "builtNodeStoreCacheRef" | "windowIconsById" | "timeTravelIndicator" | "introductionUtilityId" | "localPrograms" | "selectedSpaceArtifactKinds" | "onIntentStable" | "spawnedWindowFaults" | "currentBrowserActorUi" | "builtNodeStoreFor" | "windowMeasuresByWindowId" | "windowEngagementsByWindowId" | "windowTitlesById" | "windowUiByWindowId" | "primaryWorld3dOwner" | "world3dWindowViews" | "instanceFault" | "windowTreeContext" | "currentLocalDocumentOwner" | "currentDocumentRuntimeKey" | "onBrowserActorIntent" | "extraWindowInstances" | "registerRevision" | "browserActorUiVersion" | "panel"> & Pick<ShellCoreAfterDockAssembly, "openDocumentSessionsRef" | "spawnedWorkspacesRef"> & { readonly spawnedWorkspaceGeneration: number | null } & { readonly searchWindows: ReadonlyMap<string, AppDefinition["windowKinds"][number]>; readonly commandSearchItems: Parameters<typeof windowSearchCommandsV1>[0] }) {
  const gestureRoot = scope.rootRef;
  const primaryDocument = session === null ? null : mountedWindowDocumentV1(openDocumentSessionsRef.current, { pluginId: session.pluginId, appId: session.app.id, instanceId: session.instanceId });
  const primaryScope = primaryDocument?.scope ?? null;
  const primaryDocumentKey = primaryDocument?.runtimeKey;
  const spawnedDocument = activeSpawnedEntry == null ? null : mountedWindowDocumentV1(openDocumentSessionsRef.current, activeSpawnedEntry);
  const spawnedScope = spawnedDocument?.scope ?? null;
  const [descriptorCache] = useState(() => createWindowDescriptorCacheV1<ModeWindowDescriptor>());
  const paneFolds = useKeptPaneFoldsV1(scope.storage);
  const spawnedSearch = hostMode && !!activeSpawnedEntry && !!activeSpawnedApp && focusedSpawnedId !== null;
  const engagements = spawnedSearch ? spawnedWindowEngagements : windowEngagementsByWindowId;
  const searchLifetime = useMemo(() => ({ active: false }), [
    gestureRoot, focusedModeId, session?.instanceId, session?.app, focusedSpawnedId, activeSpawnedApp,
    currentLocalDocumentOwner, currentDocumentRuntimeKey, searchWindows, engagements,
  ]);
  useLayoutEffect(() => {
    searchLifetime.active = true;
    return () => { searchLifetime.active = false; };
  }, [searchLifetime]);
  const modeWindows = useMemo((): ModeWindowDescriptor[] => {
    if (!session) return [];
    const primaryInteraction = programInteractions.forProgram(session);
    const primarySelectionPort = interactionSelectionPortV1(primaryInteraction, scope.rootRef, null);
    const primarySelection = (domain?: string) => interactionSelectionIdsV1(primaryInteraction.get(), domain);
    const ownedAction = (windowId: string) => windowOwnedDispatchV1(onActionStable, windowId);
    const cameraSync = allowsWorld3dCameraSync(session.app);
    const primaryMediaHandle = loadedPlugins.find((entry) => entry.handle.pluginId === session.pluginId)?.handle;
    const primaryMediaOwner = (windowId: string): MediaTransportOwnerV1 | null => primaryMediaHandle ? { instanceId: session.instanceId, controllerId: session.app.controllerId, windowId, port: primaryMediaHandle, apply: (action, args) => ownedAction(windowId)({ controllerId: session.app.controllerId, action, args }) } : null;
    const actionPaneSlice: ActionPaneSlice = {
      expandedByWindowId: actionPaneExpandedByWindowId, stagedArgsByKey: actionPaneStagedArgsByKey, activeUtilityByWindowId,
    };
    const actionsFoldedFor = (windowId: string, windowKindId: string = windowId) =>
      introductionTargetsWindow(windowId, windowKindId, null, introductionActionWindowSegment) ? false : (actionPaneFoldedByWindowId[windowId] ?? true);
    const paneFoldsFor = (appId: string) => (windowId: string, windowKindId: string = windowId) => ({
      measuresFolded: introductionTargetsWindow(windowId, windowKindId, introductionMeasureWindowId) ? false : paneFolds.folded(appId, windowId, "measures"),
      onMeasuresFoldedChange: (folded: boolean) => paneFolds.fold(appId, windowId, "measures", folded),
      utilityBarFolded: introductionTargetsWindow(windowId, windowKindId, introductionUtilityWindowId) ? false : paneFolds.folded(appId, windowId, "utilityBar"),
      onUtilityBarFoldedChange: (folded: boolean) => paneFolds.fold(appId, windowId, "utilityBar", folded),
    });
    const onActionsFoldedFor = (windowId: string) => (folded: boolean) => dispatch({ type: "SET_ACTION_PANE_FOLDED", windowId, value: folded });
    const cursorFor = (app: AppDefinition, windowId: string): CSSProperties | undefined => {
      const utilityId = activeUtilityByWindowId[windowId];
      const cursor = utilityId ? (app.utilities ?? []).find((utility) => utility.id === utilityId)?.cursor : undefined;
      return cursor ? { cursor } : undefined;
    };
    const searchApp = spawnedSearch ? activeSpawnedApp : session.app;
    const program = spawnedSearch ? activeSpawnedEntry : session;
    const tool = toolRegisters.forApp(focusedProgramKeyV1({ pluginId: program.pluginId, appId: searchApp.id, instanceId: program.instanceId, spawnedId: spawnedSearch ? activeSpawnedEntry.id : null }));
    const readersFor = (windowId: string) => windowInputReadersV1(utilityRegisterCell(windowId), tool);
    const gestureMayBeOpen = (windowId: string, engagement: Readonly<{ sessionActive?: boolean }> | undefined) => () =>
      engagement?.sessionActive === true || armedForGesture(utilityRegisterCell(windowId).read().value) || armedForGesture(tool.read().value);
    const mode = searchApp.modes.find(candidate => candidate.id === focusedModeId);
    const tools = (searchApp.tools ?? []).filter(tool => mode?.tools.includes(tool.id));
    const toolNames = toolNamesV1([...(searchApp.actions ?? []), ...(searchApp.commands ?? [])], tools);
    const peers = [...searchWindows].map(([windowId, kind]) => ({
      windowId,
      title: windowTitlesById[windowId] ?? resolveAppLabel(appLabelsOverlay, "windowKind", kind.id, resolveManifestLabel(kind.label as LocalizedLabel | string, uiTerminology, uiLocale)),
      engagement: resolveWindowEngagement(kind, windowId, engagements),
    }));
    const searchFor = (id: string, own: ReturnType<typeof resolveWindowEngagement>) => {
      const catalogue = searchApp.scopes?.windowCatalogue;
      const tools = catalogue ? [] : otherWindowToolCommandsV1(own, peers.filter(peer => peer.windowId !== id).map(peer => ({
        ...peer,
        run: action => {
          if (!searchLifetime.active) return;
          dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: peer.windowId });
          ownedAction(peer.windowId)(action);
        },
      })), toolNames);
      const local = ownedAction(id);
      return windowEngagementToSearchSpec(gestureRoot, own, action => {
        if (searchLifetime.active) local(action);
      }, [...windowSearchCommandsV1(commandSearchItems, id), ...tools], toolNames, Boolean(catalogue));
    };
    if (hostMode && activeSpawnedEntry && activeSpawnedApp && focusedSpawnedId !== null) {
      const spawned = activeSpawnedEntry;
      const spawnedInteraction = programInteractions.forProgram(spawned);
      const spawnedSelectionPort = interactionSelectionPortV1(spawnedInteraction, scope.rootRef, spawned.id);
      const spawnedSelection = (domain?: string) => interactionSelectionIdsV1(spawnedInteraction.get(), domain);
      const spawnedApp = activeSpawnedApp;
      const cameraSync = allowsWorld3dCameraSync(spawnedApp);
      const spawnedActorUi = currentBrowserActorUi?.sessionInstanceId === spawned.instanceId ? currentBrowserActorUi : undefined;
      const spawnedMediaHandle = loadedPlugins.find((entry) => entry.handle.pluginId === spawned.pluginId)?.handle;
      const spawnedMediaOwner = (windowId: string): MediaTransportOwnerV1 | null => spawnedMediaHandle ? { instanceId: spawned.instanceId, controllerId: spawnedApp.controllerId, windowId, port: spawnedMediaHandle, apply: (action, args) => ownedAction(windowId)({ controllerId: spawnedApp.controllerId, action, args }) } : null;
      const spawnedWorld3dViews = world3dWindowViewRegistry.scope(`${spawned.pluginId}:${spawned.appId}:${spawned.instanceId}`);
      const spawnedKindById = new Map(spawnedApp.windowKinds.map((kind) => [kind.id, kind] as const));
      const spawnedDeclaredTitles = new Map(resolveFrameworkLayoutSeed(spawnedApp.defaultLayout, withLocalizedWindowKindLabels(spawnedApp.windowKinds), appLabelsOverlay, uiTerminology, uiLocale).extraInstances.map((extra) => [extra.id, extra.title] as const));
      return (spawnedWorkspacesRef.current.read(spawned)?.windows ?? []).flatMap((guest) => {
        const kind = spawnedKindById.get(guest.windowKindId);
        return kind ? [{ guestId: guest.id, windowKind: kind }] : [];
      }).map(({ guestId, windowKind }) => {
        const windowId = spawnedWindowInstanceIdV1(spawned.id, guestId);
        const declaredTitle = spawnedDeclaredTitles.get(guestId);
        const chrome = spawnedWindowChromeForKind(gestureRoot, windowKind, windowId, spawnedWindowEngagements, spawnedWindowMeasures, activeUtilityByWindowId[windowId] ?? undefined, ownedAction(windowId));
        const spawnedUtilities = resolveUtilityNodes(spawnedApp, windowKind, activeUtilityByWindowId[windowId], windowId, appLabelsOverlay, uiTerminology, uiLocale, utilityGenerationFor(windowId));
        const browserActorStore = spawnedActorUi === undefined ? undefined : spawnedActorUi.windows.get(guestId) ?? builtNodeStoreFor(`browser-actor-pending:${windowId}`, PENDING_WINDOW_UI_NODE);
        const actorState = browserActorStore?.getState();
        const bodyStore = browserActorStore ?? (Object.hasOwn(spawnedWindowActivityByWindowId, windowId) ? builtNodeStoreCacheRef.current.storeOf(`spawned:${windowId}`) : null);
        const queryDraft = bodyStore ? browserActorStore === undefined ? mountedXlsxDraftQuery(bodyStore, guestId, currentLocalDocumentOwner, spawnedMediaHandle, spawned.instanceId, spawnedApp.controllerId) : browserXlsxDraftQuery(bodyStore, guestId, currentLocalDocumentOwner, spawnedActorUi, spawnedApp.controllerId) : undefined;
        return {
          id: windowId,
          tabDataAttributes: spawnedWindowTabIdentityAttributesV1({ app: spawnedApp.id, id: spawned.id, plugin: spawned.pluginId, window: windowId }),
          iconId: windowIconsById[windowId] ?? windowKind.iconId ?? "app-window",
          title: wireLabel(declaredTitle !== undefined ? appWindowLabel(spawnedApp, uiTerminology, declaredTitle, uiLocale) : spawnedApp.windowKinds.length > 1 ? appWindowLabel(spawnedApp, uiTerminology, resolveAppLabel(appLabelsOverlay, "windowKind", windowKind.id, resolveManifestLabel(windowKind.label as LocalizedLabel | string, uiTerminology, uiLocale)), uiLocale) : appBreadcrumb(resolveAppBreadcrumb(spawnedApp, uiTerminology, uiLocale))),
          fill: true,
          controls: <><CurrentDocumentUnsavedMarker />{timeTravelIndicator}</>,
          measures: chrome.measures,
          ...paneFoldsFor(spawnedApp.id)(windowId, windowKind.id),
          engagement: chrome.engagement,
          search: searchFor(windowId, resolveWindowEngagement(windowKind, windowId, spawnedWindowEngagements)),
          utilityBar: utilityBarNode(spawnedUtilities, windowId, ownedAction(windowId), introductionUtilityId, chrome.utilityOptions),
          revealUtilityBar: chrome.utilityOptions ? activeUtilityByWindowId[windowId] ?? undefined : undefined,
          actionPane: argumentOptionsScope(browserActorStore === undefined ? mountedArgumentOptions(spawnedMediaHandle, spawned.instanceId, uiLocale) : actorArgumentOptions(spawnedActorUi!, guestId, browserActorStore, uiLocale), windowActionPaneNode(spawnedApp, windowKind, windowId, actionPaneSlice, ownedAction(windowId), dispatch, appLabelsOverlay, uiTerminology, uiLocale, localPrograms.map((entry) => entry.manifest), selectedSpaceArtifactKinds, resolveWindowEngagement(windowKind, windowId, spawnedWindowEngagements), spawnedWindowMeasures[windowId]), spawnedSelection),
          actionsFolded: actionsFoldedFor(windowId, windowKind.id),
          onActionsFoldedChange: onActionsFoldedFor(windowId),
          status: (actorState?.root == null ? undefined : actorState.nodes.get(actorState.root)?.activity) ?? spawnedWindowActivityByWindowId[windowId],
          skeleton: <WindowBodySkeleton />,
          children: (
            <ChromeAwareWindowScrollSurface data-window-focus-boundary="" data-window-content-layout={surfaceContentLayout(windowKind.surfaceKind)} {...windowIdentityAttributesV1({ app: spawnedApp.id, role: spawnedApp.role, instance: spawned.instanceId, window: windowId, kind: windowKind.id, document: spawnedScope })} id={childElementId("framework.window", windowId)} className="relative flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden" style={cursorFor(spawnedApp, windowId)} {...windowHostEventHandlersV1(spawnedApp.controllerId, windowId, ownedAction(windowId), gestureMayBeOpen(windowId, resolveWindowEngagement(windowKind, windowId, spawnedWindowEngagements)))}>
              <InteractionSelectionContextV1.Provider value={spawnedSelectionPort}>
              <World3dWindowViewStoreContext.Provider key={`${spawned.pluginId}:${spawned.appId}:${spawned.instanceId}`} value={spawnedWorld3dViews}>
                <World3dHoverSyncContext.Provider value={allowsWorld3dHoverSync(spawnedApp)}>
                <World3dCameraSyncContext.Provider value={cameraSync}>
                <Canvas2dWindowInputContext.Provider value={resolveCanvas2dWindowInput(spawnedApp, windowKind)}>
                <Canvas2dCameraSyncContext.Provider value={allowsCanvas2dCameraSync(spawnedApp, windowKind)}>
                <WindowProgramIdContext.Provider value={windowProgramIdV1(spawned.pluginId, spawnedApp.id, spawned.instanceId)}>
                <WindowInstanceIdContext.Provider value={windowId}>
                  <PendingPictureWindowV1 shell={gestureRoot} document={spawnedDocument?.runtimeKey} owner={{ plugin: spawned.pluginId, app: spawned.appId, instance: spawned.instanceId, window: windowId }} locale={uiLocale}>
                    <ShellFaultBoundary boundaryId={`window-${windowId}`} fallbackLabel={shellLabel("ui.common.renderError")}>
                      {bodyStore ? <TreeWindowContext.Provider value={windowTreeContext(windowId)}><MediaTransportOwnerScope owner={browserActorStore === undefined ? spawnedMediaOwner(windowId) : null}><InterpretedUiNode windowId={windowId} guestWindowId={guestId} windowUtilityId={activeUtilityByWindowId[windowId]} {...readersFor(windowId)} localDocumentOwner={currentLocalDocumentOwner} store={bodyStore} queryDraft={queryDraft} onAction={onActionStable} onIntent={browserActorStore === undefined ? onIntentStable : (intent) => currentDocumentRuntimeKey !== null && spawnedActorUi !== undefined ? onBrowserActorIntent(currentDocumentRuntimeKey, spawnedActorUi, guestId, intent) : undefined} /></MediaTransportOwnerScope></TreeWindowContext.Provider> : spawnedWindowFaults[windowId] ? <WindowFaultStatus fault={spawnedWindowFaults[windowId]} /> : <WindowBodySkeleton />}
                    </ShellFaultBoundary>
                  </PendingPictureWindowV1>
                </WindowInstanceIdContext.Provider>
                </WindowProgramIdContext.Provider>
                </Canvas2dCameraSyncContext.Provider>
                </Canvas2dWindowInputContext.Provider>
                </World3dCameraSyncContext.Provider>
                </World3dHoverSyncContext.Provider>
              </World3dWindowViewStoreContext.Provider>
              </InteractionSelectionContextV1.Provider>
            </ChromeAwareWindowScrollSurface>
          ),
        };
      });
    }
    const browserActorUi = currentBrowserActorUi?.sessionInstanceId === session.instanceId ? currentBrowserActorUi : undefined;
    const primaryWindowIntent = (windowId: string) => browserActorUi === undefined ? onIntentStable : (intent: Parameters<typeof onIntentStable>[0]) =>
      currentDocumentRuntimeKey === null ? undefined : onBrowserActorIntent(currentDocumentRuntimeKey, browserActorUi, windowId, intent);
    const shared = [
      tool, utilityRegisterCell, searchLifetime, focusedModeId, commandSearchItems, searchWindows, ...peers.flatMap(peer => [peer.title, windowEngagementsByWindowId[peer.windowId]]),
      session.app, session.instanceId, session.pluginId, uiTerminology, uiLocale, appLabelsOverlay, timeTravelIndicator, onActionStable, onIntentStable, onBrowserActorIntent, dispatch, introductionActionWindowSegment, introductionMeasureWindowId, introductionUtilityWindowId, introductionUtilityId,
      browserActorUi, browserActorUiVersion, primaryMediaHandle, actionPaneStagedArgsByKey, localPrograms, selectedSpaceArtifactKinds, primaryScope, primaryDocumentKey, primaryWorld3dOwner, world3dWindowViews, instanceFault, currentLocalDocumentOwner, currentDocumentRuntimeKey, windowTreeContext,
    ];
    const inputsOf = (id: string, bodyStore: unknown, engagement: unknown) => [...shared, bodyStore, engagement, utilityGenerationFor(id), activeUtilityByWindowId[id], windowMeasuresByWindowId[id], windowIconsById[id], windowTitlesById[id], windowUiByWindowId[id]?.activity, actionPaneExpandedByWindowId[id], actionPaneFoldedByWindowId[id], paneFolds.revision];
    const baseWindows = session.app.windowKinds.map((kind) => {
      const browserActorStore = browserActorUi === undefined ? undefined : browserActorUi.windows.get(kind.id) ?? builtNodeStoreFor(`browser-actor-pending:${kind.id}`, PENDING_WINDOW_UI_NODE);
      const bodyStore = browserActorStore ?? windowUiByWindowId[kind.id]?.store ?? builtNodeStoreFor(`window-pending:${kind.id}`, PENDING_WINDOW_UI_NODE);
      const resolvedEngagement = resolveWindowEngagement(kind, kind.id, windowEngagementsByWindowId);
      return descriptorCache.take(kind.id, inputsOf(kind.id, bodyStore, resolvedEngagement), () => {
      const queryDraft = browserActorStore === undefined ? mountedXlsxDraftQuery(bodyStore, kind.id, currentLocalDocumentOwner, primaryMediaHandle, session.instanceId, session.app.controllerId) : browserXlsxDraftQuery(bodyStore, kind.id, currentLocalDocumentOwner, browserActorUi, session.app.controllerId);
      const utilities = resolveUtilityNodes(session.app, kind, activeUtilityByWindowId[kind.id], kind.id, appLabelsOverlay, uiTerminology, uiLocale, utilityGenerationFor(kind.id));
      const chrome = windowMeasuresChrome(windowMeasuresByWindowId[kind.id] ?? kind.options.measures, activeUtilityByWindowId[kind.id] ?? undefined, kind.id, ownedAction(kind.id));
      return {
        id: kind.id,
        iconId: windowIconsById[kind.id] ?? kind.iconId,
        title: wireLabel(windowTitlesById[kind.id] ?? appWindowLabel(session.app, uiTerminology, resolveAppLabel(appLabelsOverlay, "windowKind", kind.id, resolveManifestLabel(kind.label as LocalizedLabel | string, uiTerminology, uiLocale)), uiLocale)),
        fill: true,
        controls: <><CurrentDocumentUnsavedMarker />{timeTravelIndicator}</>,
        measures: chrome.measures,
        ...paneFoldsFor(session.app.id)(kind.id, kind.id),
        engagement: windowEngagementToSpec(gestureRoot, resolvedEngagement, ownedAction(kind.id)),
        search: searchFor(kind.id, resolvedEngagement),
        utilityBar: utilityBarNode(utilities, kind.id, ownedAction(kind.id), introductionUtilityId, chrome.utilityOptions),
        revealUtilityBar: chrome.utilityOptions ? activeUtilityByWindowId[kind.id] ?? undefined : undefined,
        actionPane: argumentOptionsScope(browserActorStore === undefined ? mountedArgumentOptions(primaryMediaHandle, session.instanceId, uiLocale) : actorArgumentOptions(browserActorUi!, kind.id, browserActorStore, uiLocale), windowActionPaneNode(session.app, kind, kind.id, actionPaneSlice, ownedAction(kind.id), dispatch, appLabelsOverlay, uiTerminology, uiLocale, localPrograms.map((entry) => entry.manifest), selectedSpaceArtifactKinds, resolvedEngagement, windowMeasuresByWindowId[kind.id]), primarySelection),
        actionsFolded: actionsFoldedFor(kind.id, kind.id),
        onActionsFoldedChange: onActionsFoldedFor(kind.id),
        status: browserActorStore?.getState().root === null ? windowUiByWindowId[kind.id]?.activity : browserActorStore?.getState().nodes.get(browserActorStore.getState().root!)?.activity ?? windowUiByWindowId[kind.id]?.activity,
        skeleton: <WindowBodySkeleton />,
        children: (
          <ChromeAwareWindowScrollSurface data-window-focus-boundary="" data-window-content-layout={surfaceContentLayout(kind.surfaceKind)} {...windowIdentityAttributesV1({ app: session.app.id, role: session.app.role, instance: session.instanceId, window: kind.id, kind: kind.id, document: primaryScope })} id={childElementId("framework.window", kind.id)} className="relative flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden" style={cursorFor(session.app, kind.id)} {...windowHostEventHandlersV1(session.app.controllerId, kind.id, ownedAction(kind.id), gestureMayBeOpen(kind.id, resolvedEngagement))}>
            <InteractionSelectionContextV1.Provider value={primarySelectionPort}>
            <KeptViewDocumentContext.Provider key={`${primaryWorld3dOwner}/${currentDocumentRuntimeKey ?? ""}`} value={currentDocumentRuntimeKey}>
              <World3dWindowViewStoreContext.Provider key={primaryWorld3dOwner} value={world3dWindowViews}>
              <World3dHoverSyncContext.Provider value={allowsWorld3dHoverSync(session.app)}>
              <World3dCameraSyncContext.Provider value={cameraSync}>
              <Canvas2dWindowInputContext.Provider value={resolveCanvas2dWindowInput(session.app, kind)}>
              <Canvas2dCameraSyncContext.Provider value={allowsCanvas2dCameraSync(session.app, kind)}>
              <WindowProgramIdContext.Provider value={windowProgramIdV1(session.pluginId, session.app.id, session.instanceId)}>
              <WindowInstanceIdContext.Provider value={kind.id}>
                <PendingPictureWindowV1 shell={gestureRoot} document={primaryDocumentKey} owner={{ plugin: session.pluginId, app: session.app.id, instance: session.instanceId, window: kind.id }} locale={uiLocale}>
                  <ShellFaultBoundary boundaryId={`window-${kind.id}`} fallbackLabel={shellLabel("ui.common.renderError")}>
                    {instanceFault ? <WindowFaultStatus fault={instanceFault} /> : null}
                     <TreeWindowContext.Provider value={windowTreeContext(kind.id)}>
                    <MediaTransportOwnerScope owner={browserActorStore === undefined ? primaryMediaOwner(kind.id) : null}><InterpretedUiNode windowId={kind.id} windowUtilityId={activeUtilityByWindowId[kind.id]} {...readersFor(kind.id)} localDocumentOwner={currentLocalDocumentOwner} store={bodyStore} queryDraft={queryDraft} onAction={onActionStable} onIntent={primaryWindowIntent(kind.id)} /></MediaTransportOwnerScope>
                    </TreeWindowContext.Provider>
                  </ShellFaultBoundary>
                </PendingPictureWindowV1>
              </WindowInstanceIdContext.Provider>
              </WindowProgramIdContext.Provider>
              </Canvas2dCameraSyncContext.Provider>
              </Canvas2dWindowInputContext.Provider>
              </World3dCameraSyncContext.Provider>
              </World3dHoverSyncContext.Provider>
            </World3dWindowViewStoreContext.Provider>
              </KeptViewDocumentContext.Provider>
            </InteractionSelectionContextV1.Provider>
          </ChromeAwareWindowScrollSurface>
        ),
      };
      });
    });
    const extraWindows = extraWindowInstances.flatMap((instance) => {
      const kind = session.app.windowKinds.find((entry) => entry.id === instance.windowKindId);
      if (!kind) return [];
      const browserActorStore = browserActorUi === undefined ? undefined : browserActorUi.windows.get(instance.id) ?? builtNodeStoreFor(`browser-actor-pending:${instance.id}`, PENDING_WINDOW_UI_NODE);
      const bodyStore = browserActorStore ?? windowUiByWindowId[instance.id]?.store ?? builtNodeStoreFor(`window-pending:${instance.id}`, PENDING_WINDOW_UI_NODE);
      const resolvedEngagement = resolveWindowEngagement(kind, instance.id, windowEngagementsByWindowId);
      return [descriptorCache.take(instance.id, [...inputsOf(instance.id, bodyStore, resolvedEngagement), instance], () => {
      const queryDraft = browserActorStore === undefined ? mountedXlsxDraftQuery(bodyStore, instance.id, currentLocalDocumentOwner, primaryMediaHandle, session.instanceId, session.app.controllerId) : browserXlsxDraftQuery(bodyStore, instance.id, currentLocalDocumentOwner, browserActorUi, session.app.controllerId);
      const utilities = resolveUtilityNodes(session.app, kind, activeUtilityByWindowId[instance.id], instance.id, appLabelsOverlay, uiTerminology, uiLocale, utilityGenerationFor(instance.id));
      const chrome = windowMeasuresChrome(windowMeasuresByWindowId[instance.id] ?? kind.options.measures, activeUtilityByWindowId[instance.id] ?? undefined, instance.id, ownedAction(instance.id));
      return {
          id: instance.id,
          iconId: windowIconsById[instance.id] ?? kind.iconId,
          title: wireLabel(windowTitlesById[instance.id] ?? instance.title),
          fill: true,
          controls: <><CurrentDocumentUnsavedMarker />{timeTravelIndicator}</>,
          measures: chrome.measures,
          ...paneFoldsFor(session.app.id)(instance.id, instance.windowKindId),
          engagement: windowEngagementToSpec(gestureRoot, resolvedEngagement, ownedAction(instance.id)),
          search: searchFor(instance.id, resolvedEngagement),
          utilityBar: utilityBarNode(utilities, instance.id, ownedAction(instance.id), introductionUtilityId, chrome.utilityOptions),
          revealUtilityBar: chrome.utilityOptions ? activeUtilityByWindowId[instance.id] ?? undefined : undefined,
          actionPane: argumentOptionsScope(browserActorStore === undefined ? mountedArgumentOptions(primaryMediaHandle, session.instanceId, uiLocale) : actorArgumentOptions(browserActorUi!, instance.id, browserActorStore, uiLocale), windowActionPaneNode(session.app, kind, instance.id, actionPaneSlice, ownedAction(instance.id), dispatch, appLabelsOverlay, uiTerminology, uiLocale, localPrograms.map((entry) => entry.manifest), selectedSpaceArtifactKinds, resolvedEngagement, windowMeasuresByWindowId[instance.id]), primarySelection),
          actionsFolded: actionsFoldedFor(instance.id, instance.windowKindId),
          onActionsFoldedChange: onActionsFoldedFor(instance.id),
          status: windowUiByWindowId[instance.id]?.activity,
          skeleton: <WindowBodySkeleton />,
          children: (
            <ChromeAwareWindowScrollSurface
              data-window-focus-boundary="" data-window-content-layout={surfaceContentLayout(kind.surfaceKind)}
              {...windowIdentityAttributesV1({ app: session.app.id, role: session.app.role, instance: session.instanceId, window: instance.id, kind: kind.id, document: primaryScope })}
              id={childElementId("framework.window", instance.id)}
              data-element-alias={childElementId("framework.window", kind.id)}
              className="relative flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden"
              style={cursorFor(session.app, instance.id)}
              {...windowHostEventHandlersV1(session.app.controllerId, instance.id, ownedAction(instance.id), gestureMayBeOpen(instance.id, resolvedEngagement))}
            >
              <InteractionSelectionContextV1.Provider value={primarySelectionPort}>
              <KeptViewDocumentContext.Provider key={`${primaryWorld3dOwner}/${currentDocumentRuntimeKey ?? ""}`} value={currentDocumentRuntimeKey}>
              <World3dWindowViewStoreContext.Provider key={primaryWorld3dOwner} value={world3dWindowViews}>
                <World3dHoverSyncContext.Provider value={allowsWorld3dHoverSync(session.app)}>
                <World3dCameraSyncContext.Provider value={cameraSync}>
                <Canvas2dWindowInputContext.Provider value={resolveCanvas2dWindowInput(session.app, kind)}>
                <Canvas2dCameraSyncContext.Provider value={allowsCanvas2dCameraSync(session.app, kind)}>
                <WindowProgramIdContext.Provider value={windowProgramIdV1(session.pluginId, session.app.id, session.instanceId)}>
                <WindowInstanceIdContext.Provider value={instance.id}>
                  <PendingPictureWindowV1 shell={gestureRoot} document={primaryDocumentKey} owner={{ plugin: session.pluginId, app: session.app.id, instance: session.instanceId, window: instance.id }} locale={uiLocale}>
                    <ShellFaultBoundary boundaryId={`window-${instance.id}`} fallbackLabel={shellLabel("ui.common.renderError")}>
                      {instanceFault ? <WindowFaultStatus fault={instanceFault} /> : null}
                       <TreeWindowContext.Provider value={windowTreeContext(instance.id)}>
                        <MediaTransportOwnerScope owner={browserActorStore === undefined ? primaryMediaOwner(instance.id) : null}><InterpretedUiNode windowId={instance.id} windowUtilityId={activeUtilityByWindowId[instance.id]} {...readersFor(instance.id)} localDocumentOwner={currentLocalDocumentOwner} store={bodyStore} queryDraft={queryDraft} onAction={onActionStable} onIntent={primaryWindowIntent(instance.id)} /></MediaTransportOwnerScope>
                      </TreeWindowContext.Provider>
                    </ShellFaultBoundary>
                  </PendingPictureWindowV1>
                </WindowInstanceIdContext.Provider>
                </WindowProgramIdContext.Provider>
                </Canvas2dCameraSyncContext.Provider>
                </Canvas2dWindowInputContext.Provider>
                </World3dCameraSyncContext.Provider>
                </World3dHoverSyncContext.Provider>
              </World3dWindowViewStoreContext.Provider>
              </KeptViewDocumentContext.Provider>
              </InteractionSelectionContextV1.Provider>
            </ChromeAwareWindowScrollSurface>
          ),
        };
      })];
    });
    const windows = [...baseWindows, ...extraWindows];
    descriptorCache.keep(new Set(windows.map((window) => window.id)));
    return windows;
  }, [
    programInteractions,
    toolRegisters,
    utilityRegisterCell,
    searchLifetime,
    spawnedSearch,
    engagements,
    focusedModeId,
    commandSearchItems,
    searchWindows,
    timeTravelIndicator,
    actionPaneExpandedByWindowId,
    actionPaneFoldedByWindowId,
    actionPaneStagedArgsByKey,
    activeUtilityByWindowId,
    registerRevision,
    utilityGenerationFor,
    appLabelsOverlay,
    browserActorUiVersion,
    builtNodeStoreFor,
    currentBrowserActorUi,
    currentDocumentRuntimeKey,
    primaryScope,
    spawnedScope,
    currentLocalDocumentOwner,
    extraWindowInstances,
    introductionActionWindowSegment,
    introductionUtilityId,
    introductionUtilityWindowId,
    loadedPlugins,
    onActionStable,
    onBrowserActorIntent,
    onIntentStable,
    panel,
    session,
    spawnedWindowEngagements,
    spawnedWindowMeasures,
    spawnedWindowActivityByWindowId,
    spawnedWindowFaults,
    activeSpawnedEntry,
    activeSpawnedApp,
    focusedSpawnedId,
    spawnedWorkspacesRef,
    spawnedWorkspaceGeneration,
    instanceFault,
    hostMode,
    uiLocale,
    uiTerminology,
    windowEngagementsByWindowId,
    windowMeasuresByWindowId,
    windowTitlesById,
    windowIconsById,
    windowUiByWindowId,
    world3dWindowViewRegistry,
    world3dWindowViews,
    gestureRoot,
    paneFolds.revision,
  ]);
  return { modeWindows };
}

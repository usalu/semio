import { HistoryShortcutSettingsContext } from "../🛠️ShellHelpers/🌳️tree-windows/history-shortcuts";
import { documentLibraryModeV1, lastPictureShownHereV1, oldDocumentBarShownV1 } from "./🗂️local-documents/🚧️library-mode/🟦️.ts";
import { libraryRecoveryV1 } from "./🛟️browser-recovery/📚️library/🟦️.ts";
import { recoveryDocumentV1, recoveryStorageV1 } from "./🛟️browser-recovery/🟦️.ts";
import { localizedLabelTextV1 } from "./📣️replay-refusal/🟦️.ts";
import { CurrentDocumentNameV1, LocalDocumentsDialogV1, useDocumentTitleV1 } from "./🗂️local-documents/🟦️.tsx";
import { namedLocalDocumentsV1, unnamedAsUntitledV1 } from "./🗂️local-documents/🟦️.ts";
import { NEW_DOCUMENT_COMMAND_V1 } from "./🆕️new-document/🟦️.ts";
import { ShownDocumentContextV1 } from "./🪪️shown-document/🟦️.tsx";
import { localDocumentTextV1 } from "./🗂️local-documents/🟦️.ts";
import { LOCAL_DOCUMENT_COMMANDS_V1 } from "./🗂️local-documents/🟦️.ts";
import { documentsForShellV1, shellBrowserDocumentsV1 } from "../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { readViteSEnv } from "./🔐️identity-binding/🟦️.ts";
import { GuestRecoveryNotice } from "./🚑️guest-recovery/🪝️hook/🟦️.tsx";
import { SurfaceStartsContextV1 } from "../🈳️empty-state/🟦️.tsx";
import { StagedActionDialog } from "./📝️staging/🟦️.tsx";
import { DocumentExportBands, OperationDocumentLoadBand, OperationImportBand } from "./🏁️operation-settle/📥️handoff/🟦️.tsx";
import { importOperationTasksV1, scopedOperationTasksSnapshotV1, subscribeOperationTasksV1 } from "./🏁️operation-settle/🧵️tasks/🟦️.ts";
import { OpenSecretPrompt } from "./🔑️secret-prompt/🟦️.tsx";
import { OpenWithPrompt } from "./🧭️open-with/🟦️.tsx";
import { shellDialogProgramV1 } from "./🗨️dialog-origin/🟦️.ts";
import { OwnedShellDialog } from "./🗨️dialog-origin/🌐️browser/🟦️.tsx";
import { DocumentCloseDialog, UnsavedMarkerContext } from "./🚪️close-guard/🟦️.tsx";
import { SupersedeDialogV1 } from "../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.tsx";
import { TransientNotice } from "./🍞️transient-notice/🟦️.tsx";
import { TransientNoticePortContext } from "./🍞️transient-notice/📣️port/🟦️.ts";
import { isTerminalDocumentCheckInPhaseV1 } from "@semio-tech/framework/document/check-in";
import { SessionAuthorityNotice } from "./🔖️session-notice/🟦️.tsx";
import { UnloadedDocumentsNotice } from "./🚫️unloaded-document/🪧️notice/🟦️.tsx";
import * as React from "../⚛️react-port/🟦️.ts";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { localeRequestToApply } from "./🌐️locale-request/🟦️.ts";
import { type Anchor, ANCHORS, Button, CanvasSkeleton, ContextMenuController, createShellScope, detectShellLocale, disposeShellI18nInstance, Footer, Layout, LevelProvider, useShellScope, Navbar, PanelDockProvider, type ShellScope, SharedBorderRow, SharedBorderRowCell, ShellScopeProvider, TextSelectionContextMenuHost, TutorialBar, UIIntroduction, UiKeybindingsProvider } from "@semio-tech/ui-react";
import { commitUiPreferencesConfigMutation, readUiPreferences } from "../🎚️UiPreferences/🟦️.ts";
import { setLocale } from "@semio-tech/framework/config/mutations";
import type { ShellLocale } from "@semio-tech/framework";
import { ShellLocalePicker } from "./🌐️locale-picker/🟦️.tsx";
import { useShellPlatformPrefs } from "./🎛️platform-prefs/🟦️.ts";
import { OperationRevealDelayContext, PluginSurfaceActionsContext } from "../🗣️Interpreter/🧷️interpreter-context/🟦️.ts";
import { RowActionRefusalsContext, UiPresenceOverlayContext } from "../🗣️Interpreter/👥️presence-overlay/🟦️.ts";
import { SpaceAdministrationPane } from "../🛂️SpaceAdministration/🟦️.tsx";
import { HubWorkspace } from "../🔗️HubConnection/🏛️workspace/🟦️.tsx";
import { BoardSessionFactoryContext, registerWasmBindingsV1 } from "../🪪️WasmSessionLoader/🟦️.tsx";
import { isEphemeralShellBrand } from "../🐚️Shell/🔒️boot-and-locks/🟦️.ts";
import { FloatingPane, NoticeActionRow, NoticeCell, NoticeStack } from "./🧱️notice-bands/🟦️.tsx";
import { ShellFaultBoundary } from "../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { registerElementHostsV1 } from "../🪢️ElementHosts/🟦️.ts";
import { InteractionSelectionContextV1, interactionSelectionPortV1 } from "../🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { pluginInstallBandTextV1, pluginInstallCancelTextV1 } from "../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { checkinAbortText, checkinStatusText } from "../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { renderStagedArgControl, interactionSelectionIdsV1 } from "../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";
import { ArgumentOptionsContext } from "../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🗂️picks/🟦️.ts";
import { actorArgumentOptions, mountedArgumentOptions } from "./📋️panel-hosting/🟠️mode-windows/argument-options.tsx";
import { resolveDialogDefinition, resolveIntroductionDefinition, resolveManifestLabel, shellLabel } from "../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { HistoryReprojectionStatus, TimeTravelBand } from "../🛠️ShellHelpers/⏪️time-travel/🟦️.tsx";
import { localFolderAutosavePathV1, localFolderNameV1, LocalFolderReconnectBand } from "./📎️local-folders/🟦️.tsx";
import { actionBindingToActionDescriptor } from "../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { InterruptedRunBand, useInterruptedRunsV1 } from "./🧯️interrupted-runs/🪟️band/🟦️.tsx";
import { BrowserDocumentOpeningV1, useBrowserDocumentStateV1 } from "./🗃️browser-documents/🟦️.tsx";
import { browserDocumentActionNoticeV1 } from "./🗃️browser-documents/production-actions.ts";
import { BrowserDocumentsWithActionsV1, useBrowserDocumentActionsV1 } from "./🗃️browser-documents/production-view.tsx";
import { localCatalogBindingV1 } from "./🗂️local-catalog/🟦️.ts";
import { KeptArtifactFieldV1, keptArtifactChoicesV1, sameKeptArtifactChoiceV1, type KeptArtifactChoiceV1 } from "./🗂️local-catalog/🗿️kept-artifact/🟦️.tsx";
import { CreationProgressBand } from "./⏳️creation-progress/🟦️.tsx";
import { programOwnsDocumentV1 } from "./🪟️spawned-program/document-owner.ts";
import { browserDocumentAttachmentV1, browserOnlyShellV1, browserShownStateV1, browserStorageUsableV1, browserWouldLoseV1 } from "./🗃️browser-documents/🟦️.ts";
import { useBeforeUnloadGuardV1 } from "./🚪️close-guard/🟦️.tsx";
import { deriveSavedStateV1, withoutFailureReasonV1 } from "../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { focusedProgramKeyV1, programHistoryKeyV1, programHistoryProjectionV1 } from "./🪟️spawned-program/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { parseHubProgramIdV1 } from "@semio-tech/framework/plugin-module/hub-source/resolution";
import { BootstrapStatusNotice, ExecutionTargetStatusNotice, InstalledServicePanelV1 } from "./🪪️host-bootstrap/🟦️.tsx";
import { ArtifactCreationCatalogNotice, ArtifactCreationProgressNotice } from "./🌱️artifact-creation/🟦️.tsx";
import { DirectoryBootstrapStatusNotice } from "./📇️directory-bootstrap/🟦️.tsx";
import { commandStallWatch } from "../🔌️PluginRuntime/🟦️.tsx";
import { commandStallCancelTextV1, commandStallProgressTextV1 } from "../🔌️PluginRuntime/⏱️command-stall/🟦️.ts";
import { UIFind, UIFindProvider, UISearch } from "../🔎️ShellSearch/🟦️.tsx";
import { SetWindowIconContext, SetWindowTitleContext, TRANSIENT_NOTICE_TONE_CLASS } from "./🎚️shell-model/🟦️.tsx";
import { AppCatalogueContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { ShellContextMenuFallbackContext, AppKeybindingsContext, AppArgumentKeybindingsContext } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { TutorialCaptionsHost, TutorialGhostPointerHost, TutorialVideoOverlayHost } from "./🎬️tutorial-recorder/🟦️.tsx";
import { type FrameworkOsShellProps, resolveShellScopeStorage } from "./🔐️identity-binding/🟦️.ts";
import { commandStallLineV1 } from "./🔌️extension-runtime/🟦️.ts";
import { type FrameworkOsShellInnerProps } from "./🧩️shell-core-state/🟦️.ts";
import { useCoreState } from "./🔶️core/🟦️.tsx";
import { ShellSampleOfferV1 } from "./🎁️sample-hand-over/🟦️.tsx";
import { ShellMenuBar } from "../🍔️MenuBar/🟦️.tsx";
import { menuBarVisible, subscribeMenuBarVisibility } from "../🍔️MenuBar/👁️visibility/🟦️.ts";
import { BrowserRecoveryKeeperV1, DocumentOpeningGateV1 } from "./🛟️browser-recovery/🟦️.tsx";
import { useShellHeldControlsV1 } from "./🚦️held-controls/🟦️.ts";
import { LastPictureKeeperV1, LastPictureViewV1, useLastPictureShownV1 } from "../🌐️World3dHost/🖼️last-picture/🟦️.tsx";

const NO_APP_KEYBINDINGS: readonly never[] = [];

export {
  scheduleShellTransientNoticeDismissV1,
  SetWindowIconContext,
  SetWindowTitleContext,
  SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS,
  type ShellCatalogProbe,
  shellCatalogProbePlugins
} from "./🎚️shell-model/🟦️.tsx";

export {
  startedTypedOperationV1,
  type StartedTypedOperationV1,
  typedOperationCancellationActionV1,
  typedOperationCancellationOwnerIsCurrentV1
} from "./🏁️operation-settle/🟦️.ts";

export {
  appCommandTakesPageRun,
  appOwnsCommand,
  invocationPluginIdV1,
  windowHostEventHandlersV1
} from "./📨️window-invocation/🟦️.ts";

export {
  tutorialInteractionSelectionActions,
  TutorialRecorder
} from "./🎬️tutorial-recorder/🟦️.tsx";

export {
  canonicalSurfaceId,
  type FrameworkOsShellProps,
  reloadRetainsActiveApp,
  shellActorId
} from "./🔐️identity-binding/🟦️.ts";

export {
  type ArtifactKindChoiceDraftDefinitionV1,
  artifactKindChoiceDraftRetirementsV1,
  captureSpaceArtifactCreationCatalogAuthorityV1,
  DIRECTORY_COMMAND_RESULT_SLOTS,
  directoryCommandFromAction,
  type DirectoryCommandResultSlotV1,
  mintDirectoryCommandRequestId,
  retainDirectoryCommandResult,
  selectedSpaceArtifactCreationCatalogV1,
  type SpaceArtifactCreationCatalogAuthorityV1,
  type SpaceArtifactCreationCatalogProjectionV1,
  spaceArtifactCreationCatalogRefreshRequestV1,
  spaceArtifactCreationOwnerAcceptsStatus,
  type SpaceArtifactCreationOwnerV1,
  spaceArtifactCreationReadyOpening,
  spaceArtifactCreationRequestFromAction,
  spaceIndexOpeningArgsV1,
  SURFACE_ROLE_ICON_IDS
} from "./🧾️space-artifact-creation/🟦️.ts";

export {
  copyDirectoryInviteCapabilityV1,
  type DirectoryInviteClipboardV1,
  reduceShellSpaceAdministrationState,
  SHELL_SPACE_ADMINISTRATION_INVITE_TTL_SECS,
  shellSpaceAdministrationCapabilityAllowed,
  shellSpaceAdministrationOpening,
  shellSpaceAdministrationRequest,
  type ShellSpaceAdministrationStateV1
} from "./🏠️space-administration/🟦️.ts";

export {
  dispatchInvokeExtensionEffect,
  EXTENSION_WORKER_LOST_FAULT,
  extensionProgramForV1,
  runInvokeExtensionEffect,
  RUNTIME_DIAGNOSTICS_KEY,
  runtimeDiagnosticsEnabled,
  setRuntimeDiagnostics
} from "./🔌️extension-runtime/🟦️.ts";

export {
  type BuiltNodeStoreCacheV1,
  createBuiltNodeStoreCacheV1,
  publishBuiltNodesV1,
  publishPanelBodiesV1
} from "./🧱️built-node-stores/🟦️.ts";

export type { DirectoryCommandErrorCodeV1, DirectoryCommandReceiptV1 } from "@semio-tech/framework/directory/schema";

/** 🪢️ The shell mounts windows through the Interpreter, so it is a composition root of the element hosts. */
registerElementHostsV1();

//#region FrameworkOsShell
//#region 🐚️ShellMount
/** 🐚️ Mounts a `.semio-scope` root (theme/appearance/id scoping lands with later waves) carrying a
 * {@link ShellScope} — the seam that lets several of these coexist on one page — around the actual shell
 * implementation in {@link FrameworkOsShellInner}. */
export function FrameworkOsShell(props: FrameworkOsShellProps): React.ReactElement {
  const { storageNamespace, brand, locks, initialLocale: requestedLocale } = props;
  const [resolvedLocale] = useState<ShellLocale | undefined>(() => locks?.locale ?? readUiPreferences(resolveShellScopeStorage(isEphemeralShellBrand(brand), storageNamespace)).locale ?? requestedLocale ?? detectShellLocale(resolveShellScopeStorage(isEphemeralShellBrand(brand), storageNamespace).get("ui.chrome.locale") ?? undefined) ?? (typeof navigator !== "undefined" ? navigator.languages.map((language) => detectShellLocale(language)).find((locale) => locale !== undefined) : undefined));
  const [chosenLocale, setChosenLocale] = useState<ShellLocale | undefined>(undefined);
  const initialLocale = resolvedLocale ?? chosenLocale;
  const choose = useCallback((locale: ShellLocale) => {
    commitUiPreferencesConfigMutation(resolveShellScopeStorage(isEphemeralShellBrand(brand), storageNamespace), setLocale(locale));
    setChosenLocale(locale);
  }, [brand, storageNamespace]);
  return initialLocale === undefined ? <ShellLocalePicker onChoose={choose} /> : <FrameworkOsShellMounted {...props} initialLocale={initialLocale} requestedLocale={requestedLocale} />;
}

function FrameworkOsShellMounted(props: FrameworkOsShellProps & { readonly initialLocale: ShellLocale; readonly requestedLocale: ShellLocale | undefined }): React.ReactElement {
  const { shellId, storageNamespace, ownsPage = false, brand, locks, initialLocale, requestedLocale, ...innerProps } = props;
  const ephemeral = isEphemeralShellBrand(brand);
  const wasmBindings = props.hostPorts?.wasmBindings;
  useLayoutEffect(() => (wasmBindings === undefined ? undefined : registerWasmBindingsV1(wasmBindings)), [wasmBindings]);
  const [scope] = useState<ShellScope>(() => {
    const storage = resolveShellScopeStorage(ephemeral, storageNamespace);
    return createShellScope({ shellId, ownsPage, storage, initialLocale });
  });
  const [, bumpAfterRootAttach] = useState(0);
  const setRoot = useCallback((node: HTMLDivElement | null) => {
    scope.rootRef.current = node;
    bumpAfterRootAttach((n) => n + 1);
  }, [scope]);
  const setPortalLayer = useCallback((node: HTMLDivElement | null) => {
    scope.portalLayerRef.current = node;
    bumpAfterRootAttach((n) => n + 1);
  }, [scope]);
  useEffect(() => () => disposeShellI18nInstance(scope.i18n), [scope]);
  const [rootAttached, setRootAttached] = useState<Element | null>(null);
  useLayoutEffect(() => setRootAttached(scope.rootRef.current));
  useShellPlatformPrefs(scope.rootRef, rootAttached);
  const appliedLocale = useRef<ShellLocale>(requestedLocale ?? initialLocale);
  useEffect(() => {
    const next = localeRequestToApply(appliedLocale.current, requestedLocale, locks?.locale);
    if (next === undefined) return;
    appliedLocale.current = next;
    commitUiPreferencesConfigMutation(scope.storage, setLocale(next));
  }, [requestedLocale, locks?.locale, scope]);
  return (
    <div ref={setRoot} className="semio-scope" data-shell-id={scope.shellId} style={{ position: "relative", height: "100%", width: "100%", isolation: "isolate" }}>
      <ShellScopeProvider scope={scope}>
        <FrameworkOsShellInner {...innerProps} locks={locks} brand={brand} />
        <div data-semio-portal-layer ref={setPortalLayer} className="pointer-events-none absolute inset-0" />
      </ShellScopeProvider>
    </div>
  );
}
function FrameworkOsShellInner(props: FrameworkOsShellInnerProps) {
  const { localCatalogRef, loadedPluginsRef, pluginOpInFlightRef, supersedeGate, browserOpeningRef, operationRevealDelay, uiKeybindingOverrides, boardSessionFactory, setWindowTitle, setWindowIcon, keysByActionId, appCatalogue, controlKeybindings, timeTravelPeers, rowActionRefusals, requestContextMenu, buildShellContextMenuItems, session, initialExampleReady, error, agentBridgeInstances, historyDomRef, hubEnv, hubSessionCapability, verifiedSessionAuthority, identityOffline, uiLocale, cancelSessionAuthorityBootstrap, bootstrapUiByDocument, closeDocument, closePrompt, currentSavedState, executionTargetUiByDocument, spaceArtifactCreationUi, spaceArtifactCreationCatalogUi, cancelSpaceArtifactCreation, openReadySpaceArtifactCreation, inferencePortRuntimeKey, inferencePort, documentServices, dispatchInferencePortIntent, directoryBootstrapUi, cancelDirectoryBootstrap, hubWorkspaceOpen, hubConnectionPort, openSpaceId, hubOnlineUserIds, navigateShellUri, setHubWorkspaceOpen, hostMode, navigateHistory, sessionRouteRef, spaceAdministration, dispatchSpaceAdministrationIntent, routeAdmissionNotice, routeAdmission, openHubWorkspace, transientNotice, showTransientNotice, dispatch, installingPluginIds, pluginInstallProgress, cancelPluginInstalls, commandStalls, loadedPlugins, panel, uiTerminology, commandStallClockMs, dock, handleTabDockDrop, handleTreeUnitDockDrop, mobile, mobilePanel, navbarItems, onCommand, activeTutorial, tutorialPlaying, tutorialRate, tutorialMuted, tutorialCaptionsOn, tutorialRecording, tutorialRecorderAvailable, tutorialChapterMarkers, tutorialClock, playPauseTutorial, stopTutorial, seekTutorial, toggleTutorialRecording, addTutorialChapter, footerItems, focusedTimeTravel, focusedReprojection, currentCheckIn, folderReconnectOffer, browserReopening, folderReconnectBusy, reconnectLocalFolder, forgetLocalFolder, rememberLocalFolder, focusedApp, onActionStable, currentDocumentRuntimeKey, dismissHubCheckIn, cancelHubCheckIn, buildPanelProps, shellPluginCanvasStatus, canvas, searchItems, searchOpen, findOpen, shellContextMenuTitleLabel, shellContextMenu, setShellContextMenu, activeIntroduction, introductionStepIndex, brand, appLabelsOverlay, introductionCompletedInteractions, dismissIntroduction, overlayDialogs, ownedDialogApp, mountedWindowOwnersRef, localPrograms, selectedSpaceArtifactKinds, selectedSpaceArtifactCreationCatalog, programInteractions, stagedActions, openSecretPrompts, openWithPrompts, closeOwnedDialog, onAction, currentBrowserActorUi, operationDocumentLoads, documentExportBandSource, localDataDir, openDocumentSessionsRef, syncStatusByDocumentId, documentTransferRef, documentEdited, focusedProgram, toolRunPanelNode, pluginSupervisorById, syncProgramIdentity, historyStore, importDocumentArchiveFile, windowMeasuresByWindowId, documentsView, setDocumentsView, currentDocument, renameDocument, openKeptFile, localCatalog, activeAppTitle, guestRecovery, exampleOptions, dispatchActiveExample, exportDocumentArchive } = useCoreState({ props });
  const shellScope = useShellScope();
  useLayoutEffect(() => {
    const retire = () => {
      const openingIds = overlayDialogs.filter(dialog => ownedDialogApp(dialog) === undefined).map(dialog => dialog.openingId);
      if (openingIds.length > 0) dispatch({ type: "RETIRE_DIALOGS", openingIds });
    };
    retire();
    return mountedWindowOwnersRef.subscribe(retire);
  }, [dispatch, mountedWindowOwnersRef, overlayDialogs, ownedDialogApp]);
  const { ShellDocumentSaveStateV1, documentLibraryViewV1, storedBackupV1, useBrowserDocumentNameV1, useBrowserDocumentOriginV1 } = documentsForShellV1(shellScope.rootRef);
  const libraryCoversPanels = React.useSyncExternalStore(documentLibraryViewV1.subscribe, () => documentLibraryViewV1.snapshot().shown, () => false);
  const { storage: menuBarStorage, ownsPage } = shellScope;
  const interruptedRuns = useInterruptedRunsV1({
    storage: menuBarStorage,
    program: focusedProgram,
    documentId: syncProgramIdentity !== null && syncProgramIdentity.pluginId === focusedProgram?.pluginId && syncProgramIdentity.appId === focusedProgram.appId ? syncProgramIdentity.documentId : null,
    instances: [...(session ? [session] : []), ...(panel?.spawnedApps ?? [])],
    loadedPlugins,
    supervisorById: pluginSupervisorById,
    panel: toolRunPanelNode,
  });
  const interruptedRun = interruptedRuns.offer;
  const keptArtifactSelections = useRef(new Map<number, KeptArtifactChoiceV1>());
  useEffect(() => { const live = new Set(overlayDialogs.map((dialog) => dialog.openingId)); for (const id of keptArtifactSelections.current.keys()) if (!live.has(id)) keptArtifactSelections.current.delete(id); }, [overlayDialogs]);
  const keptAny = localCatalog.documents.some((entry) => entry.surface !== undefined);
  const surfaceStarts = React.useMemo(() => ({ examples: exampleOptions, loadExample: (exampleId: string) => void dispatchActiveExample(exampleId), ...(keptAny || documentLibraryModeV1(localDataDir) ? { openRecent: { label: localizedLabelTextV1(LOCAL_DOCUMENT_COMMANDS_V1.recent.label, uiLocale), run: () => documentTransferRef.current.showDocuments() } } : {}) }), [exampleOptions, dispatchActiveExample, keptAny, uiLocale, setDocumentsView]);
  const menuBarShown = React.useSyncExternalStore(subscribeMenuBarVisibility, () => menuBarVisible(menuBarStorage), () => true);
  const focusedInteraction = programInteractions.forProgram(focusedProgram);
  const focusedSpawnedId = focusedProgram?.spawnedId ?? null;
  const interactionSelection = React.useMemo(
    () => interactionSelectionPortV1(focusedInteraction, shellScope.rootRef, focusedSpawnedId),
    [focusedInteraction, shellScope.rootRef, focusedSpawnedId],
  );
  useShellHeldControlsV1(shellScope.rootRef, uiLocale, showTransientNotice);
  const argumentHandle = focusedProgram ? loadedPlugins.find((entry) => entry.handle.pluginId === focusedProgram.pluginId)?.handle : undefined;
  const argumentInstanceId = focusedProgram?.instanceId;
  const argumentActor = currentBrowserActorUi?.sessionInstanceId === argumentInstanceId ? currentBrowserActorUi : undefined;
  const browserOnly = browserOnlyShellV1({ hostMode, hubConfigured: hubEnv !== null, dataDir: localDataDir, storage: browserStorageUsableV1() }) && !!session;
  const unsavedMarkerValue = React.useMemo(() => ({ saved: browserOnly ? withoutFailureReasonV1(currentSavedState) : currentSavedState, locale: uiLocale }), [browserOnly, currentSavedState, uiLocale]);
  const attachments = browserOnly && focusedProgram ? [...openDocumentSessionsRef.current.entries()].filter(([, entry]) => entry.scope === undefined && entry.plugin === argumentHandle && programOwnsDocumentV1(focusedProgram, entry)) : [];
  const attachment = browserDocumentAttachmentV1(attachments);
  const browserOwner = browserOnly && attachment.kind !== "ambiguous" ? focusedProgram : null;
  const browserOpen = attachment.kind === "folder" ? attachment : undefined;
  const browserPath = browserOpen?.path ?? (browserOwner && localDataDir !== undefined ? localFolderAutosavePathV1(localDataDir, browserOwner) : null);
  const browserFolder = browserPath === null ? null : sharedBrowserFolderV1();
  const browserDocumentState = useBrowserDocumentStateV1(
    browserFolder,
    browserPath,
    browserOpen === undefined ? null : { documentId: browserOpen.entry.documentId, clientInstanceId: browserOpen.entry.clientInstanceId, status: syncStatusByDocumentId[browserOpen.key] ?? null },
    async () => (!browserOwner ? null : (await argumentHandle?.readAppDocumentIdentity(browserOwner.instanceId))?.parent_document_id ?? null),
    syncProgramIdentity?.documentId ?? null,
    () => {
      const load = browserOwner ? programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(browserOwner), EMPTY_SHELL_HISTORY_PROJECTION_V1).reprojection : null;
      return load?.kind === "load" ? load.done : null;
    },
    focusedProgramKeyV1(browserOwner),
  );
  const libraryBinding = attachment.kind === "elsewhere" || attachment.kind === "folder" ? attachment.entry.persistenceBindings.find(binding => binding.kind === "browser") : undefined;
  const librarySaveStatus = libraryBinding && "entry" in attachment ? syncStatusByDocumentId[attachment.key] ?? attachment.entry.status ?? null : null;
  const libraryKey = libraryBinding?.key;
  const libraryFollowing = libraryBinding !== undefined && libraryBinding.epoch === undefined;
  const showBrowserSaveState = libraryBinding !== undefined
    || (session !== null && focusedApp !== null && shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE")));
  const browserDocumentName = unnamedAsUntitledV1(useBrowserDocumentNameV1(libraryKey), localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocale));
  const browserDocumentOrigin = useBrowserDocumentOriginV1(libraryKey);
  const documentName = browserDocumentName ?? currentDocument.name;
  supersedeGate.naming(documentName);
  const renameShownDocument = libraryFollowing ? undefined : () => { if (libraryKey === undefined) void documentTransferRef.current.renameCurrentDocument(); else documentLibraryViewV1.rename(libraryKey); };
  useDocumentTitleV1(ownsPage, brand?.windowTitle ?? activeAppTitle, documentName);
  const browserState = browserShownStateV1(browserDocumentState, browserOpen === undefined ? browserReopening : null, false);
  const browserAtRisk = attachment.kind === "ambiguous" || attachment.kind === "elsewhere"
    ? attachments.some(([key, entry]) => deriveSavedStateV1(syncStatusByDocumentId[key] ?? entry.status ?? null).kind !== "saved")
    : browserWouldLoseV1(browserState, documentEdited);
  useBeforeUnloadGuardV1(browserOnly && browserAtRisk);
  const libraryMode = documentLibraryModeV1(localDataDir);
  const browserRecovery = !browserOnlyShellV1({ hostMode, hubConfigured: hubEnv !== null, dataDir: localDataDir, storage: browserStorageUsableV1() }) ? null : (
    <BrowserRecoveryKeeperV1
      folder={sharedBrowserFolderV1()}
      path={libraryMode ? null : browserPath}
      appId={browserOwner?.appId ?? null}
      open={libraryMode || browserOpen === undefined ? null : { documentId: browserOpen.entry.documentId, saved: browserState === "saved" }}
      library={libraryMode ? libraryRecoveryV1(libraryKey === undefined ? null : { key: libraryKey, saved: deriveSavedStateV1(librarySaveStatus).kind === "saved" }) : undefined}
      onForget={forgetLocalFolder}
      storedBackup={storedBackupV1(uiLocale, libraryKey ?? (libraryMode ? recoveryDocumentV1(recoveryStorageV1("localStorage"))?.documentId : undefined))}
      onRestore={importDocumentArchiveFile}
      notify={(text) => showTransientNotice(text, "warning")}
      noticeLocale={() => uiLocale}
    />
  );
  const browserDocumentActions = useBrowserDocumentActionsV1({
    owner: () => browserOwner,
    path: () => browserPath,
    documents: () => localCatalog.documents,
    documentPath: (document) => localCatalogBindingV1(document).path,
    open: async (document, signal) => { await openKeptFile(document, signal); },
    create: async (signal) => { await documentTransferRef.current.newDocument(signal); },
    show: () => documentTransferRef.current.showDocuments(),
    missing: () => showTransientNotice(browserDocumentActionNoticeV1("missing", uiLocale), "warning"),
    failed: () => showTransientNotice(browserDocumentActionNoticeV1("failed", uiLocale), "warning"),
    schedule: (run) => run(),
    remember: (documentId, owner, path) => rememberLocalFolder({ documentId, pluginId: owner.pluginId, appId: owner.appId, folder: { kind: "path", path } }),
  }, browserOwner);
  const browserDocuments = !oldDocumentBarShownV1(libraryMode, browserOwner !== null, libraryBinding !== undefined) || !browserOwner ? null : (
    <BrowserDocumentsWithActionsV1
      folder={browserFolder}
      path={browserPath}
      appId={browserOwner.appId}
      locale={uiLocale}
      state={browserState}
      edited={documentEdited}
      compact={mobile}
      openId={browserOpen?.entry.documentId ?? null}
      catalogCount={localCatalog.documents.length}
      actions={browserDocumentActions}
      onForget={forgetLocalFolder}
      onExport={() => void documentTransferRef.current.exportDocumentArchive()}
    />
  );
  const openingSaved = browserOnly && browserState === "opening" && browserOpen !== undefined;
  browserOpeningRef.current.shown = browserOnly ? browserState : null;
  browserOpeningRef.current.starting = !error && (session ? !initialExampleReady : shellPluginCanvasStatus === "loading");
  const openingProgress = React.useSyncExternalStore(historyStore.subscribe, () => (openingSaved && browserOwner ? programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(browserOwner), EMPTY_SHELL_HISTORY_PROJECTION_V1).reprojection : null), () => null);
  const cancelOpening = (): void => {
    if (browserOpen === undefined) return;
    browserOpeningRef.current.cancellations += 1;
    browserOpen.entry.cancel?.abort();
    closeDocument(browserOpen.key, browserOpen.entry.clientInstanceId);
  };
  const pictured = useLastPictureShownV1();
  const importRunning = React.useSyncExternalStore(subscribeOperationTasksV1, () => importOperationTasksV1(scopedOperationTasksSnapshotV1(documentTransferRef)).length > 0, () => false);
  const lastPictureKeeper = browserPath === null || browserOpen === undefined ? null : (
    <LastPictureKeeperV1
      folder={sharedBrowserFolderV1()}
      path={browserPath}
      open={{ documentId: browserOpen.entry.documentId, clientInstanceId: browserOpen.entry.clientInstanceId, saved: browserState === "saved" }}
      shell={() => shellScope.rootRef.current}
    />
  );
  const argumentOptionsValue = React.useMemo(() => {
    const surface = argumentActor === undefined ? undefined : [...argumentActor.windows][0];
    return {
      options: surface !== undefined ? actorArgumentOptions(argumentActor!, surface[0], surface[1], uiLocale) : mountedArgumentOptions(argumentHandle, argumentInstanceId ?? -1, uiLocale),
      selection: (domain: string | undefined) => interactionSelectionIdsV1(focusedInteraction.get(), domain),
    };
  }, [argumentHandle, argumentInstanceId, argumentActor, uiLocale, focusedInteraction]);
  return (
    <InteractionSelectionContextV1.Provider value={interactionSelection}>
    <TransientNoticePortContext.Provider value={showTransientNotice}>
    {browserRecovery}
    {lastPictureKeeper}
    {lastPictureShownHereV1(libraryMode, browserOnlyShellV1({ hostMode, hubConfigured: hubEnv !== null, dataDir: localDataDir, storage: browserStorageUsableV1() })) ? (
      <LastPictureViewV1 folder={sharedBrowserFolderV1()} locale={uiLocale}>
        <OperationDocumentLoadBand loads={operationDocumentLoads} locale={uiLocale} />
      </LastPictureViewV1>
    ) : libraryMode ? <OperationDocumentLoadBand loads={operationDocumentLoads} locale={uiLocale} /> : null}
    <ArgumentOptionsContext.Provider value={argumentOptionsValue}>
    <BoardSessionFactoryContext.Provider value={boardSessionFactory}>
    <SetWindowTitleContext.Provider value={setWindowTitle}>
    <SetWindowIconContext.Provider value={setWindowIcon}>
    <AppKeybindingsContext.Provider value={keysByActionId}>
    <AppArgumentKeybindingsContext.Provider value={session?.app.keybindings ?? NO_APP_KEYBINDINGS}>
    <UnsavedMarkerContext.Provider value={unsavedMarkerValue}>
    <AppCatalogueContext.Provider value={appCatalogue}>
    <ShownDocumentContextV1.Provider value={{ name: documentName, program: session === null ? "" : `${session.pluginId}.${session.app.id}`, locale: uiLocale, origin: libraryKey === undefined ? undefined : browserDocumentOrigin }}>
    <UiKeybindingsProvider bindings={controlKeybindings}>
    <HistoryShortcutSettingsContext.Provider value={(focusedApp ?? session?.app) ? { controllerId: (focusedApp ?? session!.app).controllerId, overrides: uiKeybindingOverrides } : null}>
    <UiPresenceOverlayContext.Provider value={timeTravelPeers.overlay}>
    <RowActionRefusalsContext.Provider value={rowActionRefusals}>
    <PluginSurfaceActionsContext.Provider value={requestContextMenu}>
    <ShellContextMenuFallbackContext.Provider value={buildShellContextMenuItems}>
    <SurfaceStartsContextV1.Provider value={surfaceStarts}>
    <OperationRevealDelayContext.Provider value={operationRevealDelay}>
    <ShellFaultBoundary boundaryId="shell-root" fallbackLabel={shellLabel("ui.common.renderError")}>
    <UIFindProvider>
      <LevelProvider level="base">
        {props.hostPorts?.samples !== undefined && session && initialExampleReady && !error && !(mobile && mobilePanel?.visible) && browserState !== "opening" && browserState !== "unopened" && browserState !== "diverged" ? (
          <ShellSampleOfferV1 key={session.instanceId} port={props.hostPorts.samples} session={session} locale={uiLocale} controllerId={(focusedApp ?? session.app).controllerId} historyStore={historyStore} measures={windowMeasuresByWindowId} onAction={onAction} />
        ) : null}
        {openingSaved ? <BrowserDocumentOpeningV1 locale={uiLocale} progress={openingProgress} onCancel={cancelOpening} /> : null}
        <div
          className="flex h-full min-h-0 w-full flex-col bg-transparent"
          inert={openingSaved}
          data-level="base"
          data-semio-os-ready={session && initialExampleReady && !error ? "" : undefined}
          data-semio-artifact-id={agentBridgeInstances[0]?.artifactRef}
          ref={historyDomRef}
        >
          <GuestRecoveryNotice recovery={guestRecovery} locale={uiLocale} />
          <UnloadedDocumentsNotice locale={uiLocale} />
          {hubEnv && hubSessionCapability !== null && verifiedSessionAuthority === null ? <SessionAuthorityNotice state={identityOffline ? "unavailable" : "pending"} locale={uiLocale} onCancel={cancelSessionAuthorityBootstrap} /> : null}
          {Object.values(bootstrapUiByDocument).length > 0 ? (
            <NoticeStack data-semio-notice-stack="bootstrap" className="top-workbench left-1/2 -translate-x-1/2">
              {Object.entries(bootstrapUiByDocument).map(([runtimeKey, status]) => (
                <NoticeCell key={runtimeKey}><BootstrapStatusNotice status={status} locale={uiLocale} onCancel={() => closeDocument(runtimeKey)} /></NoticeCell>
              ))}
            </NoticeStack>
          ) : null}
          {Object.values(executionTargetUiByDocument).length > 0 ? (
            <NoticeStack data-semio-notice-stack="execution-target" className="top-workbench left-1/2 mt-double -translate-x-1/2">
              {Object.entries(executionTargetUiByDocument).map(([runtimeKey, status]) => (
                <NoticeCell key={runtimeKey}><ExecutionTargetStatusNotice status={status} locale={uiLocale} onCancel={() => closeDocument(runtimeKey)} /></NoticeCell>
              ))}
            </NoticeStack>
          ) : null}
          {Object.values(spaceArtifactCreationUi).length > 0 || spaceArtifactCreationCatalogUi !== null ? (
            <NoticeStack data-semio-notice-stack="artifact-creation" className="top-workbench left-double max-w-[28rem]">
              {spaceArtifactCreationCatalogUi === null ? null : <NoticeCell><ArtifactCreationCatalogNotice status={spaceArtifactCreationCatalogUi} locale={uiLocale} /></NoticeCell>}
              {Object.values(spaceArtifactCreationUi).map((status) => (
                <NoticeCell key={status.requestId}><ArtifactCreationProgressNotice state={status} locale={uiLocale} onCancel={cancelSpaceArtifactCreation} onOpen={openReadySpaceArtifactCreation} /></NoticeCell>
              ))}
            </NoticeStack>
          ) : null}
          {inferencePortRuntimeKey !== null && inferencePort !== undefined && documentServices.some((entry) => entry.owner === inferencePort.owner && entry.serviceId === inferencePort.serviceId) ? (
            <FloatingPane data-semio-floating-pane="installed-service" className="top-workbench left-1/2 w-[28rem] -translate-x-1/2 text-sm" scrollClassName="px-double py-single">
              <InstalledServicePanelV1 presentation={documentServices.find((entry) => entry.owner === inferencePort.owner && entry.serviceId === inferencePort.serviceId)!} status={inferencePort} locale={uiLocale} onAction={(action) => dispatchInferencePortIntent(inferencePortRuntimeKey, action)} />
            </FloatingPane>
          ) : null}
          {directoryBootstrapUi.kind !== "idle" ? (
            <NoticeStack className="top-workbench right-double">
              <NoticeCell><DirectoryBootstrapStatusNotice state={directoryBootstrapUi} locale={uiLocale} onCancel={cancelDirectoryBootstrap} /></NoticeCell>
            </NoticeStack>
          ) : null}
          {hubWorkspaceOpen ? (
            <FloatingPane data-elevation-root="" data-semio-floating-pane="hub-workspace" className="top-workbench left-1/2 max-h-[80vh] w-full max-w-[44rem] -translate-x-1/2">
              <HubWorkspace
                port={hubConnectionPort}
                locale={uiLocale}
                activeSpaceId={openSpaceId}
                onlineUserIds={hubOnlineUserIds}
                onOpenSpace={(spaceId) => navigateShellUri(`/spaces/${spaceId}`)}
                onClose={() => {
                  setHubWorkspaceOpen(false);
                  if (hostMode) navigateHistory(sessionRouteRef.current ?? "/");
                }}
              />
            </FloatingPane>
          ) : null}
          {spaceAdministration !== null ? (
            <FloatingPane data-semio-floating-pane="space-administration" className="top-workbench left-1/2 max-h-[70dvh] w-full max-w-[36rem] -translate-x-1/2" scrollClassName="overscroll-contain">
              <SpaceAdministrationPane
                spaceId={spaceAdministration.spaceId}
                phase={spaceAdministration.phase}
                page={spaceAdministration.page}
                receiptSha256={spaceAdministration.receiptSha256}
                code={spaceAdministration.code}
                inviteCapabilityPending={spaceAdministration.inviteCapabilityPending}
                inviteCapabilityStatus={spaceAdministration.inviteCapabilityStatus}
                onIntent={dispatchSpaceAdministrationIntent}
              />
            </FloatingPane>
          ) : null}
          {routeAdmissionNotice === null ? null : (
            <NoticeStack orientation="horizontal" role="status" aria-live="polite" data-semio-route-admission={routeAdmission} className="bottom-[var(--footer-band-height)] left-1/2 z-40 max-w-[90vw] -translate-x-1/2">
              <NoticeCell>{routeAdmissionNotice.text}</NoticeCell>
              {routeAdmissionNotice.action === null ? null : (
                <Button icon="arrow-right" type="button" variant="outline" data-semio-route-admission-action="" onClick={openHubWorkspace}>
                  {routeAdmissionNotice.action}
                </Button>
              )}
            </NoticeStack>
          )}
          <CreationProgressBand locale={uiLocale} />
          {documentsView === null ? null : <LocalDocumentsDialogV1 documents={namedLocalDocumentsV1(localCatalog.documents, localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocale))} currentId={currentDocument.id} renaming={documentsView.renaming} request={documentsView} locale={uiLocale} onClose={() => setDocumentsView(null)} onRename={(documentId, name) => { void renameDocument(documentId, name); }} onOpen={(document) => { setDocumentsView(null); if (browserOnly) browserDocumentActions.openDocument(document); else void openKeptFile(document, new AbortController().signal); }} />}
          <SupersedeDialogV1 gate={supersedeGate} locale={uiLocale} />
          {closePrompt === null ? null : <DocumentCloseDialog name={closePrompt.name} locale={uiLocale} failure={closePrompt.failure} saving={closePrompt.phase === "saving"} onKeep={closePrompt.onKeep} onRetry={closePrompt.onRetry} onSaveFile={closePrompt.onSaveFile} onDiscard={closePrompt.onDiscard} />}
          {transientNotice ? <TransientNotice notice={transientNotice} closeLabel={shellLabel("ui.common.close")} onClose={() => dispatch({ type: "SET_TRANSIENT_NOTICE", value: null })} /> : null}
          {installingPluginIds.length > 0 || commandStalls.length > 0 ? (
            <NoticeStack data-semio-notice-stack="install" className="top-[var(--navbar-band-height)] left-1/2 max-w-[90vw] -translate-x-1/2">
              {installingPluginIds.length === 0 ? null : (
                <NoticeActionRow
                  role="status"
                  aria-live="polite"
                  data-semio-plugin-install=""
                  data-plugin-install-ids={installingPluginIds.join(",")}
                  text={pluginInstallBandTextV1(installingPluginIds.map((programId) => parseHubProgramIdV1(programId)?.pluginId ?? programId), uiLocale, pluginInstallProgress)}
                  action={{ label: pluginInstallCancelTextV1(uiLocale), onPress: cancelPluginInstalls }}
                  actionProps={{ "data-semio-plugin-install-cancel": "" }}
                >
                  {pluginInstallProgress ? <progress className="ml-single align-middle" data-semio-plugin-install-progress="" value={pluginInstallProgress.completedBytes} max={pluginInstallProgress.totalBytes} aria-label={pluginInstallBandTextV1(installingPluginIds, uiLocale, pluginInstallProgress)} /> : null}
                </NoticeActionRow>
              )}
              {commandStalls.length === 0 ? null : (
                <SharedBorderRow orientation="vertical" role="status" aria-live="polite" data-semio-command-stall="">
                  {commandStalls.map((stall) => (
                    <NoticeActionRow
                      key={stall.id}
                      data-semio-command-stall-id={stall.id}
                      data-command-id={stall.commandId ?? ""}
                      text={commandStallLineV1(stall, loadedPlugins, panel?.spawnedApps ?? [], session ?? null, uiTerminology, uiLocale, commandStallClockMs)}
                      action={{ label: commandStallCancelTextV1(uiLocale), onPress: () => commandStallWatch.cancel(stall.id) }}
                      actionProps={{ "data-semio-command-stall-cancel": "" }}
                    >
                      {(() => {
                        const progress = stall.progress?.();
                        if (progress === undefined) return null;
                        const label = commandStallProgressTextV1(progress, uiLocale);
                        return <progress className="ml-single align-middle" data-semio-command-stall-progress="" value={progress.total === undefined ? undefined : progress.done} max={progress.total} aria-label={label} title={label} />;
                      })()}
                    </NoticeActionRow>
                  ))}
                </SharedBorderRow>
              )}
            </NoticeStack>
          ) : null}
          <PanelDockProvider dock={dock} onTabDockDrop={handleTabDockDrop} onTreeUnitDockDrop={handleTreeUnitDockDrop}>
            <Layout
              mobile={mobile}
              mobilePanel={libraryCoversPanels ? undefined : mobilePanel}
              navbar={
                <Navbar
                  items={[...(!menuBarShown ? [] : [{ key: "menuBar", content: <ShellMenuBar items={searchItems} app={focusedApp ?? session?.app ?? null} locale={uiLocale} terminology={uiTerminology} mobile={mobile} document={documentName === null ? undefined : { label: renameShownDocument === undefined ? documentName : localDocumentTextV1("rename", uiLocale, documentName), onSelect: renameShownDocument }} /> }]), ...navbarItems, ...(showBrowserSaveState ? [{ key: "browserSaveState", content: <ShellDocumentSaveStateV1 locale={uiLocale} status={libraryBinding ? librarySaveStatus : undefined} following={libraryBinding ? libraryFollowing : undefined} /> }] : []), ...(documentName === null ? [] : [{ key: "documentName", className: menuBarShown ? "shrink max-[480px]:hidden" : "shrink", content: renameShownDocument === undefined ? <span className="truncate">{documentName}</span> : <CurrentDocumentNameV1 name={documentName} locale={uiLocale} onRename={renameShownDocument} /> }])]}
                  showFullscreenToggle={!mobile}
                  onFullscreenToggle={() => onCommand({ owner: "os", commandId: "os.toggleFullscreen" })}
                />
              }
              subnavbar={
                activeTutorial ? (
                  <TutorialBar
                    title={resolveManifestLabel(activeTutorial.title, uiTerminology, uiLocale)}
                    durationMs={activeTutorial.durationMs}
                    playing={tutorialPlaying}
                    rate={tutorialRate}
                    muted={tutorialMuted}
                    captionsOn={tutorialCaptionsOn}
                    recording={tutorialRecording}
                    recordAvailable={tutorialRecorderAvailable}
                    chapters={tutorialChapterMarkers}
                    clock={tutorialClock}
                    onPlayPause={playPauseTutorial}
                    onStop={stopTutorial}
                    onSeek={seekTutorial}
                    onRateChange={(value) => dispatch({ type: "SET_TUTORIAL_RATE", value })}
                    onMutedChange={(value) => dispatch({ type: "SET_TUTORIAL_MUTED", value })}
                    onCaptionsChange={(value) => dispatch({ type: "SET_TUTORIAL_CAPTIONS", value })}
                    onRecordToggle={toggleTutorialRecording}
                    onAddChapter={addTutorialChapter}
                  />
                ) : undefined
              }
              footer={<Footer items={footerItems} />}
              subfooter={
                focusedTimeTravel !== null || focusedReprojection !== null || currentCheckIn !== undefined || folderReconnectOffer !== null || browserDocuments !== null || interruptedRun !== null || importRunning ? (
                  <div data-semio-bottom-bands="" className="flex w-full flex-col items-stretch">
                    {browserDocuments}
                    {folderReconnectOffer === null || browserOnly ? null : (
                      <LocalFolderReconnectBand
                        label={String(shellLabel("ui.sync.reconnect.label"))}
                        message={String(shellLabel("ui.sync.reconnect.message", { folder: localFolderNameV1(folderReconnectOffer.folder.path) }))}
                        reconnect={String(shellLabel("ui.sync.reconnect.attach"))}
                        forget={String(shellLabel("ui.sync.reconnect.forget"))}
                        busy={folderReconnectBusy}
                        onReconnect={() => reconnectLocalFolder(folderReconnectOffer)}
                        onForget={() => forgetLocalFolder(folderReconnectOffer.documentId)}
                      />
                    )}
                    {focusedTimeTravel === null || focusedApp === null ? null : <TimeTravelBand session={focusedTimeTravel} terminology={uiTerminology} locale={uiLocale} controllerId={focusedApp.controllerId} onAction={onActionStable} />}
                    {pictured ? null : <OperationDocumentLoadBand loads={operationDocumentLoads} locale={uiLocale} />}
                    <OperationImportBand locale={uiLocale} owner={documentTransferRef} />
                    <DocumentExportBands source={documentExportBandSource} locale={uiLocale} />
                    {focusedReprojection === null || focusedApp === null ? null : <HistoryReprojectionStatus reprojection={focusedReprojection} locale={uiLocale} sessionOpen={focusedTimeTravel !== null} controllerId={focusedApp.controllerId} onAction={onActionStable} />}
                    {currentCheckIn === undefined || currentDocumentRuntimeKey === null ? null : (
                      <SharedBorderRow role="status" aria-live="polite" data-semio-checkin-band={currentCheckIn.status.phase} className="text-sm">
                        <NoticeCell className="flex-row items-center"><span id="s-checkin-status">{checkinStatusText(currentCheckIn.status, uiLocale)}</span></NoticeCell>
                        {isTerminalDocumentCheckInPhaseV1(currentCheckIn.status.phase) ? (
                          <Button icon="x" type="button" variant="outline" id="s-checkin-dismiss" onClick={() => dismissHubCheckIn(currentDocumentRuntimeKey)}>
                            {shellLabel("ui.common.close")}
                          </Button>
                        ) : (
                          <>
                            {currentCheckIn.status.progress.totalUnits > 0 ? (
                              <SharedBorderRowCell>
                                <progress value={currentCheckIn.status.progress.completedUnits} max={currentCheckIn.status.progress.totalUnits} aria-label={checkinStatusText(currentCheckIn.status, uiLocale)} />
                              </SharedBorderRowCell>
                            ) : null}
                            <Button icon="x" type="button" variant="outline" id="s-checkin-abort" onClick={() => cancelHubCheckIn(currentDocumentRuntimeKey)}>
                              {checkinAbortText(uiLocale)}
                            </Button>
                          </>
                        )}
                      </SharedBorderRow>
                    )}
                    {interruptedRun === null ? null : (
                      <InterruptedRunBand
                        run={interruptedRun.marker.label}
                        toolId={interruptedRun.marker.toolId}
                        locale={uiLocale}
                        onRestart={interruptedRun.restart === null ? null : () => void onActionStable(actionBindingToActionDescriptor(interruptedRun.restart!))}
                        onDismiss={() => interruptedRuns.dismiss(interruptedRun.marker)}
                      />
                    )}
                  </div>
                ) : undefined
              }
              panels={libraryCoversPanels ? undefined : Object.fromEntries(ANCHORS.map((anchor) => [anchor, buildPanelProps(anchor)])) as Record<Anchor, ReturnType<typeof buildPanelProps>>}
              canvasStatus={shellPluginCanvasStatus}
              canvasSkeleton={<CanvasSkeleton label={shellLabel("ui.common.loadingPlugins")} />}
              canvas={
                <ShellFaultBoundary boundaryId="route-canvas" fallbackLabel={shellLabel("ui.common.renderError")}>
                  <DocumentOpeningGateV1 folder={sharedBrowserFolderV1()} path={browserPath} appId={browserOwner?.appId ?? null} locale={uiLocale} onForget={forgetLocalFolder} storedBackup={(documentId) => { const kept = openDocumentSessionsRef.current.get(documentId)?.persistenceBindings.find((binding) => binding.kind === "browser"); return kept === undefined ? undefined : storedBackupV1(uiLocale, kept.key ?? documentId); }}>{canvas}</DocumentOpeningGateV1>
                </ShellFaultBoundary>
              }
            />
          </PanelDockProvider>
        </div>
        <UISearch items={searchItems} open={searchOpen} onOpenChange={(value) => dispatch({ type: "SET_SEARCH_OPEN", value })} />
        <UIFind open={findOpen} onOpenChange={(value) => dispatch({ type: "SET_FIND_OPEN", value })} />
        <TextSelectionContextMenuHost />
        <ContextMenuController
          title={shellContextMenuTitleLabel}
          open={shellContextMenu != null}
          position={shellContextMenu}
          items={shellContextMenu?.items ?? []}
          onOpenChange={(open) => {
            if (!open) setShellContextMenu(null);
          }}
        />
        {session && activeIntroduction && introductionStepIndex != null && (
          <UIIntroduction
            introduction={brand?.introduction ?? resolveIntroductionDefinition(activeIntroduction, appLabelsOverlay, uiTerminology, uiLocale)}
            stepIndex={introductionStepIndex}
            completedInteractionIndices={introductionCompletedInteractions}
            onStepIndexChange={(value) => dispatch({ type: "SET_INTRODUCTION_STEP", value })}
            onDismiss={dismissIntroduction}
          />
        )}
        {activeTutorial && (
          <>
            <TutorialCaptionsHost tutorial={activeTutorial} clock={tutorialClock} captionsOn={tutorialCaptionsOn} terminology={uiTerminology} locale={uiLocale} />
            <TutorialVideoOverlayHost tutorial={activeTutorial} clock={tutorialClock} muted={tutorialMuted} playing={tutorialPlaying} rate={tutorialRate} />
            <TutorialGhostPointerHost tutorial={activeTutorial} clock={tutorialClock} />
          </>
        )}
        {overlayDialogs.map((overlayDialog, index) => {
            const dialogSource = overlayDialog.target?.origin ?? overlayDialog.origin;
            const dialogProgram = shellDialogProgramV1(overlayDialog);
            const current = () => ownedDialogApp(overlayDialog) !== undefined;
            const dialog = ownedDialogApp(overlayDialog)?.dialogs?.find(entry => entry.id === overlayDialog.dialogId);
            if (!dialog) return null;
            const resolved = resolveDialogDefinition(dialog, appLabelsOverlay, uiTerminology, uiLocale, localPrograms.map((entry) => entry.manifest), selectedSpaceArtifactKinds);
            const keptDef = resolved.args.length === 1 && resolved.args[0]?.schema.kind === "string" && resolved.args[0].schema.format?.kind === "artifactRef" && resolved.args[0].schema.optionSource?.kind === "keptArtifact" ? resolved.args[0] : undefined;
            const coordinate = keptDef?.schema.kind === "string" && keptDef.schema.optionSource?.kind === "keptArtifact" ? keptDef.schema.optionSource.coordinate : undefined;
            const keptChoices = coordinate === undefined ? [] : keptArtifactChoicesV1(localCatalog.documents, loadedPlugins, pluginOpInFlightRef.current, coordinate);
            const artifactKindArgIds = resolved.args.filter((def) => def.schema.kind === "string" && def.schema.format?.kind === "artifactKind").map((def) => def.id);
            const creationCatalog = artifactKindArgIds.length > 0 ? selectedSpaceArtifactCreationCatalog : null;
            const choiceRevisions = creationCatalog === null ? undefined : Object.fromEntries(artifactKindArgIds.map((id) => [id, creationCatalog.choiceRevision]));
            return (
              <OwnedShellDialog
                key={overlayDialog.openingId}
                owner={overlayDialog}
                active={index === overlayDialogs.length - 1}
                dialog={resolved}
                renderField={(def, value, onChange, field) => def.id === keptDef?.id ? <KeptArtifactFieldV1 choices={keptChoices} locale={uiLocale} value={value} field={field} onChange={(selected) => { const choice = keptChoices.find((entry) => entry.value === selected); if (choice) { keptArtifactSelections.current.set(overlayDialog.openingId, choice); onChange(selected); } }} /> : renderStagedArgControl(def, value, onChange, false, field, { selection: (domain) => interactionSelectionIdsV1(programInteractions.forProgram(dialogProgram).get(), domain) })}
                notice={creationCatalog === null ? undefined : <ArtifactCreationCatalogNotice status={creationCatalog} locale={uiLocale} hasChoices={creationCatalog.kinds.length > 0} />}
                choiceRevisions={choiceRevisions}
                isCurrent={current}
                close={closeOwnedDialog}
                dispatch={(action, origin, args) => {
                  if (action === resolved.submitAction && keptDef && coordinate) {
                    const witness = keptArtifactSelections.current.get(overlayDialog.openingId);
                    const fresh = keptArtifactChoicesV1(localCatalogRef.current.documents, loadedPluginsRef.current, pluginOpInFlightRef.current, coordinate).find((entry) => entry.value === args?.[keptDef.id]);
                    keptArtifactSelections.current.delete(overlayDialog.openingId);
                    if (!witness || !fresh || !sameKeptArtifactChoiceV1(witness, fresh)) return;
                  }
                  onAction({
                  controllerId: dialogSource.controllerId,
                  action,
                  args,
                  targetProgram: dialogProgram,
                  shortcutWindow: overlayDialog.window ?? { id: null, mount: null },
                }, origin, false, { isCurrent: current, started: () => {} });
                }}
              />
            );
          })}
        <StagedActionDialog host={stagedActions} />
        <OpenSecretPrompt host={openSecretPrompts} locale={uiLocale} />
        <OpenWithPrompt host={openWithPrompts} locale={uiLocale} />
      </LevelProvider>
    </UIFindProvider>
    </ShellFaultBoundary>
    </OperationRevealDelayContext.Provider>
    </SurfaceStartsContextV1.Provider>
    </ShellContextMenuFallbackContext.Provider>
    </PluginSurfaceActionsContext.Provider>
    </RowActionRefusalsContext.Provider>
    </UiPresenceOverlayContext.Provider>
    </HistoryShortcutSettingsContext.Provider>
    </UiKeybindingsProvider>
    </ShownDocumentContextV1.Provider>
    </AppCatalogueContext.Provider>
    </UnsavedMarkerContext.Provider>
    </AppArgumentKeybindingsContext.Provider>
    </AppKeybindingsContext.Provider>
    </SetWindowIconContext.Provider>
    </SetWindowTitleContext.Provider>
    </BoardSessionFactoryContext.Provider>
    </ArgumentOptionsContext.Provider>
    </TransientNoticePortContext.Provider>
    </InteractionSelectionContextV1.Provider>
  );
}

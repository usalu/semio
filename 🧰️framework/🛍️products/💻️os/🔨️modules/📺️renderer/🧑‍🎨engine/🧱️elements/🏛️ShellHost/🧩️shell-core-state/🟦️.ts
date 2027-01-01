import { createWindowMountRegistryV1 } from "../⌨️window-scope/mount.ts";
import { retireWindowUtilityRegistersV1, type VersionedRegisterCellV1 } from "../🎯️input-ledger/🟦️.ts";
/** 🧩️ The shell's base state: scope, locale and device, the shell reducer, history and interaction stores, panel, dialog and tutorial state, the extra-window registry, operation settling, surface switching, tree windows and the built-node stores.
 *
 * 🧱️ Child hook module of {@link ../🟦️.tsx | ShellHost}: `useShellCoreState` runs the original statements in order and returns the bindings later hooks and the render read; the parent merges them into the shared core object.
 */

import { documentsForShellV1 } from "../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { presentValueFormsV1, useSeededStagedArgsV1 } from "../📸️present-values/🟦️.ts";
import type { TransientNotice } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { type ShellDialogOriginV1, type ShellDialogWindowV1 } from "../🗨️dialog-origin/🟦️.ts";
import { type DocumentCheckInStatusV1 } from "@semio-tech/framework/document/check-in";
import { OwnedTutorialRunV1, type TutorialInverseV1 } from "../🗨️dialog-origin/🎥️tutorial/🟦️.ts";
// #region 🔌️Adapters
import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useSyncExternalStore,
  useRef,
  useState
} from "../../⚛️react-port/🟦️.ts";
import {
  type ActionDispatchLifecycleV1,
  type AppDefinition,
  type AppRole,
  type Effect,
  type HistoryPatch,
  type LocalizedLabel,
  type PluginRegistryEntry,
  type ContributorInstance,
  resolvePluginHostConfig,
  type ShellBrand,
  type BuiltNode,
  type UiDirtyScope,
  type Fault,
  type Severity
} from "@semio-tech/framework";
import { type DocumentScope } from "@semio-tech/framework/document/scope";
import { type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import type { ShellLabelTextV1 } from "../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { createDocumentLoadGateV1 } from "../⏳️document-load-gate/🟦️.ts";
import {
  createSealedInstanceLedgerV1,
  createSessionAppSwitchGateV1,
  createSessionWorkLedgerV1,
  createShellSessionLaneV1,
  sealedInstanceDropTextV1,
  sealedInstanceDropV1
} from "../🔀️surface-switch/🟦️.ts";
import { SpawnedWorkspaceStoreV1 } from "../🪟️spawned-program/🗂️workspace/🟦️.ts";
import { interactionTargetV1 } from "../🪟️spawned-program/interaction-target.ts";
import { programHistoryKeyV1, programHistoryProjectionsAfterPatchV1, createProgramHistoryStoreV1, spawnedIdOfWindowInstanceV1, spawnedPanelBodyKeyV1, createSpawnedRefreshLedgerV1 } from "../🪟️spawned-program/🟦️.ts";
import { type InputOutcomeV1, type ShellInputActionV1 } from "../🎯️input-ledger/🟦️.ts";
import type { LocalDocument, UiPreferencesConfigMutation } from "@semio-tech/framework/config/mutations";
import {
  type ContextMenuItem,
  DEFAULT_UI_DRIVER,
  elementsSurfaceDeviceIsMobile,
  type IconName,
  type NavbarItem,
  type TutorialClock,
  UI_TERMINOLOGY_NATIVE,
  type UiLocale,
  useLabel,
  useUiDevice,
  useShellScope
} from "@semio-tech/ui-react";
import { readUiPreferences, resolveUiPreferences, subscribeUiPreferences, useOperationRevealDelayV1 } from "../../🎚️UiPreferences/🟦️.ts";
import { type TreeWindowContextValue } from "../../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { LocalDocumentOwnerRegistryV1, type LocalDocumentOwnerV1 } from "../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { StagedActionHost } from "../📝️staging/session.ts";
import { OpenSecretPromptHostV1 } from "../🔑️secret-prompt/🟦️.tsx";
import { OpenWithPromptHostV1 } from "../🧭️open-with/🟦️.tsx";
import { LocalSourceRevisionRegistryV1 } from "../../🛠️ShellHelpers/📝️source-revision/registry.ts";
import { UiDocumentStore } from "../../📃️UiDocumentStore/🟦️.tsx";
import { parsePanelState, type SpawnedAppEntry } from "../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import { type ActiveSession, type LoadedProgramState, localProgramsV1, type SpaceProgramEntry } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { EMPTY_SHELL_DEFAULTS, EMPTY_SHELL_LOCKS, type FrameworkOsDefaults, isEphemeralShellBrand, resolveBootExampleId, type ResolvedShellLocks } from "../../🐚️Shell/🔒️boot-and-locks/🟦️.ts";
import { type ExtraWindowInstance, ownedByReplacedInstanceV1, windowKeyRetiredV1 } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { useExclusivePanelDispatchV1 } from "../🪟️panel-exclusivity/🟦️.ts";
import { createProgramInteractionStoresV1, createShellStoreV1, initialShellState, shellReducer } from "../../🐚️Shell/🕹️shell-store/🟦️.ts";
import type { ViewModel } from "../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { leftoverOverlayCarryingSelectionV1, leftoverOverlayCarryingUtilityV1, leftoverWorldArmedWindowOverlayV1, leftoverWorldSelectionOverlayV1, leftoverWorldWindowOverlayV1, publishLeftoverWorldSelectionV1, retireWorldOverlaysV1 } from "../../🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { clearPendingWorldProjections, World3dWindowViewRegistryV1 } from "../../🌐️World3dHost/🪟️window-view-store/🟦️.tsx";
import { type CommittedExampleV1, navbarExampleIdFromHistoryUpserts } from "../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { ClipboardActionQueue } from "../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { interactionViewFromLeftoverOutput, leftoverInteractionStateV1 } from "../../🛠️ShellHelpers/🔩️plumbing/🎮️leftover-views/🟦️.ts";
import type { SupersedeSaveV1 } from "../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { type DocumentTransferNoticeV1, type DocumentTransferDetailV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import type { DocumentLoadEndV1 } from "../⏳️document-load-gate/🟦️.ts";
import {
  createTreeWindowSchedulerV1,
  createTreeWindowContextV1,
  type PanelTreeConfigCacheV1,
  type TreeWindowHostV1,
  type TreeWindowSchedulerV1
} from "../../🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx";
import {
  EMPTY_SHELL_HISTORY_PROJECTION_V1,
  shellHistoryProjectionAfterPatchV1,
  type ShellHistoryProjectionV1,
  historyPatchShouldApplyV1
} from "../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { resolveManifestLabel, shellLabelLocale, syncShellLabelLocale } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { type UiRefreshCache } from "../../🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { isPluginInstanceRetiredV1, leftoverInspectionPanelHash, type PluginWasmHandle, type PluginOperationCompletion } from "../../🔌️PluginRuntime/🟦️.tsx";
import { createShellRouteLedgerV1 } from "../🧭️route-ledger/🟦️.ts";
import type { PluginCatalog } from "@semio-tech/framework";
// #endregion 🔌️Adapters
import { resolveRequiredHostApps } from "../🪪️host-bootstrap/🟦️.tsx";
import type { InstalledServicePresentationV1 } from "@semio-tech/framework/inference/service";
import type { ReactNode } from "../../⚛️react-port/🟦️.ts";
import type { ShellHostPortsV1 } from "../🪝️host-ports/🟦️.ts";
import { inputBarrierForRootV1 } from "../../🚦️input-order/🟦️.ts";
import { createShellKeyboardV1 } from "../⏸️held-command/🟦️.ts";
import { createOperationDocumentLoadsV1, createOperationSettleV1 } from "../🏁️operation-settle/🟦️.ts";
import type { SpawnedRefreshSlotV1 } from "../🛫️spawned-session/🔶️document-services/🧵️refresh-coalescing/🟦️.ts";
import { createBuiltNodeStoreCacheV1, logUnlessRetiredV1, requiredHostPanelLeafId, windowStoreKeyV1 } from "../🧱️built-node-stores/🟦️.ts";
import type { Dispatch, RefObject, SetStateAction } from "../../⚛️react-port/🟦️.ts";
import type { ShellState } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import type { SpaceArtifactCreationCatalogAuthorityV1 } from "../🧾️space-artifact-creation/🟦️.ts";
import { type AppSurfaceSessionFactory } from "@semio-tech/framework/canvas/react-renderer";

import type { BrowserActorActionResultV1, BrowserActorMountedDownloadRequestV1, BrowserActorMountedDownloadReceiptV1, SignedOriginalMediaInput, BrowserActorNaturalSourceStepV1 } from "@semio-tech/framework/browser-bundle/action-handoff";

import type { CurrentByteReferenceQuery } from "@semio-tech/framework/browser-bundle/document-query";

export type ShellEffectOwnerForward = {
  presentation: ShellDialogOriginV1 | null;
  source: ShellDialogOriginV1 | null;
  session: ActiveSession;
  plugin: PluginWasmHandle | null;
  creationCatalog: SpaceArtifactCreationCatalogAuthorityV1 | null;
  inputSeq: number | null;
  dialogWindow?: ShellDialogWindowV1;
  /** 🔀️ The choices of another document made before this owner was captured. */
  choicesMade?: number;
  /** 📥️ How this owner's whole-document load ended without a document: the action that carried it was not applied. */
  documentLoad?: DocumentLoadEndV1;
  browserActor?: {
    readonly current: () => boolean;
    readonly queryCurrentByteReference?: CurrentByteReferenceQuery;
    readonly refresh: (session: ActiveSession) => boolean;
    readonly takeSegmentedDownloadChunk: (operationId: bigint) => Promise<Uint8Array | undefined>;
    readonly mountedDownloadStep?: (input: BrowserActorMountedDownloadRequestV1) => Promise<BrowserActorMountedDownloadReceiptV1>;
    readonly crossOriginalMedia?: (input: SignedOriginalMediaInput) => Promise<BrowserActorActionResultV1>;
    readonly crossNaturalSource?: (step: BrowserActorNaturalSourceStepV1) => Promise<BrowserActorActionResultV1>;
  };
};

type ApplyHostEffectsForward = (effects: readonly Effect[], baseSession: ActiveSession, uiScope: UiDirtyScope | undefined, effectOwner: ShellEffectOwnerForward, windowViewInputBody?: string, observe?: (publication: "applied" | "unavailable") => void) => Promise<void>;

type OnActionForward = (requested: ShellInputActionV1, submittedOrigin?: ShellDialogOriginV1, propagateFailure?: boolean, lifecycle?: ActionDispatchLifecycleV1, requiredOperationOwner?: ShellEffectOwnerForward) => Promise<InputOutcomeV1>;

type DocumentCheckInUiForward = Readonly<Record<string, { readonly requestId: string; readonly scope: DocumentScope; readonly status: DocumentCheckInStatusV1 }>>;

/** 🔮️ The closure bindings an earlier hook reads before a later hook declares them. The declaring hook assigns its
 * slot right after the declaration, so a callback built earlier reads the same binding it read as a closure variable. */
export type ShellForwardSlots = {
  resolvePanelTabLocation: (owner: ActiveSession, tab: string) => import("../🔎️app-find/🟦️.ts").PanelTabLocationV1 | null;
  loadedPluginsRef: RefObject<readonly LoadedProgramState[]>;
  shellStateRef: RefObject<ShellState>;
  applyHostEffectsRef: RefObject<ApplyHostEffectsForward>;
  spawnedIdsRef: RefObject<readonly string[]>;
  documentCheckInOwnersRef: RefObject<Map<string, { readonly runtimeKey: string }>>;
  setDocumentCheckInUi: Dispatch<SetStateAction<DocumentCheckInUiForward>>;
  documentTransferRef: RefObject<{
    exportDocumentArchive: (owned?: Readonly<{ handle: PluginWasmHandle; target: ActiveSession; signal?: AbortSignal }>) => Promise<SupersedeSaveV1>;
    importDocumentArchive: (owned?: Readonly<{ handle: PluginWasmHandle; target: ActiveSession }>) => Promise<void>;
    saveNaturalFile: (owned?: Readonly<{ handle: PluginWasmHandle; target: ActiveSession }>) => Promise<void>;
    newDocument: (signal?: AbortSignal) => Promise<boolean>;
    saveDocument: () => Promise<string | null>;
    showDocuments: () => void;
    renameCurrentDocument: () => Promise<void>;
    exportMediaFile: (target: ActiveSession, current: () => boolean, actionId: import("../../../🎬️media/📤️file/🟦️.ts").MediaFileExportActionIdV1, selection?: import("../../../🎬️media/📤️file/🟦️.ts").MediaFileExportOperationV1["selection"], args?: unknown) => Promise<void>;
    openNaturalFile: (dropped?: File, bind?: import("../📥️open-and-bind/🟦️.ts").NaturalBindV1 | null, owned?: Readonly<{ handle: PluginWasmHandle; target: ActiveSession }>) => Promise<void>;
    openKeptFile: (document: LocalDocument, signal: AbortSignal, show?: boolean) => Promise<boolean>;
    returnToProgram: (program: ActiveSession | null) => void;
    trackDocumentTransfer: (file: string, pluginId: string, lane?: "documentTransfer" | "documentExport") => { readonly signal: AbortSignal; readonly cancel: () => void; readonly progress: (completed: number, total: number | null) => void; readonly finish: () => void };
    whenTransfersEnd: (ended: () => void) => (() => void) | undefined;
    notifyDocumentTransfer: (notice: DocumentTransferNoticeV1, file: string, kind: Severity, options?: DocumentTransferDetailV1) => void;
  }>;
  spawnedAppsRef: RefObject<readonly SpawnedAppEntry[]>;
  refreshSpawnedUi: (spawned: SpawnedAppEntry, viewState: ViewModel, scopeArg?: UiDirtyScope) => Promise<void>;
  activeUtilityByWindowIdRef: RefObject<Readonly<Record<string, string | null>>>;
  applyHostEffects: ApplyHostEffectsForward;
  onActionRef: RefObject<OnActionForward>;
  noteShellCommand: (commandId: string, label: ShellLabelTextV1, detail?: Record<string, unknown>) => Promise<InputOutcomeV1 | null>;
  tutorialRunRef: RefObject<OwnedTutorialRunV1<TutorialInverseV1> | null>;
  tutorialTransitionEpochRef: RefObject<number>;
  tutorialClockRef: RefObject<TutorialClock | null>;
  isViewerReadOnlyFault: (error: unknown) => boolean;
  isMutationRejectedFault: (error: unknown) => boolean;
  showTransientNotice: (message: string, kind?: Severity, code?: string, action?: TransientNotice["action"], details?: TransientNotice["details"]) => void;
  showMutationRejectedNotice: (fault: Fault) => void;
  holdTransientNotice: (message: string, code: string, action?: TransientNotice["action"]) => () => void;
};

export type FrameworkOsShellInnerProps = {
  readonly catalog: PluginCatalog;
  readonly pluginFilter?: string;
  readonly plugins: readonly PluginRegistryEntry[];
  readonly surfaceSessionFactories?: readonly AppSurfaceSessionFactory[];
  readonly backboneWorkerFactory?: () => Worker;
  readonly documentServices?: readonly InstalledServicePresentationV1<ReactNode>[];
  readonly hostPorts?: ShellHostPortsV1;
  readonly appId?: string;
  readonly appRole?: AppRole;
  readonly locks?: ResolvedShellLocks;
  readonly defaults?: FrameworkOsDefaults;
  readonly brand?: ShellBrand;
  readonly suppressAutoIntroduction?: boolean;
  readonly navbarTrailingItems?: readonly NavbarItem[];
};

export type ShellCoreAfterShellCoreState = ShellForwardSlots & ReturnType<typeof useShellCoreState>;

//#region FrameworkOsShell
export function useShellCoreState({
  catalog,
  pluginFilter,
  plugins,
  surfaceSessionFactories,
  backboneWorkerFactory,
  documentServices = [],
  hostPorts,
  appId,
  appRole,
  locks: locksProp,
  defaults: defaultsProp,
  brand,
  suppressAutoIntroduction = false,
  navbarTrailingItems,
}: FrameworkOsShellInnerProps, core: ShellForwardSlots) {
  const scope = useShellScope();
  const documents = documentsForShellV1(scope.rootRef);
  const [localDocumentOwnerRegistry] = useState(() => new LocalDocumentOwnerRegistryV1());
  useEffect(() => () => localDocumentOwnerRegistry.retireAll(), [localDocumentOwnerRegistry]);
  const shellContextMenuTitleLabel = useLabel("ui.surfaceContextMenu.workspace");
  const hostConfig = pluginFilter ? resolvePluginHostConfig(catalog, pluginFilter) : undefined;
  const hostMode = hostConfig !== undefined;
  const measuredDevice = useUiDevice();
  const mobile = elementsSurfaceDeviceIsMobile(measuredDevice);
  const locks = locksProp ?? EMPTY_SHELL_LOCKS;
  const defaults = defaultsProp ?? EMPTY_SHELL_DEFAULTS;
  const ephemeral = isEphemeralShellBrand(brand);
  const [shellStore] = useState(() => createShellStoreV1(initialShellState({ pluginFilter, plugins, locks, defaults, storage: scope.storage, locale: scope.i18n.language as UiLocale })));
  const shellState = useSyncExternalStore(shellStore.subscribe, shellStore.getSnapshot, shellStore.getSnapshot);
  core.shellStateRef = shellStore.ref;
  const rawDispatch = shellStore.dispatch;
  const [programInteractions] = useState(createProgramInteractionStoresV1);
  const [mountedWindowOwnersRef] = useState(createWindowMountRegistryV1);
  const localInteraction = programInteractions.forProgram(shellState.pluginRuntime.session);
  const utilityGenerationByWindowRef = useRef(new Map<string, VersionedRegisterCellV1<string | null>>());
  const dispatchWithRetirement = useCallback((action: Parameters<typeof shellReducer>[1]) => {
    if (action.type === "WINDOWS_RETIRED" || action.type === "PROGRAM_INSTANCE_REPLACED") {
      const retired = (id: string) => action.type === "WINDOWS_RETIRED" ? windowKeyRetiredV1(id, action) : ownedByReplacedInstanceV1(id, action);
      scope.retireSelections(retired);
      retireWindowUtilityRegistersV1(utilityGenerationByWindowRef.current, retired);
    }
    rawDispatch(action);
    if ((action.type === "WINDOWS_RETIRED" || action.type === "PROGRAM_INSTANCE_REPLACED") && core.activeUtilityByWindowIdRef) core.activeUtilityByWindowIdRef.current = shellStore.getSnapshot().actionPane.activeUtilityByWindowId;
  }, [scope, rawDispatch]);
  const dispatch = useExclusivePanelDispatchV1(dispatchWithRetirement, shellState.layout.panels, () => scope.rootRef.current, () => {
    const primary = shellStore.getSnapshot().pluginRuntime.session;
    const panel = hostMode && primary ? parsePanelState(primary.viewState) : null;
    const focused = panel?.spawnedApps.find(entry => entry.id === panel.activeSpawnedId) ?? primary;
    return Object.values(programInteractions.forProgram(focused).get().selection).some(entry => entry.ids.length > 0);
  }, () => shellStore.getSnapshot().layout.panels);
  const [localSourceRevisions] = useState(() => new LocalSourceRevisionRegistryV1());
  const [stagedActions] = useState(() => new StagedActionHost());
  useEffect(() => () => { void stagedActions.close(); }, [stagedActions]);
  const [openSecretPrompts] = useState(() => new OpenSecretPromptHostV1());
  useEffect(() => () => openSecretPrompts.dispose(), [openSecretPrompts]);
  const [openWithPrompts] = useState(() => new OpenWithPromptHostV1());
  useEffect(() => () => openWithPrompts.dispose(), [openWithPrompts]);
  const localSourceOwnerRef = useRef<LocalDocumentOwnerV1 | null>(null);
  const localSourceRefreshRef = useRef<(plugin: PluginWasmHandle, instanceId: number) => void>(() => {});
  useEffect(() => () => {
    localSourceOwnerRef.current = null;
    localSourceRefreshRef.current = () => {};
    localSourceRevisions.retireAll();
  }, [localSourceRevisions]);
  /** 🧾️ One history projection PER PROGRAM ({@link programHistoryKeyV1}), never one for the window.
   * A spawned program is a member of this session with a document and a cursor of its own, and the
   * cursor rule below is what decides whether a patch is a step forward — taken against the wrong
   * program it silently drops every patch the other one sends (`🪟️spawned-program`'s
   * {@link programHistoryProjectionsAfterPatchV1} carries the measurement). Kept in a store, not in render state: the
   * entries move on every keystroke and only their own readers follow them ({@link createProgramHistoryStoreV1}). */
  const [historyStore] = useState(() => createProgramHistoryStoreV1<ShellHistoryProjectionV1>());
  const historyOrderRef = useRef(0);
  /** 🧾️ The order at which each program's projection last moved — what a full snapshot's own
   * staleness guard compares against. Shell-wide it was the wrong question the moment two programs
   * are open: a spawned program's patch would cancel the session's in-flight snapshot and vice versa. */
  const historyOrderByProgramRef = useRef(new Map<string, number>());
  const exampleOptionsRef = useRef<readonly { readonly id: string; readonly label: string }[]>([]);
  const committedExamplesByProgramRef = useRef(new Map<string, CommittedExampleV1>());
  const exampleBeforePickByProgramRef = useRef(new Map<string, string>());
  const focusedExampleProgramRef = useRef("");
  const { loadedPlugins, pluginStatusById, pluginSupervisorById, session, error, sessionFault, instanceFault } = shellState.pluginRuntime;
  /** 🔌️ The device's own programs ({@link localProgramsV1}): hub documents' catalog-resolved programs run beside them and
   * never enter routing, the program launcher, contributions or the dialect index. */
  const localPrograms = useMemo(() => localProgramsV1(loadedPlugins), [loadedPlugins]);
  const { uiAppearance, uiLayout, uiDriverId, uiCustomDrivers, uiDriverDraft, uiLocale, uiTerminology, uiThemeId, uiCustomThemes, uiThemeDraft, uiKeybindingOverrides } = shellState.uiPrefs;
  if (shellLabelLocale() !== uiLocale) syncShellLabelLocale(uiLocale);
  /** 🧾️ Applies one `HistoryPatch` to the projection of the program that produced it. `owner` is that
   * program — the dispatch's target session, the completion's spawned instance, the snapshot's
   * instance — and defaults to the live session for the shell's own lanes. */
  const applyHistoryPatch = useCallback((patch: HistoryPatch | undefined, replace = false, owner?: { readonly pluginId: string; readonly instanceId: number }) => {
    if (!patch) return false;
    const key = programHistoryKeyV1(owner ?? sessionRef.current);
    if (key === "") return false;
    let applied = false;
    historyStore.update((projections) => {
      const next = programHistoryProjectionsAfterPatchV1(
        projections,
        key,
        EMPTY_SHELL_HISTORY_PROJECTION_V1,
        (currentCursor) => historyPatchShouldApplyV1(currentCursor, patch, replace),
        (current) => {
          historyOrderByProgramRef.current.set(key, ++historyOrderRef.current);
          return shellHistoryProjectionAfterPatchV1(current, patch, replace);
        },
      );
      if (next.applied) applied = true;
      return next.projections;
    });
    if (applied && key === focusedExampleProgramRef.current) {
      const remembered = committedExamplesByProgramRef.current.get(key)?.exampleId;
      const navbarExample = navbarExampleIdFromHistoryUpserts(patch.upserts, remembered, resolveBootExampleId("", exampleOptionsRef.current, defaults.exampleId));
      if (navbarExample !== undefined) {
        dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value: navbarExample });
      }
    }
    return applied;
  }, []);
  const leftoverInspectionEpochRef = useRef(0);
  const [leftoverInspectionEpoch, setLeftoverInspectionEpoch] = useState(0);
  const leftoverInspectionHasSelectionRef = useRef(false);
  const leftoverInspectionSelectedKeyRef = useRef("");
  const leftoverInspectionIdsRef = useRef<readonly string[]>([]);
  useLayoutEffect(() => () => {
    retireWorldOverlaysV1(scope.rootRef, null);
    leftoverInspectionIdsRef.current = [];
    leftoverInspectionSelectedKeyRef.current = "";
    leftoverInspectionHasSelectionRef.current = false;
  }, [scope.rootRef, session?.pluginId, session?.app.id, session?.instanceId]);
  const leftoverReplaceRefreshBodiesV1 = (): boolean => {
    const leftover = leftoverWorldArmedWindowOverlayV1(scope.rootRef);
    const leftoverIds = leftoverInspectionIdsRef.current.length > 0 ? leftoverInspectionIdsRef.current : leftover?.ids ?? [];
    return leftoverInspectionPanelHash(leftoverIds, "cached") === undefined;
  };
  const forceReloadLiveUiStoresV1 = (sessionKey: string, cache: Map<string, { hash?: string; value?: unknown }>) => {
    const storeCache = builtNodeStoreCacheRef.current;
    for (const [key, entry] of cache) {
      if (!entry?.value) continue;
      if (!key.startsWith("window:") && !key.startsWith("panel:")) continue;
      const storeKey = key.startsWith("window:") ? windowStoreKeyV1(sessionKey, key.slice("window:".length)) : key;
      storeCache.forceReload(storeKey, entry.value as BuiltNode);
    }
    storeCache.flushPendingReloads();
  };
  const applyLeftoverInteractionView = useCallback((output: unknown, addressedWindowId: string | undefined, source: ActiveSession) => {
    const published = interactionViewFromLeftoverOutput(output);
    if (!published) return;
    const address = interactionTargetV1(sessionRef.current, core.spawnedAppsRef.current, source, addressedWindowId, published.windowId ?? undefined);
    if (!address) return;
    const { windowId, program } = address;
    const priorLeftover = windowId ? leftoverWorldWindowOverlayV1(windowId, scope.rootRef) : leftoverWorldSelectionOverlayV1(scope.rootRef, program);
    const overlay = leftoverOverlayCarryingSelectionV1(
      leftoverOverlayCarryingUtilityV1(
        {
          ids: published.selectedIds,
          hoveredId: published.hoverTarget?.id ?? null,
          hoveredDomain: published.hoverTarget?.domain ?? null,
          gumballActive: published.gumballActive,
          gumballAnchorId: published.gumballAnchorId,
          ...(published.selectionCleared ? { selectionCleared: true } : {}),
          ...(published.activeUtility !== undefined ? { activeUtility: published.activeUtility } : {}),
        },
        priorLeftover,
      ),
      priorLeftover,
      published.selectionCleared === true,
    );
    publishLeftoverWorldSelectionV1(overlay, windowId ? { kind: "window", windowId } : { kind: "document", program }, scope.rootRef);
    programInteractions.forProgram(source).observe(leftoverInteractionStateV1({ ...published, selectedIds: overlay.selectionCleared ? [] : overlay.ids }));
    if (program !== null) return;
    leftoverInspectionHasSelectionRef.current = overlay.selectionCleared ? false : overlay.ids.length > 0;
    const selectedKey = overlay.selectionCleared ? "" : overlay.ids.join("\0");
    if (overlay.selectionCleared || (overlay.ids.length === 0 && leftoverInspectionIdsRef.current.length > 0)) {
      leftoverInspectionSelectedKeyRef.current = "";
      leftoverInspectionIdsRef.current = [];
      leftoverInspectionEpochRef.current += 1;
      setLeftoverInspectionEpoch(leftoverInspectionEpochRef.current);
    } else if (overlay.ids.length > 0 && leftoverInspectionSelectedKeyRef.current !== selectedKey) {
      leftoverInspectionSelectedKeyRef.current = selectedKey;
      leftoverInspectionIdsRef.current = overlay.ids;
      leftoverInspectionEpochRef.current += 1;
      setLeftoverInspectionEpoch(leftoverInspectionEpochRef.current);
    }
  }, []);
  /** 🧾️ Re-reads ONE program's full history and replaces that program's projection with it. The
   * handle is resolved from the OWNER's plugin, never from the session's: a spawned editor's
   * instance id addressed through the host plugin's handle is a different instance (or none). */
  const refreshHistorySnapshot = useCallback((owner: { readonly pluginId: string; readonly instanceId: number }): Promise<void> => {
    const plugin = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === owner.pluginId)?.handle;
    if (!plugin?.readHistory) return Promise.resolve();
    const key = programHistoryKeyV1(owner);
    const orderAtRequest = historyOrderByProgramRef.current.get(key) ?? 0;
    return plugin.readHistory(owner.instanceId).then((snapshot) => {
      if ((historyOrderByProgramRef.current.get(key) ?? 0) > orderAtRequest) {
        return;
      }
      applyHistoryPatch(snapshot, true, owner);
    }).catch((error) => undefined);
  }, [applyHistoryPatch]);
  const hostPlugin = useMemo(() => (hostConfig ? loadedPlugins.find((entry) => entry.handle.pluginId === hostConfig.pluginId) : undefined), [loadedPlugins, hostConfig]);
  const hostAppsResolution = useMemo(() => {
    if (!hostPlugin || !hostConfig) return { apps: undefined, error: null };
    try {
      return { apps: resolveRequiredHostApps(hostPlugin.manifest.apps, hostConfig), error: null };
    } catch (resolutionError) {
      return { apps: undefined, error: resolutionError instanceof Error ? resolutionError.message : String(resolutionError) };
    }
  }, [hostPlugin, hostConfig]);
  const hostApp = hostAppsResolution.apps?.host;
  const landingApp = hostAppsResolution.apps?.landing;
  const landingAppId = landingApp?.id;
  const hostAppId = hostApp?.id;
  const hostControllerId = hostApp?.controllerId;
  const hostCatalogueTabId = hostApp ? requiredHostPanelLeafId(hostApp) : undefined;
  const spacePrograms = useMemo<readonly SpaceProgramEntry[]>(
    () =>
      localPrograms.flatMap((entry) =>
        entry.manifest.apps.map((app) => ({
          pluginId: entry.handle.pluginId,
          workflowStepId: app.id,
          appId: app.id,
          label: resolveManifestLabel(app.label as LocalizedLabel | string, uiTerminology, uiLocale),
          breadcrumb: app.breadcrumb,
          yields: "",
        })),
      ),
    [localPrograms, uiLocale, uiTerminology],
  );
  useEffect(() => {
    if (!hostAppsResolution.error) return;
    dispatch({ type: "SET_SESSION", value: null });
    dispatch({ type: "SET_ERROR", value: hostAppsResolution.error });
  }, [hostAppsResolution.error]);
  useEffect(() => {
    if (!session) return;
    const plugin = core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === session.pluginId)?.handle;
    if (!plugin) return;
    let cancelled = false;
    const owner = { pluginId: session.pluginId, instanceId: session.instanceId };
    const orderAtRequest = historyOrderByProgramRef.current.get(programHistoryKeyV1(owner)) ?? 0;
    void plugin.readHistory(session.instanceId).then((snapshot) => {
      if (cancelled) return;
      if ((historyOrderByProgramRef.current.get(programHistoryKeyV1(owner)) ?? 0) > orderAtRequest) {
        return;
      }
      applyHistoryPatch(snapshot, true, owner);
    }).catch((error) => undefined);
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [applyHistoryPatch, session?.pluginId, session?.instanceId]);
  const { windowUiByWindowId, windowEngagementsByWindowId, windowMeasuresByWindowId, toolMeasuresByToolId, panelBodyStoreByKey, appLabelsOverlay, appCatalogue } = shellState.windowUi;
  const { spawnedWindowActivityByWindowId, spawnedWindowFaults, spawnedWindowEngagements, spawnedWindowMeasures } = shellState.spawnedWindow;
  const { foldedByWindowId: actionPaneFoldedByWindowId, expandedByWindowId: actionPaneExpandedByWindowId, stagedArgsByKey: typedActionPaneArgsByKey, activeUtilityByWindowId, activeToolId } = shellState.actionPane;
  const { expandedCommandId, stagedArgsByCommandId: typedCommandArgsByCommandId } = shellState.commandPanel;
  const presentValueSource = useMemo(() => {
    const handle = session ? loadedPlugins.find((entry) => entry.handle.pluginId === session.pluginId)?.handle : undefined;
    const kind = session?.app.dialect?.artifactKind;
    if (!session || !handle || kind === undefined) return () => null;
    const source = {
      owner: `${session.pluginId}:${session.app.id}:${session.instanceId}`,
      describe: () => handle.readDecodedState(session.instanceId, { part: "schema", kind }),
      read: () => handle.readDecodedState(session.instanceId, { part: "document" }),
    };
    return () => source;
  }, [loadedPlugins, session?.pluginId, session?.app, session?.instanceId]);
  const presentValueForms = presentValueFormsV1(scope);
  const actionPaneStagedArgsByKey = useSeededStagedArgsV1("pane", typedActionPaneArgsByKey, presentValueForms, presentValueSource);
  const commandStagedArgsByCommandId = useSeededStagedArgsV1("command", typedCommandArgsByCommandId, presentValueForms, presentValueSource);
  const { panels, dockOverride, panelPathMemory, treeOpenStates, activeWindowId, shellLayout, activeExampleId, mobilePanelPath, mobilePanelVisible, extraWindowInstances, windowTitlesById, windowIconsById } = shellState.layout;
  const world3dWindowViewRegistry = useMemo(() => new World3dWindowViewRegistryV1(), []);
  const primaryWorld3dOwner = session ? `${session.pluginId}:${session.app.id}:${session.instanceId}` : null;
  const previousPrimaryWorld3dOwnerRef = useRef<{ readonly owner: string | null; readonly windowIds: readonly string[] }>({ owner: null, windowIds: [] });
  const previousPrimaryWorld3dOwner = previousPrimaryWorld3dOwnerRef.current;
  if (previousPrimaryWorld3dOwner.owner !== primaryWorld3dOwner) {
    clearPendingWorldProjections(previousPrimaryWorld3dOwner.windowIds);
    world3dWindowViewRegistry.retireOwner(previousPrimaryWorld3dOwner.owner);
  }
  previousPrimaryWorld3dOwnerRef.current = {
    owner: primaryWorld3dOwner,
    windowIds: session ? [...session.app.windowKinds.map((kind) => kind.id), ...extraWindowInstances.map((instance) => instance.id)] : [],
  };
  const world3dWindowViews = primaryWorld3dOwner ? world3dWindowViewRegistry.scope(primaryWorld3dOwner) : null;
  const { searchOpen, findOpen, introductionStepIndex, introductionCompletedInteractions, dialogs: overlayDialogs, transientNotice, openWithFocusRole } = shellState.overlays;
  const dialogOpeningRef = useRef(0);
  const { activeTutorialId, playing: tutorialPlaying, rate: tutorialRate, muted: tutorialMuted, captionsOn: tutorialCaptionsOn, recording: tutorialRecording, deviated: tutorialDeviated } = shellState.tutorial;
  /** 🗂️ The user's saved layouts per app id: the projection of their `setNamedLayout` preference events, so a layout saved
   * on one device appears on every device the preference lane reaches. */
  const [uiNamedLayouts, setUiNamedLayouts] = useState(() => readUiPreferences(scope.storage).namedLayouts);
  const operationRevealDelayBounds = hostPorts?.operationRevealDelay;
  const operationRevealDelay = useOperationRevealDelayV1(scope.storage, operationRevealDelayBounds);
  /** ✍️ The one preference commit ({@link commitUiPreference}), for callbacks built before it is declared. */
  const commitUiPreferenceRef = useRef<(mutation: UiPreferencesConfigMutation) => void>(() => {});
  useEffect(
    () =>
      subscribeUiPreferences(scope.storage, (preferences) => {
        const resolved = resolveUiPreferences(preferences, {
          appearance: "system",
          layout: "desktop",
          driverId: DEFAULT_UI_DRIVER.id,
          locale: scope.i18n.language as UiLocale,
          terminology: UI_TERMINOLOGY_NATIVE,
          themeId: "semio",
        });
        dispatch({ type: "SET_UI_APPEARANCE", value: locks.appearance ?? resolved.appearance });
        dispatch({ type: "SET_UI_LAYOUT", value: resolved.layout });
        dispatch({ type: "SET_UI_DRIVER_ID", value: resolved.driverId });
        dispatch({ type: "SET_UI_CUSTOM_DRIVERS", value: resolved.customDrivers });
        dispatch({ type: "SET_UI_LOCALE", value: locks.locale ?? resolved.locale });
        dispatch({ type: "SET_UI_TERMINOLOGY", value: locks.terminology ?? resolved.terminology });
        dispatch({ type: "SET_UI_THEME_ID", value: locks.themeId ?? resolved.themeId });
        dispatch({ type: "SET_UI_CUSTOM_THEMES", value: resolved.customThemes });
        dispatch({ type: "SET_UI_KEYBINDING_OVERRIDES", value: resolved.keybindingOverrides });
        setUiNamedLayouts(resolved.namedLayouts);
      }),
    [locks.appearance, locks.locale, locks.terminology, locks.themeId, scope.storage],
  );
  const { syncBackboneUri, syncCardKind, syncDraftPath, syncStatusByDocumentId } = shellState.sync;
  const { mergePolicy, conflicts, selectedConflictId } = shellState.merge;
  /** 💡️ The one document whose host-owned inference port is currently live, and its exact status. */
  const inferencePortRuntimeKey = shellState.inference.operationRuntimeKey;
  const inferencePort = inferencePortRuntimeKey === null ? undefined : shellState.inference.portByRuntimeKey[inferencePortRuntimeKey];
  const refreshGenerationRef = useRef(0);
  const replaceBodiesGenerationRef = useRef(0);
  const clipboardFragmentRef = useRef<unknown>(undefined);
  const [clipboardQueue] = useState(() => new ClipboardActionQueue());
  const appRegistrationsJsonRef = useRef<string | null>(null);
  const spawnedRefreshSlotsRef = useRef(new Map<string, SpawnedRefreshSlotV1>());
  const spawnedWorkspacesRef = useRef(new SpawnedWorkspaceStoreV1());
  const contributorInstancesRef = useRef<Map<string, ContributorInstance>>(new Map());
  const contributorPassesRef = useRef<Map<string, symbol>>(new Map());
  const externalSlotNodesRef = useRef<Map<string, BuiltNode>>(new Map());
  const layoutSeedKeyRef = useRef<string | null>(null);
  const layoutCarryRef = useRef<string | null>(null);
  const extraWindowCounterRef = useRef(0);
  const [shellContextMenu, setShellContextMenu] = useState<{ readonly x: number; readonly y: number; readonly items: readonly ContextMenuItem[] } | null>(null);
  const extraWindowInstancesRef = useRef<readonly ExtraWindowInstance[]>([]);
  extraWindowInstancesRef.current = extraWindowInstances;
  //#region 🏁️OperationSettle
  const operationSettleRef = useRef(createOperationSettleV1());
  const settleOperation = useCallback((handle: PluginWasmHandle, completion: PluginOperationCompletion) => operationSettleRef.current.settle(handle, completion), []);
  const awaitOperationSettle = useCallback((handle: PluginWasmHandle, instanceId: number, operation: bigint | undefined, signal?: AbortSignal) => operationSettleRef.current.wait(handle, instanceId, operation, signal), []);
  //#endregion 🏁️OperationSettle
  //#region 🔀️SurfaceSwitch
  /** ⏳️ Guest-bound work outstanding per `(pluginId, instanceId)` — every `handleAction` round trip and
   * every brokered `invokeExtension` registers here for its whole lifetime, and `switchToPluginApp`'s
   * `quiesce` port reads it. This is the ONE fact a transactional switch needs and the shell did not
   * have: `operationSettlersRef` only knows about operations somebody is awaiting, and nothing at all
   * tracked an extension round trip. */
  const sessionWorkRef = useRef(createSessionWorkLedgerV1());
  /** ⏳️ The whole-document loads running per instance and the inputs parked behind them (`⏳️document-load-gate`). */
  const documentLoadGateRef = useRef(createDocumentLoadGateV1());
  /** ⌛️ The browser's state of the saved document and how often its opening was cancelled; a dropped file waits on both. */
  const browserOpeningRef = useRef<{ shown: string | null; starting: boolean; cancellations: number }>({ shown: null, starting: false, cancellations: 0 });
  const inputBarrier = inputBarrierForRootV1(scope.rootRef);
  const keyboard = useMemo(() => createShellKeyboardV1(inputBarrier), [inputBarrier]);
  const [operationDocumentLoads] = useState(createOperationDocumentLoadsV1);
  /** 🪦️ Instances a switch has sealed. Read by every path that would otherwise address a retired
   * instance, so a late action/effect resolves to ONE {@link sealedInstanceDropTextV1} line instead of
   * `no actor for instance N` plus a stack. */
  const sealedInstancesRef = useRef(createSealedInstanceLedgerV1());
  const sessionSwitchGateRef = useRef(createSessionAppSwitchGateV1<AppDefinition, ViewModel>());
  const [surfaceSwitchBusy, setSurfaceSwitchBusy] = useState(false);
  /** 🔇️ `true` when this session is sealed — the drop is logged once per call site, never thrown. */
  const dropForSealedInstance = useCallback((handle: PluginWasmHandle | null, target: { readonly pluginId: string; readonly instanceId: number }, what: string, detail?: string): boolean => {
    if (!sealedInstancesRef.current.sealed(handle, target.pluginId, target.instanceId)) return false;
    console.warn(sealedInstanceDropTextV1(sealedInstanceDropV1(target.pluginId, target.instanceId, what, detail)));
    return true;
  }, []);
  /** 🪦️ The same drop for the OTHER way an instance goes away. `sealedInstancesRef` is written by the
   * session-switch gate only, so a hot-swap — which destroys the session-owning plugin's live instance
   * without any switch at all — left every late arrival to fall through to a stack. The runtime layer
   * that owns the dispatch queue now says so on the failure itself
   * ({@link isPluginInstanceRetiredV1}), so this reads the answer rather than keeping a second ledger. */
  const dropForRetiredInstance = useCallback((target: { readonly pluginId: string; readonly instanceId: number }, what: string, error: unknown): boolean => {
    if (!isPluginInstanceRetiredV1(error)) return false;
    return true;
  }, []);
  //#endregion 🔀️SurfaceSwitch
  const setWindowTitle = useCallback((windowId: string, title: string) => {
    dispatch({ type: "SET_WINDOW_TITLE", windowId, title });
  }, []);
  const setWindowIcon = useCallback((windowId: string, iconId: IconName) => {
    dispatch({ type: "SET_WINDOW_ICON", windowId, iconId });
  }, []);
  const uiRefreshCacheRef = useRef<UiRefreshCache>(new Map());
  const spawnedRefreshLedgerRef = useRef(createSpawnedRefreshLedgerV1<UiRefreshCache>(() => new Map()));
  const openSpaceIdRef = useRef<string | null>(null);
  const openSpaceEpochRef = useRef(0);
  /** 🪐️ The space the user is in, as state for what renders it (the hub workspace's active space): the ref is what
   * the async route and session code reads mid-flight, this is what a render reads. The hub pane used to read the ref
   * during render, so a space re-opened after an identity re-establishment never reached an already-open pane — it kept
   * saying "Open a space to manage the agents that work in it." while the user was in a space (ticket 26/09/23 U5, G10
   * S4 relay). Every write goes through {@link rememberOpenSpaceId}. */
  const [openSpaceId, setOpenSpaceId] = useState<string | null>(null);
  const rememberOpenSpaceId = useCallback((spaceId: string | null): void => {
    if (openSpaceIdRef.current !== spaceId) openSpaceEpochRef.current += 1;
    openSpaceIdRef.current = spaceId;
    setOpenSpaceId(spaceId);
  }, []);
  const openInstanceIdRef = useRef<string | null>(null);
  const sessionRef = useRef<ActiveSession | null>(null);
  //#region 🪟️TreeWindows
  /** 🪟️ Host-owned tree expansion + on-screen row windows for every panel body, and the scheduler that
   * turns a change into exactly one partial refresh of that body. This is the ONLY store of guest-tree
   * expansion: `<Tree>`'s own per-mount `TreeStateProvider` state dies with every body refresh and the
   * guest keeps none, which is why an opened container used to snap shut on the next unrelated refresh
   * (📓️audit-host-tree-pipeline.md §2). Keyed by AUTHORED node key, so it survives a store re-mint. */
  const treeWindowSchedulerRef = useRef<TreeWindowSchedulerV1 | null>(null);
  /** 🔁️ `refreshUi` is declared far below (it closes over the whole refresh lane); the scheduler's own
   * refresh closure is created here, on the first render, so it reaches it through this ref. */
  const refreshUiRef = useRef<((nextSession: ActiveSession, scopeArg?: UiDirtyScope, extraInstances?: undefined, replaceBodies?: boolean, hostInputs?: boolean, first?: boolean) => Promise<unknown>) | null>(null);
  /** 🌲️ Per-tab `TreePanelConfig` reuse — see {@link PanelTreeConfigCacheV1}. Reset with the scheduler. */
  const panelTreeConfigCacheRef = useRef<PanelTreeConfigCacheV1>(new Map());
  /** 🪟️ Bumped by an OPEN toggle so the panel-tab memos re-run for it. A window report needs no bump:
   * it changes the guest body, which the panel's own body store reloads in place. */
  const [treeWindowGeneration, setTreeWindowGeneration] = useState(0);
  if (!treeWindowSchedulerRef.current) {
    treeWindowSchedulerRef.current = createTreeWindowSchedulerV1({
      refresh: (ownerKey, continuation) => {
        const live = sessionRef.current;
        const refresh = refreshUiRef.current;
        const spawnedApps = core.spawnedAppsRef?.current ?? [];
        const isWindow = ownerKey.startsWith("window:");
        const address = ownerKey.slice(isWindow ? "window:".length : "panel:".length);
        const spawnedOwner = spawnedIdOfWindowInstanceV1(address, spawnedApps.map((entry) => entry.id));
        const spawned = spawnedApps.find((entry) => entry.id === spawnedOwner);
        if (live && spawned) {
          void core.refreshSpawnedUi(spawned, live.viewState)
            .catch(logUnlessRetiredV1("[os-shell] spawned tree window refresh failed"))
            .finally(() => treeWindowSchedulerRef.current?.settled(ownerKey));
          return;
        }
        if (!live || !refresh) {
          treeWindowSchedulerRef.current?.settled(ownerKey);
          return;
        }
        const kindId = extraWindowInstancesRef.current.find(instance => instance.id === address)?.windowKindId ?? address;
        const bodyKey = isWindow ? live.app.windowKinds.find(kind => kind.id === kindId)?.bodyKey : address;
        if (!bodyKey) { treeWindowSchedulerRef.current?.settled(ownerKey); return; }
        void refresh(live, isWindow ? { kind: "partial", windowBodies: [bodyKey] } : { kind: "partial", panelBodies: [bodyKey] }, undefined, false, true, continuation)
          .catch(logUnlessRetiredV1("[os-shell] tree window refresh failed"))
          .finally(() => treeWindowSchedulerRef.current?.settled(ownerKey));
      },
    });
  }
  const treeWindowHost = useMemo<TreeWindowHostV1>(
    () => ({
      openStatesFor: (bodyKey) => treeWindowSchedulerRef.current!.openStatesFor(bodyKey),
      setFormPage: (bodyKey, windowId, page) => treeWindowSchedulerRef.current!.setFormPage(bodyKey, windowId, page),
      resolveFormPage: (bodyKey, windowId, requested, resolved, generation) => treeWindowSchedulerRef.current!.resolveFormPage(bodyKey, windowId, requested, resolved, generation),
      setOpen: (bodyKey, nodeKey, open) => {
        treeWindowSchedulerRef.current!.setOpen(bodyKey, nodeKey, open);
        setTreeWindowGeneration((generation) => generation + 1);
      },
      reportWindows: (bodyKey, requests, viewportRows) => treeWindowSchedulerRef.current!.reportWindows(bodyKey, requests, viewportRows),
    }),
    [],
  );
  /** 🪧️ The channel the PANEL tabs of the focused program stream through: {@link treeWindowHost} with every body key addressed to the program that owns the focused canvas (`${spawnedId}::<bodyKey>`, {@link spawnedPanelBodyKeyV1}), so a spawned program's History tree is refreshed through that program and its nested windows reach its guest. The session's own app keeps plain keys. */
  const panelTreeWindowHost = useMemo<TreeWindowHostV1>(() => {
    const scoped = (bodyKey: string) => `panel:${spawnedPanelBodyKeyV1((sessionRef.current === null ? null : parsePanelState(sessionRef.current.viewState)?.activeSpawnedId) ?? null, bodyKey)}`;
    return {
      openStatesFor: (bodyKey) => treeWindowHost.openStatesFor(scoped(bodyKey)),
      setFormPage: (bodyKey, windowId, page) => treeWindowHost.setFormPage?.(scoped(bodyKey), windowId, page),
      setOpen: (bodyKey, nodeKey, open) => treeWindowHost.setOpen(scoped(bodyKey), nodeKey, open),
      reportWindows: (bodyKey, requests, viewportRows) => treeWindowHost.reportWindows(scoped(bodyKey), requests, viewportRows),
    };
  }, [treeWindowHost]);
  /** 🪟️ The streaming channel of one concrete window, distinct from panel bodies and sibling windows. */
  const windowTreeContextsRef = useRef(new Map<string, TreeWindowContextValue>());
  const windowTreeContext = useCallback(
    (bodyKey: string): TreeWindowContextValue => {
      const known = windowTreeContextsRef.current.get(bodyKey);
      if (known) return known;
      const created = createTreeWindowContextV1(`window:${bodyKey}`, treeWindowHost);
      windowTreeContextsRef.current.set(bodyKey, created);
      return created;
    },
    [treeWindowHost],
  );
  //#endregion 🪟️TreeWindows
  /** 🧭️ The route and every identity re-establishment share ONE serial lane ({@link createShellSessionLaneV1}):
   * `applyShellUri` never re-enters (lane 5-A's measured `Maximum call stack size exceeded` came from a
   * reentrant chain, ticket 26/08/17), and — unlike the depth guard that used to stand here — a route asked
   * for mid-flight is applied after the flight instead of being dropped (ticket 26/09/23 U5). The lane
   * applies the NEWEST `applyShellUri`, so a queued route sees the session the flight left behind.
   *
   * Only routes that REPLACE the session enter it. `/hub` (AU2's hub connection surface: sign in, browse/switch/create
   * a space, invite, redeem) is an overlay over whatever is open — the route effect opens and closes it on the spot,
   * so it can never wait behind a session switch (G10 S4: "Open Hub and Spaces" set `/hub` and showed nothing while a
   * space route was still in flight). A route's document opening is started in lane order but not awaited there: a hub
   * socket that is slow to attach must not hold every later route. */
  const applyShellUriRef = useRef<(uri: string, preservedViewState?: ViewModel) => Promise<boolean>>(async () => false);
  /** 🧭️ The route in effect ({@link createShellRouteLedgerV1}): the route effect never re-applies it; a replaced session
   * ({@link establishPrimarySession}) or an explicit navigation ({@link navigateShellUri}) invalidates it. */
  const shellRouteLedgerRef = useRef(createShellRouteLedgerV1());
  const shellSessionLaneRef = useRef(createShellSessionLaneV1<{ readonly uri: string; readonly preservedViewState?: ViewModel }>(async (request) => {
    const generation = shellRouteLedgerRef.current.begin();
    shellRouteLedgerRef.current.settle(generation, request.uri, await applyShellUriRef.current(request.uri, request.preservedViewState));
  }));
  //#region 🔖️BuiltNodeStores
  /** 🧬️ Per-window/panel `📃️UiDocumentStore`s, keyed the way `windowUiByWindowId`/`panelBodyStoreByKey` are
   * (a spawned window's store, `spawned:<windowId>`, is the ONLY holder of its body) — one stable store instance per key, reloaded via
   * `loadSnapshot`/`builtNodeToSnapshot` whenever that key's authored `BuiltNode` reference actually
   * changes (the reducer's own `mergeRecordPreservingIdentity` already keeps an unchanged window's
   * `BuiltNode` reference-stable across a `refreshUi` cycle, so this rarely reloads). Plain ref-backed
   * memoization, not a custom hook — the call sites live inside `useMemo` callbacks over `.map()`,
   * where a hook call would violate the Rules of Hooks. */
  const builtNodeStoreCacheRef = useRef(createBuiltNodeStoreCacheV1());
  const builtNodeStoreFor = useCallback((key: string, node: BuiltNode): UiDocumentStore => builtNodeStoreCacheRef.current.storeFor(key, node), []);
  useLayoutEffect(() => builtNodeStoreCacheRef.current.flushPendingReloads());
  //#endregion 🔖️BuiltNodeStores

  return {
    catalog, pluginFilter, plugins, surfaceSessionFactories, backboneWorkerFactory, documentServices, hostPorts, appId, appRole,
    brand, suppressAutoIntroduction, navbarTrailingItems, scope, documents, localDocumentOwnerRegistry, shellContextMenuTitleLabel, hostConfig, hostMode,
    measuredDevice, mobile, locks, defaults, ephemeral, shellState, dispatch, utilityGenerationByWindowRef, mountedWindowOwnersRef, programInteractions, localInteraction, localSourceRevisions, stagedActions, openSecretPrompts, openWithPrompts, localSourceOwnerRef, localSourceRefreshRef, historyStore,
    historyOrderRef, historyOrderByProgramRef, exampleOptionsRef, committedExamplesByProgramRef, exampleBeforePickByProgramRef, focusedExampleProgramRef,
    loadedPlugins, pluginStatusById, pluginSupervisorById, session, error, sessionFault, instanceFault, localPrograms,
    uiAppearance, uiLayout, uiDriverId, uiCustomDrivers, uiDriverDraft, uiLocale, uiTerminology, uiThemeId, operationRevealDelay, operationRevealDelayBounds,
    uiCustomThemes, uiThemeDraft, uiKeybindingOverrides, applyHistoryPatch, leftoverInspectionEpoch,
    leftoverInspectionIdsRef, leftoverReplaceRefreshBodiesV1, forceReloadLiveUiStoresV1, applyLeftoverInteractionView,
    refreshHistorySnapshot, hostPlugin, hostApp, landingApp, landingAppId, hostAppId, hostControllerId,
    hostCatalogueTabId, spacePrograms, windowUiByWindowId, windowEngagementsByWindowId, windowMeasuresByWindowId,
    toolMeasuresByToolId, panelBodyStoreByKey, appLabelsOverlay, appCatalogue, spawnedWindowActivityByWindowId,
    spawnedWindowFaults, spawnedWindowEngagements, spawnedWindowMeasures, actionPaneFoldedByWindowId,
    actionPaneExpandedByWindowId, actionPaneStagedArgsByKey, activeUtilityByWindowId, activeToolId, expandedCommandId,
    commandStagedArgsByCommandId, panels, dockOverride, panelPathMemory, treeOpenStates, activeWindowId, shellLayout,
    activeExampleId, mobilePanelPath, mobilePanelVisible, extraWindowInstances, windowTitlesById, windowIconsById,
    world3dWindowViewRegistry, primaryWorld3dOwner, world3dWindowViews, searchOpen, findOpen, introductionStepIndex,
    introductionCompletedInteractions, overlayDialogs, transientNotice, openWithFocusRole, dialogOpeningRef,
    activeTutorialId, tutorialPlaying, tutorialRate, tutorialMuted, tutorialCaptionsOn, tutorialRecording,
    tutorialDeviated, uiNamedLayouts, commitUiPreferenceRef, syncBackboneUri, syncCardKind, syncDraftPath,
    syncStatusByDocumentId, mergePolicy, selectedConflictId, inferencePortRuntimeKey, inferencePort,
    refreshGenerationRef, replaceBodiesGenerationRef, clipboardFragmentRef, clipboardQueue, appRegistrationsJsonRef,
    spawnedRefreshSlotsRef, spawnedWorkspacesRef, contributorInstancesRef, contributorPassesRef, externalSlotNodesRef, layoutSeedKeyRef, layoutCarryRef,
    extraWindowCounterRef, shellContextMenu, setShellContextMenu, extraWindowInstancesRef, settleOperation,
    awaitOperationSettle, sessionWorkRef, inputBarrier, keyboard, documentLoadGateRef, browserOpeningRef, operationDocumentLoads, sealedInstancesRef, sessionSwitchGateRef, surfaceSwitchBusy,
    setSurfaceSwitchBusy, dropForSealedInstance, dropForRetiredInstance, setWindowTitle, setWindowIcon,
    uiRefreshCacheRef, spawnedRefreshLedgerRef, openSpaceIdRef, openSpaceEpochRef, openSpaceId, rememberOpenSpaceId,
    openInstanceIdRef, sessionRef, treeWindowSchedulerRef, refreshUiRef, panelTreeConfigCacheRef, treeWindowGeneration,
    treeWindowHost: panelTreeWindowHost, windowTreeContext, applyShellUriRef, shellRouteLedgerRef, shellSessionLaneRef,
    builtNodeStoreCacheRef, builtNodeStoreFor
  };
}
//#endregion FrameworkOsShell

/** 🗃️ Shell state shapes: every slice of the shell store (plugin runtime, windows, action panes, panels, layout, overlays, tutorial, preferences, sync, inference, merge, command panel) and the updatable field helpers. */
import { spawnedIdOfWindowInstanceV1 } from "./program-owner.ts";
import type { ShellDialogV1 } from "../../🏛️ShellHost/🗨️dialog-origin/🟦️.ts";
import { type Anchor, type ElementsSurfaceAppearance, type IconName, type UiChromeLayout, type UiDriver, type UiLocale, type UiTheme } from "@semio-tech/ui-react";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { type AppRole, type Conflict, type ConflictId, type DockSkeleton, type MergePolicy, type AppCatalogue, type PluginAppLabelsOverlay, type Severity, type BuiltNode, type WindowEngagement, type WindowMeasure } from "@semio-tech/framework";
import { type ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { type InstalledServiceStatusV1 } from "@semio-tech/framework/inference/service";
import { DEFAULT_PANEL_WIDTH_PX } from "../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import type { WindowFault } from "../../🏛️ShellHost/🩺️fault/🟦️.ts";
import type { UiDocumentStore } from "../../📃️UiDocumentStore/🟦️.tsx";
import type { ActiveSession, LoadedProgramState, PluginPanelStatus, PluginSupervisorState } from "../📦️program-sessions/🟦️.ts";
import type { SyncCardKind } from "../👥️peer-interaction/🟦️.ts";

/** 🧮️ Single consolidated `useReducer` state tree for `FrameworkOsShell`, replacing what used to be ~38 independent `useState` calls with one dispatch-driven store, grouped by concern. */
//#region 🧮️ShellStore
//#region slice shapes
export type PluginRuntimeState = {
  readonly loadedPlugins: readonly LoadedProgramState[];
  readonly pluginStatusById: Readonly<Record<string, PluginPanelStatus>>;
  readonly pluginSupervisorById: Readonly<Record<string, PluginSupervisorState>>;
  readonly session: ActiveSession | null;
  readonly error: string | null;
  /** 🩺️ The classified cause behind {@link PluginRuntimeState.error}, moved in lockstep with it by
   * the one `SET_ERROR` case so a banner and its discriminator can never drift apart. */
  readonly sessionFault: WindowFault | null;
  /** 🩺️ A classified fault raised by a BACKGROUND command against the live instance (today the
   * conflicts roster read), which leaves the canvas mounted — so it stamps the window bodies rather
   * than replacing them, unlike {@link PluginRuntimeState.sessionFault}. */
  readonly instanceFault: WindowFault | null;
};

/** 🪪️ What the shell holds of one window's body: the store its mounted body subscribes to and the body's activity. The body itself lives only in that store, so a body change never moves the shell state record. */
export type WindowUiHeadV1 = { readonly store: UiDocumentStore; readonly activity?: BuiltNode["activity"] };

/** 🪟️ Window UI/engagements/measures are keyed by window INSTANCE id, never by window kind — two
 * instances of the same kind (e.g. split top/perspective panes) must never share chrome or options. */
export type WindowUiState = {
  readonly windowUiByWindowId: Readonly<Record<string, WindowUiHeadV1>>;
  readonly windowEngagementsByWindowId: Readonly<Record<string, WindowEngagement>>;
  readonly windowMeasuresByWindowId: Readonly<Record<string, readonly WindowMeasure[]>>;
  /** 🛠️ Mode-level tool measures, keyed by TOOL id (never a window id) — see `DocumentApp::tool_measures`. */
  readonly toolMeasuresByToolId: Readonly<Record<string, readonly WindowMeasure[]>>;
  /** 🗂️ One body store per panel key (a spawned program's under its prefixed key). The record moves only when a panel
   * gains its store; a body that changes is loaded into that store outside render and re-renders only the mounted
   * panel tree (ticket 26/09/23 F3: writer's Inspection body re-rendered the whole shell on every keystroke). */
  readonly panelBodyStoreByKey: Readonly<Record<string, UiDocumentStore>>;
  readonly appLabelsOverlay: PluginAppLabelsOverlay;
  /** 🛍️ The active app instance's APP-STATIC operator/palette catalogue, fetched once from the reserved
   * `framework.section.catalogue` retained surface and handed to every scene host through
   * `AppCatalogueContext`. Never carried on a scene payload — see that context's own docstring. */
  readonly appCatalogue: AppCatalogue;
};

export type SpawnedWindowState = {
  /** 🪟️ Which of the focused spawned program's windows have a body, and that body's activity, keyed by the SHELL
   * window instance id (`${spawnedId}::${windowKindId}`) — one entry per window kind the spawned app declares. The
   * bodies themselves live only in the shell's per-window `📃️UiDocumentStore`s (`BuiltNodeStoreCacheV1`), loaded
   * outside render, so a refresh that changes body CONTENT alone updates the mounted `UiNodeView`s and never
   * re-renders the shell (ticket 26/09/23 F3: a puzzle3d hover re-rendered the whole shell twice, 69 ms per
   * transition). */
  readonly spawnedWindowActivityByWindowId: Readonly<Record<string, BuiltNode["activity"]>>;
  /** 🩺️ Why `spawnedWindowActivityByWindowId` went empty, when it went empty because the guest faulted
   * rather than because the windows legitimately have nothing to draw — the difference an empty body
   * cannot show. */
  readonly spawnedWindowFaults: Readonly<Record<string, WindowFault>>;
  readonly spawnedWindowEngagements: Readonly<Record<string, WindowEngagement>>;
  readonly spawnedWindowMeasures: Readonly<Record<string, readonly WindowMeasure[]>>;
};

export type ArgumentDrafts = Readonly<Record<string, Readonly<Record<string, unknown>>>>;

/**
 * 🧰️ Per-window Action rail (P1–P5) state: fold/expand chrome, locally-buffered staged arg values
 * (keyed by {@link actionStageKey}, never dispatched until Execute), and the host-owned active utility per
 * window (never a document field, never a VCS operation). See {@link WindowActionPane}.
 */
export type ActionPaneState = {
  readonly foldedByWindowId: Readonly<Record<string, boolean>>;
  readonly expandedByWindowId: Readonly<Record<string, string | null>>;
  readonly stagedArgsByKey: ArgumentDrafts;
  readonly activeUtilityByWindowId: Readonly<Record<string, string | null>>;
  /** 🛠️ App tool for the active mode, independent of each window’s utility. */
  readonly activeToolId: string | null;
};

/** 🧰️ Composite key into {@link ActionPaneState.stagedArgsByKey}. */
export function actionStageKey(windowId: string, actionId: string): string {
  return JSON.stringify([windowId, actionId]);
}

export function actionStageAddress(key: string): readonly [string, string] {
  return JSON.parse(key);
}

export type ExtraWindowInstance = { readonly id: string; readonly windowKindId: string; readonly title: string };

/** 🧭️ Per-anchor fold/size/active-tab-path state for one of the six {@link Panel}s. */
export type PanelState = {
  readonly visible: boolean;
  readonly size: number;
  readonly path: readonly string[];
};

export function initialPanels(): Record<Anchor, PanelState> {
  const panel = (): PanelState => ({ visible: false, size: DEFAULT_PANEL_WIDTH_PX, path: [] });
  return { "top-left": panel(), "top-middle": panel(), "top-right": panel(), "right-middle": panel(), "bottom-right": panel(), "bottom-middle": panel(), "bottom-left": panel(), "left-middle": panel() };
}

export type ShellLayoutState = {
  readonly panels: Record<Anchor, PanelState>;
  /** 🗄️ User-rearranged dock diff against `defaultDock`, persisted via `DockLayoutStore`; `null` means "use the computed default arrangement". */
  readonly dockOverride: DockSkeleton | null;
  /** 🌱️ Per-branch drill-down memory across every anchor + mobile (see `progressPanelTabSelection`), persisted via `DockUiStateStore`. */
  readonly panelPathMemory: Readonly<Record<string, string>>;
  /** 🌱️ Persisted tree section/group expansion, namespaced per {@link PanelTreeUnit}, persisted via `DockUiStateStore`. */
  readonly treeOpenStates: Readonly<Record<string, boolean>>;
  readonly activeWindowId: string | null;
  /** 🎯️ Session-local focus order, newest first; pruned when window owners retire. */
  readonly recentWindowIds: readonly string[];
  readonly shellLayout: WindowLayoutNode | null;
  readonly activeExampleId: string;
  readonly mobilePanelPath: readonly string[];
  /** 📱️ Whether the merged mobile panel is open — dedicated state (not derived from `panels[anchor].visible`) so desktop-persisted anchor visibility never auto-opens the mobile strip on hydrate. Never persisted; mobile always boots canvas-first. */
  readonly mobilePanelVisible: boolean;
  readonly extraWindowInstances: readonly ExtraWindowInstance[];
  /** 🏷️ Live window-title overrides (projection labels, etc.) keyed by window instance id — base kinds and extras. */
  readonly windowTitlesById: Readonly<Record<string, string>>;
  /** 🖼️ Live window-icon overrides (projection icons, etc.) keyed by window instance id — base kinds and extras. */
  readonly windowIconsById: Readonly<Record<string, IconName>>;
};

export type OverlayState = {
  readonly searchOpen: boolean;
  readonly findOpen: boolean;
  /** 🎓️ Current step of the active app's introduction walkthrough, or `null` when none is playing. */
  readonly introductionStepIndex: number | null;
  /** 🚦️ Introduction launch keys already auto-started during this shell lifetime — keeps a dismissed
   * replay-on-load tour dismissed while still allowing a different app/brand introduction to launch. */
  readonly introductionAutoStartedKeys: readonly string[];
  /** ✅️ Indices into the active step's `interactions` that are done — reset whenever the step changes. */
  readonly introductionCompletedInteractions: readonly number[];
  /** 🗨️ The open declared dialog (id + `Effect`-seeded args), or `null` when none is open. */
  readonly dialog: ShellDialogV1 | null;
  /** 🧯️ A non-blocking, auto-dismissing notice — e.g. a `"viewer.read-only"` fault arriving from the
   * host (contract freeze §2.3/§5: surfaces as a notice, never a crash). `null` when nothing to show. */
  readonly transientNotice: TransientNotice | null;
  /** 👁️✏️ Which role group the Document panel's "Open with…" section should default-expand —
   * set by the `open-artifact-with-viewer`/`open-artifact-with-editor` palette commands (contract
   * freeze §5) right before focusing the panel; `null` leaves both groups at their own default. */
  readonly openWithFocusRole: AppRole | null;
};

/** 🧯️ One non-blocking shell notice — `code` carries the originating fault code (e.g.
 * `SURFACE_FAULT_CODES.ViewerReadOnly`, or `"app.command.rejected"` for a rejected local dispatch —
 * contract freeze `26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS` §C8/§C9)
 * when the notice was raised from a decoded {@link Fault}, `undefined` for a locally-raised notice.
 * `kind` widened from the original `"info" | "error"` to the full four-level {@link Severity}
 * vocabulary so a rejected dispatch's own worst level (`DispatchReport.worst`) can render as
 * `"warning"`/`"fatal"` too, not just collapse onto `"error"`. */
export type TransientNotice = {
  readonly id: number;
  readonly message: string;
  readonly kind: Severity;
  readonly code?: string;
  readonly action?: Readonly<{ label: string; run(): void; available?(): boolean }>;
  readonly details?: Readonly<{ label: string; items: readonly string[] }>;
  readonly held?: boolean;
};

/** 🎥️ Playback/recording state of the active `TutorialDefinition` — mutually exclusive with `overlays.introductionStepIndex` (see `SET_TUTORIAL`/`SET_INTRODUCTION_STEP` reducer cases). `playing`/`rate`/`muted`/`captionsOn`/`recording`/`deviated` are all UI-only (never persisted into the tutorial data itself). */
export type TutorialState = {
  readonly activeTutorialId: string | null;
  readonly playing: boolean;
  readonly rate: number;
  readonly muted: boolean;
  readonly captionsOn: boolean;
  readonly recording: boolean;
  /** 🧲️ True while the user has diverged from the recorded state during playback (auto-pauses); pressing play again converges the camera over `TUTORIAL_CONVERGE_MS` before resuming. */
  readonly deviated: boolean;
};

/** 🎥️ Precomputed, shell-native restore point for `APPLY_TUTORIAL_UI_SNAPSHOT` — every cross-slice lookup (window-kind labels, layout conversion) is resolved by the caller (`applyTutorialUiSnapshotToShell`, which has `session`/`appLabelsOverlay` in scope) so every slice reducer stays pure/local. */
export type TutorialShellUiSnapshot = {
  readonly activeWindowId: string | null;
  readonly shellLayout: WindowLayoutNode | null;
  readonly extraWindowInstances: readonly ExtraWindowInstance[];
  readonly panelPatches: Partial<Record<Anchor, { readonly visible: boolean; readonly path: readonly string[] }>>;
  readonly treeOpenStates: Readonly<Record<string, boolean>>;
  readonly activeUtilityByWindowId: Readonly<Record<string, string | null>>;
  readonly activeToolId: string | null;
  readonly dialog: ShellDialogV1 | null;
  readonly commandPanelOpen: boolean;
};

export type UiPrefsState = {
  readonly uiAppearance: ElementsSurfaceAppearance;
  readonly uiLayout: UiChromeLayout;
  readonly uiDriverId: string;
  readonly uiCustomDrivers: Record<string, UiDriver>;
  readonly uiDriverDraft: UiDriver | null;
  readonly uiLocale: UiLocale;
  readonly uiTerminology: string;
  readonly uiThemeId: string;
  readonly uiCustomThemes: Record<string, UiTheme>;
  readonly uiThemeDraft: UiTheme | null;
  readonly uiKeybindingOverrides: Record<string, string>;
};

export type SyncState = {
  readonly syncBackboneUri: string | null;
  readonly syncCardKind: SyncCardKind | null;
  readonly syncDraftPath: string;
  /** 🚦️ Per-document sync health fed by `🟦️backbone-🟦️worker.ts`'s `DocumentEvent::Status` events, keyed by `documentId`. */
  readonly syncStatusByDocumentId: Readonly<Record<string, ArtifactSyncStatus>>;
};

/** 💡️ Host-owned ephemeral inference-port slice, keyed by the exact hub document runtime key. It
 * is fed solely by `🏪️store/👷️worker/🟦️.ts`'s
 * `inference-port-status` responses and by the shell's own operator intents; nothing in it is ever
 * persisted, and the proposal itself reaches a document only through the hub's server-stamped
 * approval command. */
export type InferenceState = {
  readonly portByRuntimeKey: Readonly<Record<string, InstalledServiceStatusV1>>;
  /** 🎫️ The operation epoch that currently owns the worker-side port, or `null` when none does. */
  readonly operationEpoch: number | null;
  /** 🗂️ The document runtime key the live operation belongs to, or `null` when none does. */
  readonly operationRuntimeKey: string | null;
};

/** ⚖️ Merge-outcome/first-class-conflict slice (contract freeze `26/08/16/MUTATION-OUTCOMES-MERGE-
 * POLICIES-AND-FIRST-CLASS-CONFLICTS` §C3/§C5/§C9) — `mergePolicy` mirrors the persisted
 * `os.config.merge-policy` setting (`🎚️config/🧬️schema/🧬️mutations/🛡️change-merge-policy`),
 * `conflicts` is this authority's `Conflict` roster as of the last `MergeReport`/`Conflicts` frame,
 * `selectedConflictId` drives the `📌️ChromePanels` Conflicts panel's `🔺️DiffViewHost` preview. Whether a
 * peer batch is currently quarantined is DERIVED (see {@link selectQuarantinedConflicts}), never a
 * separate stored flag — it is exactly "any `Open` `Quarantined` conflict in this list". */
export type MergeState = {
  readonly mergePolicy: MergePolicy;
  readonly conflicts: readonly Conflict[];
  readonly selectedConflictId: ConflictId | null;
};

/**
 * 🎛️ Command palette state not already covered by the generic per-anchor `Panel` state: the command
 * whose arg form is expanded one level above the command list (exclusive — only one at a time), and
 * locally-buffered staged arg values (never dispatched until Execute). Which category is active/folded
 * lives in `layout.panels["bottom-middle"]` like any other anchor — see `buildCommandCategoryTabs`.
 */
export type CommandDraftsV1 = {
  readonly expandedCommandId: string | null;
  readonly stagedArgsByCommandId: ArgumentDrafts;
};

export type CommandPanelState = CommandDraftsV1 & {
  readonly inactive?: Readonly<Record<string, CommandDraftsV1>>;
};

export type ShellState = {
  readonly pluginRuntime: PluginRuntimeState;
  readonly windowUi: WindowUiState;
  readonly spawnedWindow: SpawnedWindowState;
  readonly actionPane: ActionPaneState;
  readonly commandPanel: CommandPanelState;
  readonly layout: ShellLayoutState;
  readonly overlays: OverlayState;
  readonly tutorial: TutorialState;
  readonly uiPrefs: UiPrefsState;
  readonly sync: SyncState;
  readonly inference: InferenceState;
  readonly merge: MergeState;
};

//#endregion slice shapes
//#region actions
/** 🌀️ A `useState`-style value-or-updater payload, kept so every migrated `setXxx` call-site can dispatch its existing `value` or `(prev) => next` argument unchanged. */
export type Updatable<T> = T | ((prev: T) => T);

export const resolveUpdatable = <T,>(next: Updatable<T>, prev: T): T => (typeof next === "function" ? (next as (prev: T) => T)(prev) : next);

/** 🪞️ Writes one field of a slice, keeping the slice's IDENTITY when the value did not change. Every
 * slice reducer used to spread a fresh object on every action, so `shellReducer` returned a new
 * `ShellState` for every dispatch — even the eight identity-preserving dispatches one guest refresh
 * fans out (`mergeRecordPreservingIdentity` kept the entries, the spread threw the bail-out away) —
 * and `useReducer` re-rendered the whole shell tree on every hover echo, measured at ~20 ms of chrome
 * reconcile per pointer move. A same-value write is now a no-op React bails out of. */
export function withField<S extends object, K extends keyof S>(state: S, key: K, value: S[K]): S {
  return Object.is(state[key], value) ? state : { ...state, [key]: value };
}

/** 🪦️ The windows a retirement event removes: the exact shell window instance ids plus every program id whose `${programId}::` namespace goes with it. */
export type RetiredWindowsV1 = Readonly<{ windowIds: readonly string[]; programIds: readonly string[]; roster?: readonly string[] }>;

/** 🪦️ True when `key` is a window instance id (or a panel/tool key namespaced under a program) that `retired` removes. */
export function windowKeyRetiredV1(key: string, retired: RetiredWindowsV1): boolean {
  if (retired.windowIds.includes(key)) return true;
  const owner = spawnedIdOfWindowInstanceV1(key, retired.roster ?? retired.programIds);
  return owner !== null && retired.programIds.includes(owner);
}

/** 🪦️ True when a staging key belongs to a window that `retired` removes. */
export function stageKeyRetiredV1(key: string, retired: RetiredWindowsV1): boolean {
  return windowKeyRetiredV1(actionStageAddress(key)[0], retired);
}

/** 🪦️ `record` without the entries `doomed` selects, keeping the identity when none match so downstream memos still bail. */
export function withoutRetiredKeysV1<T>(record: Readonly<Record<string, T>>, doomed: (key: string) => boolean): Readonly<Record<string, T>> {
  const kept = Object.entries(record).filter(([key]) => !doomed(key));
  return kept.length === Object.keys(record).length ? record : Object.fromEntries(kept);
}

/** 🔁️ What a program keeps when a new instance replaces its old one under the SAME program id: the windows the new instance declared and has just refreshed. Everything else under `${programId}::` belonged to the old instance. */
export type ReplacedInstanceV1 = Readonly<{ programId: string; liveWindowIds: readonly string[]; roster?: readonly string[] }>;

/** 🔁️ True when `key` is old-instance state in a refresh-owned slice: inside the program's namespace but not a live window. */
export function staleAfterReplacementV1(key: string, replaced: ReplacedInstanceV1): boolean {
  return ownedByReplacedInstanceV1(key, replaced) && !replaced.liveWindowIds.includes(key);
}

/** 🔁️ True when `key` is old-instance state in a user-owned slice (active utility, fold, expansion, staged args): the whole namespace, live windows included, because the choice was made against the old instance. */
export function ownedByReplacedInstanceV1(key: string, replaced: ReplacedInstanceV1): boolean {
  return spawnedIdOfWindowInstanceV1(key, replaced.roster ?? [replaced.programId]) === replaced.programId;
}

/** 🪦️ `state` with `patch` applied, or `state` itself when every patched field keeps its identity. */
export function withFieldsV1<S extends object>(state: S, patch: Partial<S>): S {
  return (Object.keys(patch) as (keyof S)[]).every((key) => Object.is(state[key], patch[key])) ? state : { ...state, ...patch };
}
//#endregion actions
//#endregion 🧮️ShellStore

/** 🌳️ Utility registry, UI-intent helpers, the tree-window scheduler and the cached tree-panel configurations.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHelpers}, which re-exports every public name below so import specifiers stay unchanged.
 */

// #region 🔌️Adapters
import {
  FRAMEWORK_HISTORY_BODY_KEY,
  type ActionDescriptor,
  type AppDefinition,
  type AppWindowKindDefinition,
  type BuiltNode,
  type DerivedUtilitySpec,
  deriveUtilityNodes,
  pendingPanelUiNode,
  type PluginAppLabelsOverlay,
  type UiIntent,
  type UtilityDefinition,
  type UtilityNode,
  type ViewTreeWindowRequest
} from "@semio-tech/framework";
// #endregion 🔌️Adapters
import { formatKeybindingShortcut, TREE_WINDOW_BODY_NODE_BUDGET, type TreePanelConfig, UI_TERMINOLOGY_NATIVE, useTranslation } from "@semio-tech/ui-react";
import { WINDOW_RESOURCE } from "@semio-tech/ui-contract/window-resource";
import { useCallback, useEffect, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { beginSelectionGuardV1, cancelSelectionGuardV1, observeInspectorRevisionV1, ownerSelectionBlockedV1, acknowledgeInspectorV1, subscribeSelectionGuardV1 } from "./🎯️selection-guard/🟦️.ts";
import { ShellFaultBoundary } from "../../🐚️Shell/🧯️fault-boundary/🟦️.tsx";
import { builtNodeToSnapshot, rowActivationBinding, UiDocumentStore } from "../../📃️UiDocumentStore/🟦️.tsx";
import type { UiInterpreterContext } from "../../🗣️Interpreter/🧷️interpreter-context/🟦️.ts";
import type { LocalDocumentOwnerV1 } from "../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { InterpretedUiNode } from "../../🗣️Interpreter/🟦️.tsx";
import { HistoryBodyScopeContext } from "./history-shortcuts";
import { uiIntentToActionDescriptor } from "../../🗣️Interpreter/🎬️intent-descriptor/🟦️.ts";
import { TreeWindowContext, type TreeWindowContextValue, type TreeWindowReportV1 } from "../../🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import {
  EMPTY_APP_LABELS_OVERLAY,
  FRAMEWORK_CHECKIN_CONTROLLER_ID,
  resolveAppLabel,
  resolveManifestLabel,
  ribbonParentLabel,
  shellLabel
} from "../🏷️labels/🟦️.tsx";

//#region ShellHelpers
/** 🎭️ The panels of an actor-bound (hub) document, rendered by the document's verified browser actor rather than
 * the shell's local instance, which never sees the live document (ticket 26/09/23 C10, audit G-P1-4). `stores`
 * holds one retained store per panel-tab id, patched in place by the actor's offers; `onIntent` routes that
 * panel's gestures back to the same actor, except the host-owned ones ({@link panelActionRoutesThroughHostV1}), which
 * go to the shell's `onAction`. A tab without a store yet shows the pending body — never the local instance's stale one. */
export type BrowserActorPanelHostV1 = Readonly<{
  stores: ReadonlyMap<string, UiDocumentStore>;
  onIntent: (tabId: string, intent: UiIntent) => void | Promise<void | import("../../🏛️ShellHost/🎯️input-ledger/🟦️.ts").InputOutcomeV1>;
  onAction: (action: ActionDescriptor) => void;
}>;

//#region 🧰️UtilityRegistry
/** 🧰️ Resolve only this window kind’s declared utilities, once each in declaration order. */
export function resolveUtilities(app: Pick<AppDefinition, "utilities">, windowKind: Pick<AppWindowKindDefinition, "utilities">): UtilityDefinition[] {
  const registry = new Map((app.utilities ?? []).map(utility => [utility.id, utility] as const));
  return [...new Set(windowKind.utilities ?? [])].flatMap(id => {
    const utility = registry.get(id);
    return utility ? [utility] : [];
  });
}

/** 🧰️ Resolves a `UtilityDefinition.group` id's display label: the app's own `groupLabels` overlay first, then the manifest's `groupLabel`, then the shared `ui.ribbon.parent.*` chrome vocabulary for known category ids ({@link ribbonParentLabel}), else the raw id. */
function resolveUtilityGroupLabel(group: string, declared: string, appLabelsOverlay: PluginAppLabelsOverlay): string {
  return resolveAppLabel(appLabelsOverlay, "group", group, declared || (ribbonParentLabel(group) ?? group));
}

/** 🧰️ One `UtilityDefinition` → the lean `DerivedUtilitySpec` consumed by {@link deriveUtilityNodes}, resolving the label (and, for grouped utilities, the group label) through the app's locale/terminology overlay. `UtilityDefinition.label` is a manifest `LocalizedLabel` field. */
function utilityDefinitionToSpec(utility: UtilityDefinition, declaredGroupLabel: unknown, appLabelsOverlay: PluginAppLabelsOverlay, terminology: string, locale: string): DerivedUtilitySpec {
  return {
    id: utility.id,
    label: resolveAppLabel(appLabelsOverlay, "utility", utility.id, resolveManifestLabel(utility.label, terminology, locale)),
    iconId: utility.iconId,
    shortcut: (utility.keys ? formatKeybindingShortcut(utility.keys) : "") || undefined,
    group: utility.group ?? undefined,
    groupLabel: utility.group ? resolveUtilityGroupLabel(utility.group, resolveManifestLabel(declaredGroupLabel, terminology, locale), appLabelsOverlay) : undefined,
    category: utility.category ?? "utilities",
  };
}

/**
 * 🧰️ Builds the window utility bar `UtilityNode[]` for one window purely from the static utility registry plus
 * the host-owned active utility id — the replacement for the deleted program `list-tools` sourcing. Each
 * `setActiveUtility` descriptor is tagged with `windowId` so activation is scoped to this exact window.
 * A never-written register (`undefined`) shows the kind's authored `initialUtilityId` as armed; an explicit clear (`null`) stays cleared.
 */
export function resolveUtilityNodes(
  app: Pick<AppDefinition, "utilities" | "controllerId" | "utilityGroups">,
  windowKind: Pick<AppWindowKindDefinition, "utilities" | "initialUtilityId">,
  activeUtilityId: string | null | undefined,
  windowId: string,
  appLabelsOverlay: PluginAppLabelsOverlay = EMPTY_APP_LABELS_OVERLAY,
  terminology: string = UI_TERMINOLOGY_NATIVE,
  locale: string,
  generation?: number,
): UtilityNode[] {
  const utilities = resolveUtilities(app, windowKind);
  if (utilities.length === 0) return [];
  const groupLabels = new Map<string, unknown>();
  for (const utility of app.utilities) {
    if (utility.group && utility.groupLabel !== undefined && !groupLabels.has(utility.group)) groupLabels.set(utility.group, utility.groupLabel);
  }
  return deriveUtilityNodes(
    app.controllerId,
    windowId,
    utilities.map((utility) => utilityDefinitionToSpec(utility, utility.group ? groupLabels.get(utility.group) ?? app.utilityGroups?.[utility.group] : undefined, appLabelsOverlay, terminology, locale)),
    (activeUtilityId === undefined ? windowKind.initialUtilityId : activeUtilityId) ?? undefined,
    generation,
  );
}
//#endregion 🧰️UtilityRegistry

//#region 🪟️TreeWindows
/** 🪟️ Trailing debounce on a scroll's window reports. A scroll gesture re-measures once per animation
 * frame; one partial refresh per frame would be one wasm crossing per frame. 40 ms is under the ~60 ms
 * a reader notices as lag and above the frame period, so a continuous drag sends at most ~25 requests
 * per second and a flick sends exactly one — the settle. An OPEN toggle is not debounced at all: it is
 * a discrete gesture whose whole feedback is the rows appearing. */
export const TREE_WINDOW_REPORT_DEBOUNCE_MS = 40;

/** 🪟️ Rows a container the host has just opened asks for before the observer has measured it —
 * mirrors the SDK's own `TREE_WINDOW_DEFAULT_ROWS` (`🔌️plugin/🦀️.rs`, region `🔖️PanelPaging`). Only
 * ever the fallback: the owning surface's measured `treeViewportRows` is the better number and wins. */
export const TREE_WINDOW_DEFAULT_ROWS = 48;

/** 🪟️ One surface's host-owned tree state. Keyed by AUTHORED node key throughout, so it survives a
 * body refresh, a `UiDocumentStore` re-mint and the DFS renumbering both of those cause. */
type TreeWindowBodyState = {
  viewportRows?: number;
  readonly open: Map<string, boolean>;
  readonly formPages: Map<string, number>;
  pageGeneration: number;
  readonly windows: Map<string, { readonly offset: number; readonly rows: number }>;
  /** 🪟️ Every node key the observer has ever reported for this body. What it separates is "opened, not in
   * the body yet" — which asks for one viewport of rows so the chevron's promise is kept — from "was in the
   * body, is not now" (a folded ancestor, a document switch), which asks for nothing at all. Without it a
   * container that has left the body keeps claiming a viewport's worth of the guest's node ledger from the
   * containers the reader is actually looking at (📓️s3-review-streaming-loop.md §3). An explicit re-open
   * takes a key back out: that gesture IS "give me rows". */
  readonly measured: Set<string>;
};

export type TreeWindowSchedulerOptionsV1 = {
  /** 🔁️ Fires ONE `refreshUi(session, { kind: "partial", panelBodies: [bodyKey] })`. The caller owns
   * the promise and must call {@link TreeWindowSchedulerV1.settled} when it resolves. */
  /** `continuation` marks a refresh that only fetches what the last publication named. */
  readonly refresh: (bodyKey: string, continuation: boolean) => void;
  readonly debounceMs?: number;
  readonly setTimer?: (run: () => void, ms: number) => unknown;
  readonly clearTimer?: (handle: unknown) => void;
};

export type TreeWindowSchedulerV1 = {
  readonly setFormPage: (bodyKey: string, windowId: string, page: number) => void;
  readonly resolveFormPage: (bodyKey: string, windowId: string, requested: number, resolved: number, generation: number) => boolean;
  readonly setOpen: (bodyKey: string, nodeKey: string, open: boolean) => void;
  readonly reportWindows: (bodyKey: string, requests: readonly { readonly nodeKey: string; readonly offset: number; readonly rows: number }[], viewportRows: number) => void;
  readonly openStatesFor: (bodyKey: string) => Readonly<Record<string, boolean>>;
  readonly viewStateFields: (bodyKey?: string, pageOwner?: Readonly<{ hostId: string; guestId: string }>) => { readonly treeWindows?: readonly ViewTreeWindowRequest[]; readonly treeViewportRows?: number };
  readonly stamp: () => number;
  readonly markCovered: (bodyKeys: readonly string[], stamp: number) => void;
  readonly settled: (bodyKey: string) => void;
  readonly deferResourceContinuations: (bodyKeys: readonly string[]) => () => void;
  readonly reset: () => void;
};

/**
 * 🪟️ The ONE place host-owned tree expansion and scroll windows are held and turned into refreshes.
 *
 * Pure of React and of the shell: state in plain maps, time injected. The three rules the panel bodies
 * depend on, all testable without a DOM:
 * - an OPEN toggle schedules immediately (a chevron must not wait on a debounce),
 * - window reports coalesce on a {@link TREE_WINDOW_REPORT_DEBOUNCE_MS} trailing edge,
 * - at most ONE partial refresh per body is in flight; a body whose state moved while its refresh was
 *   crossing the wasm boundary is re-sent — with the LATEST state, not the superseded one — the moment
 *   {@link TreeWindowSchedulerV1.settled} reports that crossing done.
 *
 * A report that changes nothing schedules nothing: the observer re-measures on every store revision, and
 * a refresh that re-asks for exactly the rows the guest already rendered is an infinite refresh loop.
 */
export function createTreeWindowSchedulerV1(options: TreeWindowSchedulerOptionsV1): TreeWindowSchedulerV1 {
  const debounceMs = options.debounceMs ?? TREE_WINDOW_REPORT_DEBOUNCE_MS;
  const setTimer = options.setTimer ?? ((run: () => void, ms: number) => setTimeout(run, ms) as unknown);
  const clearTimer = options.clearTimer ?? ((handle: unknown) => clearTimeout(handle as ReturnType<typeof setTimeout>));
  const bodies = new Map<string, TreeWindowBodyState>();
  const pending = new Set<string>();
  const versions = new Map<string, number>();
  let version = 0;
  let nextPageGeneration = 0;
  const changed = (bodyKey: string) => { versions.set(bodyKey, ++version); pending.add(bodyKey); };
  const inFlight = new Set<string>();
  const deferredResources = new Set<string>();
  const resourceBodies = new Map<string, string>();
  const inFlightResources = new Map<string, string>();
  const completedResources = new Map<string, string>();
  const resourceLeases = new Map<string, number>();
  const resourceTimers = new Map<string, unknown>();
  let resourceEpoch = 0;
  let resourceScheduled = false;
  const unsendable = new Set<string>();
  let timer: unknown = null;

  const bodyState = (bodyKey: string): TreeWindowBodyState => {
    const existing = bodies.get(bodyKey);
    if (existing) return existing;
    const created: TreeWindowBodyState = { open: new Map(), formPages: new Map(), pageGeneration: 0, windows: new Map(), measured: new Set() };
    bodies.set(bodyKey, created);
    return created;
  };
  const cancelTimer = () => {
    if (timer === null) return;
    clearTimer(timer);
    timer = null;
  };
  const flush = () => {
    cancelTimer();
    for (const bodyKey of [...pending]) {
      if (inFlight.has(bodyKey) || deferredResources.has(bodyKey)) continue;
      pending.delete(bodyKey);
      inFlight.add(bodyKey);
      const resource = resourceBodies.get(bodyKey);
      if (resource !== undefined) { resourceBodies.delete(bodyKey); inFlightResources.set(bodyKey, resource); }
      options.refresh(bodyKey, resource !== undefined);
    }
  };
  const deferResource = (bodyKey: string, resource: string) => {
    deferredResources.add(bodyKey);
    resourceBodies.set(bodyKey, resource);
    if (resourceLeases.has(bodyKey) && completedResources.get(bodyKey) === resource) {
      if (!resourceTimers.has(bodyKey)) resourceTimers.set(bodyKey, setTimer(() => {
        resourceTimers.delete(bodyKey);
        deferredResources.delete(bodyKey);
        flush();
      }, 20_000));
      return;
    }
    const timer = resourceTimers.get(bodyKey);
    if (timer !== undefined) clearTimer(timer);
    resourceTimers.delete(bodyKey);
    if (resourceScheduled) return;
    resourceScheduled = true;
    const epoch = resourceEpoch;
    queueMicrotask(() => {
      if (epoch !== resourceEpoch) return;
      resourceScheduled = false;
      for (const body of deferredResources) if (!resourceTimers.has(body)) deferredResources.delete(body);
      flush();
    });
  };
  const arm = () => {
    if (timer !== null) return;
    timer = setTimer(() => {
      timer = null;
      flush();
    }, debounceMs);
  };

  return {
    setFormPage: (bodyKey, windowId, page) => {
      if (!Number.isInteger(page) || page < 0 || page > 0xffff_ffff || !treeWindowSendableIdentifierV1(bodyKey, windowId, unsendable)) return;
      const state = bodyState(bodyKey);
      if ((state.formPages.get(windowId) ?? 0) === page) return;
      if (bodyKey === `window:${windowId}`) { if (nextPageGeneration >= 0xffff_ffff) return; state.pageGeneration = ++nextPageGeneration; }
      if (page === 0) state.formPages.delete(windowId);
      else state.formPages.set(windowId, page);
      changed(bodyKey);
      if (windowId.startsWith(WINDOW_RESOURCE.prefix)) deferResource(bodyKey, windowId);
      else { const timer = resourceTimers.get(bodyKey); if (timer !== undefined) clearTimer(timer); resourceTimers.delete(bodyKey); deferredResources.delete(bodyKey); flush(); }
    },
    resolveFormPage: (bodyKey, windowId, requested, resolved, generation) => {
      if (bodyKey !== `window:${windowId}` || windowId.startsWith(WINDOW_RESOURCE.prefix) || !Number.isInteger(requested) || !Number.isInteger(resolved) || requested < 0 || requested > 0xffff_ffff || resolved < 0 || resolved >= requested) return false;
      const state = bodies.get(bodyKey);
      if (!state || state.pageGeneration !== generation || nextPageGeneration >= 0xffff_ffff || (state.formPages.get(windowId) ?? 0) !== requested) return false;
      state.pageGeneration = ++nextPageGeneration;
      if (resolved === 0) state.formPages.delete(windowId); else state.formPages.set(windowId, resolved);
      changed(bodyKey);
      const timer = resourceTimers.get(bodyKey); if (timer !== undefined) clearTimer(timer);
      resourceTimers.delete(bodyKey); deferredResources.delete(bodyKey); flush();
      return true;
    },
    setOpen: (bodyKey, nodeKey, open) => {
      const state = bodyState(bodyKey);
      if (state.open.get(nodeKey) === open) return;
      state.open.set(nodeKey, open);
      if (open) {
        state.measured.delete(nodeKey);
        state.windows.delete(nodeKey);
      }
      changed(bodyKey);
      const timer = resourceTimers.get(bodyKey);
      if (timer !== undefined) clearTimer(timer);
      resourceTimers.delete(bodyKey);
      deferredResources.delete(bodyKey);
      flush();
    },
    reportWindows: (bodyKey, requests, rows) => {
      const state = bodyState(bodyKey);
      const next = new Map(requests.map((request) => [request.nodeKey, { offset: Math.max(0, Math.floor(request.offset)), rows: Math.max(0, Math.floor(request.rows)) }] as const));
      const sameWindows = next.size === state.windows.size && [...next].every(([nodeKey, window]) => state.windows.get(nodeKey)?.offset === window.offset && state.windows.get(nodeKey)?.rows === window.rows);
      let openedAny = false;
      for (const nodeKey of next.keys()) {
        state.measured.add(nodeKey);
        if (state.open.has(nodeKey)) continue;
        state.open.set(nodeKey, true);
        openedAny = true;
      }
      const viewportRows = Math.max(0, Math.floor(rows)) || undefined;
      const sameRows = state.viewportRows === viewportRows;
      if (sameWindows && sameRows && !openedAny) return;
      state.windows.clear();
      for (const [nodeKey, window] of next) state.windows.set(nodeKey, window);
      state.viewportRows = viewportRows;
      changed(bodyKey);
      const timer = resourceTimers.get(bodyKey);
      if (timer !== undefined) clearTimer(timer);
      resourceTimers.delete(bodyKey);
      deferredResources.delete(bodyKey);
      arm();
    },
    openStatesFor: (bodyKey) => Object.fromEntries(bodies.get(bodyKey)?.open ?? []),
    viewStateFields: (ownerKey, pageOwner) => {
      const flattened: ViewTreeWindowRequest[] = [];
      const pages: ViewTreeWindowRequest[] = [];
      const selectedKeys = [...bodies.keys()].filter(key => ownerKey === undefined || key === ownerKey).sort();
      const viewportRows = Math.max(0, ...selectedKeys.map(key => bodies.get(key)?.viewportRows ?? 0)) || undefined;
      for (const bodyKey of selectedKeys) {
        const state = bodies.get(bodyKey)!;
        const windowId = bodyKey.startsWith("window:") ? bodyKey.slice("window:".length) : undefined;
        const windowPage = windowId === undefined ? undefined : state.formPages.get(windowId);
        if (windowId !== undefined && state.pageGeneration > 0) {
          if (windowPage !== undefined && pages.length <= 126) {
            pages.push({ bodyKey, nodeKey: pageOwner?.hostId === windowId ? pageOwner.guestId : windowId, offset: windowPage, rows: 1 });
            pages.push({ bodyKey, nodeKey: "framework.board-page-generation.v1", offset: state.pageGeneration, rows: 1 });
          } else if (windowPage === undefined && pages.length < 128) {
            pages.push({ bodyKey, nodeKey: "framework.board-page-generation.v1", offset: state.pageGeneration, rows: 1 });
          }
        }
        for (const [nodeKey, offset] of [...state.formPages].sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0)) {
          if (nodeKey !== windowId) pages.push({ bodyKey, nodeKey, offset, rows: 1 });
        }
        const nodeKeys = [...new Set([...state.open.keys(), ...state.windows.keys()])].sort();
        const sendable = nodeKeys.filter((nodeKey) => !state.formPages.has(nodeKey) && treeWindowSendableIdentifierV1(bodyKey, nodeKey, unsendable));
        const isFresh = (nodeKey: string) => !state.windows.has(nodeKey) && state.open.get(nodeKey) !== false && !state.measured.has(nodeKey);
        const fresh = sendable.filter(isFresh).length;
        const spent = sendable.reduce((carry, nodeKey) => carry + (state.windows.has(nodeKey) ? 1 + state.windows.get(nodeKey)!.rows : 0), 0);
        const freshRows = fresh === 0 ? 0 : Math.max(1, Math.min(state.viewportRows ?? TREE_WINDOW_DEFAULT_ROWS, Math.floor(Math.max(0, TREE_WINDOW_BODY_NODE_BUDGET - spent) / fresh) - 1));
        for (const nodeKey of sendable) {
          const open = state.open.get(nodeKey);
          const window = state.windows.get(nodeKey);
          const rows = window?.rows ?? (isFresh(nodeKey) ? freshRows : 0);
          flattened.push({ bodyKey, nodeKey, ...(open === undefined ? {} : { open }), offset: window?.offset ?? 0, rows });
        }
      }
      const treeWindows = [...pages, ...flattened].slice(0, 128);
      return { ...(treeWindows.length > 0 ? { treeWindows } : {}), ...(viewportRows === undefined ? {} : { treeViewportRows: viewportRows }) };
    },
    stamp: () => version,
    markCovered: (bodyKeys, stamp) => {
      for (const bodyKey of bodyKeys) if ((versions.get(bodyKey) ?? 0) <= stamp && !inFlight.has(bodyKey) && !deferredResources.has(bodyKey)) pending.delete(bodyKey);
    },
    settled: (bodyKey) => {
      inFlight.delete(bodyKey);
      const resource = inFlightResources.get(bodyKey);
      if (resource !== undefined) { inFlightResources.delete(bodyKey); completedResources.set(bodyKey, resource); }
      if (pending.has(bodyKey)) flush();
    },
    deferResourceContinuations: (bodyKeys) => {
      const epoch = resourceEpoch;
      for (const bodyKey of new Set(bodyKeys)) {
        resourceLeases.set(bodyKey, (resourceLeases.get(bodyKey) ?? 0) + 1);
        const resource = resourceBodies.get(bodyKey);
        if (resource !== undefined && pending.has(bodyKey)) deferResource(bodyKey, resource);
      }
      let released = false;
      return () => {
        if (released || epoch !== resourceEpoch) return;
        released = true;
        for (const bodyKey of new Set(bodyKeys)) {
          const count = resourceLeases.get(bodyKey) ?? 0;
          if (count > 1) resourceLeases.set(bodyKey, count - 1);
          else {
            resourceLeases.delete(bodyKey);
            const timer = resourceTimers.get(bodyKey);
            if (timer !== undefined) clearTimer(timer);
            resourceTimers.delete(bodyKey);
            deferredResources.delete(bodyKey);
          }
        }
        flush();
      };
    },
    reset: () => {
      cancelTimer();
      resourceEpoch += 1;
      resourceScheduled = false;
      deferredResources.clear();
      for (const timer of resourceTimers.values()) clearTimer(timer);
      resourceTimers.clear();
      resourceBodies.clear();
      inFlightResources.clear();
      completedResources.clear();
      resourceLeases.clear();
      bodies.clear();
      versions.clear();
      version += 1;
      pending.clear();
      inFlight.clear();
      unsendable.clear();
    },
  };
}

/**
 * 🚧️ Whether one window path may cross the wasm boundary at all, by the SAME law the view context itself is
 * admitted under — `parseResolvedPluginViewState`'s `identifier` (`🛂️manifest/🟦️.ts:977`): non-empty, at most
 * 256 code points, no C0 control character and no DEL. Mirrored rather than imported because this module must
 * not depend on the manifest parser, and pinned by a law that runs the REAL parser over this function's output.
 *
 * 🧯️ The view context is validated as ONE object, so a single unsendable path does not lose that path — it
 * takes the whole crossing down. Measured on the fem3d House lane: every `refreshUi` answered
 * `view context: invalid identifier` and every unrelated `interactionSelect` was refused `dispatch-failed`,
 * because one nested window path carried a control character. Tree-window state is a convenience; it must
 * never be able to break a refresh or an action. So an unsendable path is DROPPED, loudly, once.
 */
function treeWindowSendableIdentifierV1(bodyKey: string, nodeKey: string, reported: Set<string>): boolean {
  if (nodeKey.length > 0 && Array.from(nodeKey).length <= 256 && !/[\u0000-\u001f\u007f]/u.test(nodeKey)) return true;
  const once = `${bodyKey}/${nodeKey}`;
  if (!reported.has(once)) {
    reported.add(once);
    console.error(`[tree-window] unsendable path ${JSON.stringify(nodeKey)} in panel body ${JSON.stringify(bodyKey)} — a window path must be a view-context identifier (1…256 code points, no control characters); this container will not stream`);
  }
  return false;
}

/** 🪟️ What `ShellHost` hands the panel builders — one stable object per shell, so the per-tab memo
 * cache below keys on identity rather than on a closure rebuilt every render. */
export type TreeWindowHostV1 = {
  readonly setFormPage?: (bodyKey: string, windowId: string, page: number) => void;
  readonly resolveFormPage?: (bodyKey: string, windowId: string, requested: number, resolved: number) => boolean;
  readonly openStatesFor: (bodyKey: string) => Readonly<Record<string, boolean>>;
  readonly setOpen: (bodyKey: string, nodeKey: string, open: boolean) => void;
  readonly reportWindows: (bodyKey: string, requests: readonly TreeWindowReportV1[], viewportRows: number) => void;
};

/** 🌿️ Keeps a body's channel stable while reading the current host-owned disclosure map. */
export function createTreeWindowContextV1(bodyKey: string, host: TreeWindowHostV1): TreeWindowContextValue {
  const listeners = new Set<() => void>();
  let revision = 0;
  return {
    bodyKey,
    get openStates() { return host.openStatesFor(bodyKey); },
    subscribe: (listener) => (listeners.add(listener), () => void listeners.delete(listener)),
    revision: () => revision,
    setFormPage: (windowId, page) => host.setFormPage?.(bodyKey, windowId, page),
    resolveFormPage: (windowId, requested, resolved, generation) => host.resolveFormPage?.(bodyKey, windowId, requested, resolved, generation) ?? false,
    setOpen: (nodeKey, open) => {
      host.setOpen(bodyKey, nodeKey, open);
      revision += 1;
      for (const listener of [...listeners]) listener();
    },
    reportWindows: (requests, viewportRows) => host.reportWindows(bodyKey, requests, viewportRows),
  };
}

/** 🪟️ The one line a body's open map is compared on for memo invalidation. */
function treeWindowOpenSignatureV1(openStates: Readonly<Record<string, boolean>>): string {
  return Object.keys(openStates)
    .sort()
    .map((key) => `${key}:${openStates[key] ? 1 : 0}`)
    .join(",");
}

/** 🌲️ One panel tab's already-built {@link TreePanelConfig}, reused by reference until THAT tab's own
 * inputs move.
 *
 * `uiNodeToTreePanelConfig` mints a fresh `UiDocumentStore` and re-snapshots the whole body on every
 * call, and the panel-body `useMemo`s in `ShellHost` list the whole record as a dependency — so one
 * body refreshing re-parsed and remounted EVERY open tab's tree (📓️audit-host-tree-pipeline.md §8).
 * With a windowed tree that is not merely wasteful: a remount throws away the `<Tree>` instance the
 * scroll observer is attached to, on every scroll of a sibling panel. */
export type PanelTreeConfigCacheV1 = Map<string, { readonly source: BuiltNode | UiDocumentStore; readonly onAction: unknown; readonly bodyKey: string; readonly treeWindows: TreeWindowHostV1 | null; readonly openSignature: string; readonly owner?: LocalDocumentOwnerV1 | null; readonly hostAction?: unknown; readonly config: TreePanelConfig }>;

function cachedTreePanelConfigV1(cache: PanelTreeConfigCacheV1 | undefined, tabId: string, node: BuiltNode, bodyKey: string, onAction: (action: ActionDescriptor) => void, treeWindows: TreeWindowHostV1 | null): TreePanelConfig {
  const openSignature = treeWindows ? treeWindowOpenSignatureV1(treeWindows.openStatesFor(bodyKey)) : "";
  const entry = cache?.get(tabId);
  if (entry && entry.source === node && entry.onAction === onAction && entry.bodyKey === bodyKey && entry.treeWindows === treeWindows && entry.openSignature === openSignature) return entry.config;
  const config = uiNodeToTreePanelConfig(node, onAction, bodyKey, treeWindows);
  cache?.set(tabId, { source: node, onAction, bodyKey, treeWindows, openSignature, config });
  return config;
}

/** 🗂️ A tree that hosts a retained body store itself — the shell's own panel body store or an actor's — so a reload or a
 * patch updates the mounted panel in place; the config is rebuilt only when the store, the intent `route` or the
 * tree-window inputs move. */
function cachedStoreTreePanelConfigV1(cache: PanelTreeConfigCacheV1 | undefined, tabId: string, store: UiDocumentStore, bodyKey: string, treeWindows: TreeWindowHostV1 | null, route: unknown, owner: LocalDocumentOwnerV1 | null, hostAction: unknown, build: () => TreePanelConfig): TreePanelConfig {
  const openSignature = treeWindows ? treeWindowOpenSignatureV1(treeWindows.openStatesFor(bodyKey)) : "";
  const entry = cache?.get(tabId);
  if (entry && entry.source === store && entry.onAction === route && entry.owner === owner && entry.hostAction === hostAction && entry.bodyKey === bodyKey && entry.treeWindows === treeWindows && entry.openSignature === openSignature) return entry.config;
  const config = build();
  cache?.set(tabId, { source: store, onAction: route, owner, hostAction, bodyKey, treeWindows, openSignature, config });
  return config;
}

/** 🎭️ Whether a panel gesture of an actor-bound document belongs to the host rather than the actor: `undo` takes the
 * host's undo route (the remote inference history when one is mounted, else the actor), and the explicit check-in
 * (`framework.checkin`) is shell state no actor holds. */
export function panelActionRoutesThroughHostV1(action: ActionDescriptor): boolean {
  return action.action === "undo" || action.action === "redo" || action.controllerId === FRAMEWORK_CHECKIN_CONTROLLER_ID;
}

/** 🗂️ A shell-rendered panel over its body store ({@link cachedStoreTreePanelConfigV1}); a tab whose body has no store yet
 * shows the pending body. */
export function cachedBodyStoreTreePanelConfigV1(cache: PanelTreeConfigCacheV1 | undefined, tabId: string, store: UiDocumentStore | undefined, bodyKey: string, onAction: (action: ActionDescriptor) => void, treeWindows: TreeWindowHostV1 | null, owner: LocalDocumentOwnerV1 | null = null, onIntent?: UiInterpreterContext["onIntent"]): TreePanelConfig {
  if (store === undefined) return cachedTreePanelConfigV1(cache, tabId, pendingPanelUiNodeV1(), bodyKey, onAction, treeWindows);
  return cachedStoreTreePanelConfigV1(cache, tabId, store, bodyKey, treeWindows, onIntent ?? onAction, owner, onAction, () => interpretedTreePanelConfigV1(store, tabId, onAction, onIntent ?? ((intent) => onAction(uiIntentToActionDescriptor(intent))), bodyKey, treeWindows, owner));
}

/** 🎭️ An actor-rendered panel over the actor's retained store ({@link cachedStoreTreePanelConfigV1}). */
export function cachedActorTreePanelConfigV1(cache: PanelTreeConfigCacheV1 | undefined, tabId: string, actorPanels: BrowserActorPanelHostV1, bodyKey: string, treeWindows: TreeWindowHostV1 | null, owner: LocalDocumentOwnerV1 | null = null): TreePanelConfig {
  const store = actorPanels.stores.get(tabId);
  if (store === undefined) return cachedTreePanelConfigV1(cache, tabId, pendingPanelUiNodeV1(), bodyKey, actorPanels.onAction, treeWindows);
  return cachedStoreTreePanelConfigV1(cache, tabId, store, bodyKey, treeWindows, actorPanels.onIntent, owner, actorPanels.onAction, () => interpretedTreePanelConfigV1(store, tabId, actorPanels.onAction, (intent) => {
    const action = uiIntentToActionDescriptor(intent);
    return panelActionRoutesThroughHostV1(action) ? actorPanels.onAction(action) : actorPanels.onIntent(tabId, intent);
  }, bodyKey, treeWindows, owner));
}

/** 🦴 The ONE pending body — `pendingPanelUiNode()` mints a fresh object per call, which would miss
 * {@link cachedTreePanelConfigV1} forever for every tab whose body has not arrived yet. */
let pendingPanelUiNodeSingleton: BuiltNode | null = null;
function pendingPanelUiNodeV1(): BuiltNode {
  pendingPanelUiNodeSingleton ??= pendingPanelUiNode();
  return pendingPanelUiNodeSingleton;
}
//#endregion 🪟️TreeWindows

/** 🌲️ Hosts an authored semantic {@link BuiltNode} in the shell's panel-tree leaf without reviving the removed recursive `UiNode` compatibility model.
 *
 * 🪟️ `bodyKey` is the GUEST's panel body key (`AppPanelTabDefinition.bodyKey`, what `UiDirtyScope`'s
 * `panelBodies` and `ViewModel::tree_windows.body_key` both name) — not the tab id the host caches
 * bodies under. `treeWindows`, when present, is scoped to that body and provided to the interpreted
 * subtree, which is what turns the guest tree's expansion and scroll into host state. */
export function uiNodeToTreePanelConfig(node: BuiltNode, onAction: (action: ActionDescriptor) => void, bodyKey: string, treeWindows?: TreeWindowHostV1 | null): TreePanelConfig {
  const store = new UiDocumentStore(`panel:${node.key}`);
  store.loadSnapshot(builtNodeToSnapshot(`panel:${node.key}`, node));
  return interpretedTreePanelConfigV1(store, node.key, onAction, (intent) => onAction(uiIntentToActionDescriptor(intent)), bodyKey, treeWindows);
}

/** 🎯️ The one layer the inspector's controls act on: `layerId`, or `layerIds` of a single layer; `null` when they name none or several. */
export function inspectorTargetV1(store:Pick<UiDocumentStore,"getState">):string|null {
  const ids=new Set<string>();
  for(const node of store.getState().nodes.values()){
    const activation=rowActivationBinding(node);
    for(const binding of [...(activation?[activation]:[]),...(node.bindings??[])]){
      const args=binding.args;
      if(!args||typeof args!=="object"||Array.isArray(args))continue;
      if("layerId" in args&&typeof args.layerId==="string")ids.add(args.layerId);
      if("layerIds" in args&&Array.isArray(args.layerIds))for(const id of args.layerIds)if(typeof id==="string")ids.add(id);
    }
  }
  return ids.size===1?[...ids][0]!:null;
}

function PanelSelectionBoundary({store,tabId,owner,onAction,onIntent}:{store:UiDocumentStore;tabId:string;owner:LocalDocumentOwnerV1|null;onAction:UiInterpreterContext["onAction"];onIntent:UiInterpreterContext["onIntent"]}) {
  const {i18n}=useTranslation();
  const revision=useSyncExternalStore(store.subscribeRevision,store.getRevisionSnapshot,store.getRevisionSnapshot);
  const isInspector=!!owner&&owner.identity.pluginId==="raster"&&tabId==="framework.panel.inspection";
  const target=isInspector?inspectorTargetV1(store):null;
  const subscribe=useCallback((listener:()=>void)=>owner?subscribeSelectionGuardV1(owner,listener):()=>{},[owner]);
  const snapshot=useCallback(()=>!!owner&&isInspector&&ownerSelectionBlockedV1(owner,store.getRevisionSnapshot(),inspectorTargetV1(store)),[owner,isInspector,store]);
  const blocked=useSyncExternalStore(subscribe,snapshot,snapshot);
  useEffect(()=>{if(owner&&isInspector){observeInspectorRevisionV1(owner,revision,target);acknowledgeInspectorV1(owner,revision,target);}},[owner,isInspector,revision,target]);
  const route=useCallback((intent:UiIntent,windowId?:string)=>{
    if(owner&&isInspector&&ownerSelectionBlockedV1(owner,store.getRevisionSnapshot(),inspectorTargetV1(store)))return;
    let generation:number|null=null;
    if(owner?.active&&owner.identity.pluginId==="raster"&&tabId==="framework.panel.artifact"&&intent.action.name==="interactionSelect") {
      const args=intent.args as {domainId?:unknown}|null,input=intent.input as {merge?:unknown;targets?:unknown}|null;
      if(args?.domainId==="layers"&&input?.merge==="replace"&&typeof input.targets==="string")try {const targets=JSON.parse(input.targets);if(Array.isArray(targets)&&targets.length===1&&targets[0]?.granularity==="layer"&&typeof targets[0]?.id==="string")generation=beginSelectionGuardV1(owner,targets[0].id);}catch{}
    }
    let result:ReturnType<UiInterpreterContext["onIntent"]>;
    try {result=onIntent(intent,windowId);} catch(error) {if(owner&&generation!==null)cancelSelectionGuardV1(owner,generation);throw error;}
    if(owner&&generation!==null&&result instanceof Promise)void result.then(outcome=>{if(outcome&&typeof outcome==="object"&&"kind" in outcome&&(outcome.kind==="refused"||outcome.kind==="superseded"))cancelSelectionGuardV1(owner,generation!);},()=>cancelSelectionGuardV1(owner,generation!));
    return result;
  },[owner,isInspector,store,tabId,onIntent]);
  const locale=i18n.resolvedLanguage?.split("-")[0];
  const pendingText=locale==="de"?"Auswahl wird aktualisiert":locale==="en"?"Updating selection":null;
  return <>{blocked&&pendingText&&<p role="status" aria-live="polite">{pendingText}</p>}<div aria-busy={blocked} inert={blocked}><InterpretedUiNode store={store} localDocumentOwner={owner} onAction={onAction} onIntent={route}/></div></>;
}

/** 🌲️ Hosts one retained panel store full-width in a tree leaf, with its tree-window context — shared by the
 * authored-body path ({@link uiNodeToTreePanelConfig}) and the actor-rendered path ({@link BrowserActorPanelHostV1}). */
function interpretedTreePanelConfigV1(store: UiDocumentStore, boundaryKey: string, onAction: (action: ActionDescriptor) => void, onIntent: UiInterpreterContext["onIntent"], bodyKey: string, treeWindows?: TreeWindowHostV1 | null, owner: LocalDocumentOwnerV1 | null = null): TreePanelConfig {
  const treeWindowContext = treeWindows ? createTreeWindowContextV1(bodyKey, treeWindows) : null;
  return {
    sections: [],
    emptyState: (
      <ShellFaultBoundary boundaryId={`panel-${boundaryKey}`} fallbackLabel={shellLabel("ui.common.renderError")}>
        <div className="min-h-0 min-w-0 w-full flex-1">
          <TreeWindowContext.Provider value={treeWindowContext}>
            <HistoryBodyScopeContext.Provider value={bodyKey === FRAMEWORK_HISTORY_BODY_KEY}><PanelSelectionBoundary store={store} tabId={boundaryKey} owner={owner} onAction={onAction} onIntent={onIntent} /></HistoryBodyScopeContext.Provider>
          </TreeWindowContext.Provider>
        </div>
      </ShellFaultBoundary>
    ),
    className: "min-w-0 w-full",
    sortableSections: false,
  };
}
//#endregion ShellHelpers

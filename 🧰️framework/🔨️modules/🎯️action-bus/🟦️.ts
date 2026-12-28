// #region 🎯️ActionBus
/// <reference types="vitest/importMeta" />
/** 🎯️ `@semio-tech/framework` — utility and tool derivation helpers. */
import type { AppRole } from "../🛂️manifest/🧬️schema/🟦️.ts";
import type { IconName } from "@semio-tech/assets";
import { type UtilityCategory, type UtilityNode } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";
import { type ActionDefinition } from "@semio-tech/framework-manifest/action-types-and-semantics";
import { type ToolDefinition, type ToolRef, CLEAR_SELECTION_ACTION_ID, INTERACTION_HOVER_ACTION_ID, INTERACTION_SELECT_ACTION_ID, SELECT_ALL_ACTION_ID, SET_ACTIVE_TOOL_ACTION_ID, SET_ACTIVE_UTILITY_ACTION_ID, SET_INTERACTION_GRANULARITY_ACTION_ID, SET_SELECTION_MODE_ACTION_ID } from "../🛂️manifest/🔘️definitions-action-ids-and-shell-brand/🟦️.ts";
import { type WindowMeasure } from "@semio-tech/framework-manifest/app-definition-refresh-and-context-menu";

//#region 🧰️ActionUtilities
/** 📕️ A resolved utility ready for the utility bar — the TS twin of Rust `DerivedUtilitySpec` in `ui_wgpu`. */
export type DerivedUtilitySpec = {
  readonly id: string;
  readonly label: string;
  readonly iconId: IconName;
  /** ⌨️ The formatted chord, shown in the tooltip. */
  readonly shortcut?: string;
  readonly group?: string;
  readonly groupLabel?: string;
  readonly category?: UtilityCategory;
};

/**
 * 🧰️ Hand-written twin of Rust `derive_utility_nodes` (`framework/ui/wgpu/rs/lib.rs`): builds the utility bar node tree
 * from resolved utilities + the host-owned active utility id. Each utility becomes a `toggle` whose `pressed`
 * reflects `activeUtilityId === id` and whose `onChange` dispatches `setActiveUtility { utilityId, windowId, expectedGeneration? }`; utilities
 * sharing a `group` collapse into one `collection` placed where the group first appears. A group that ends
 * with exactly one child is hoisted to a top-level toggle (no nested Transform/Transform pair).
 */
export function deriveUtilityNodes(controllerId: string, windowId: string, utilities: readonly DerivedUtilitySpec[], activeUtilityId?: string, expectedGeneration?: number): UtilityNode[] {
  const toggle = (utility: DerivedUtilitySpec): UtilityNode => ({
    id: utility.id,
    kind: "toggle",
    iconId: utility.iconId,
    label: utility.label,
    title: utility.shortcut ? `${utility.label} (${utility.shortcut})` : utility.label,
    pressed: activeUtilityId === utility.id,
    category: utility.category,
    onChange: { controllerId, action: SET_ACTIVE_UTILITY_ACTION_ID, args: { utilityId: utility.id, windowId, ...(expectedGeneration === undefined ? {} : { expectedGeneration }) } },
  });
  const nodes: UtilityNode[] = [];
  const groupIndex = new Map<string, number>();
  const labels = new Map<string, string>();
  for (const { group, groupLabel } of utilities) {
    if (group !== undefined && groupLabel !== undefined && !labels.has(group)) labels.set(group, groupLabel);
  }
  for (const utility of utilities) {
    const node = toggle(utility);
    if (utility.group === undefined) {
      nodes.push(node);
      continue;
    }
    const existing = groupIndex.get(utility.group);
    if (existing !== undefined) {
      const collection = nodes[existing] as Extract<UtilityNode, { kind: "collection" }>;
      (collection.children as UtilityNode[]).push(node);
    } else {
      groupIndex.set(utility.group, nodes.length);
      const groupLabel = labels.get(utility.group) ?? utility.group;
      nodes.push({ id: `group:${utility.group}`, kind: "collection", iconId: utility.iconId, label: groupLabel, title: groupLabel, category: utility.category, children: [node] });
    }
  }
  return nodes.map((node) => (node.kind === "collection" && node.children.length === 1 ? node.children[0]! : node));
}

/**
 * 🪟️ Hand-written twin of Rust `partition_window_measures` (`framework/ui/wgpu/rs/lib.rs`): splits a window's
 * top-level measures into `general` and `utilityOptions`. A top-level `group` tagged with `activeUtilityId`
 * contributes its **children** to `utilityOptions` only when it equals the window's active utility (the
 * tagged wrapper is routing-only and never rendered), and is dropped from both buckets otherwise. Untagged
 * groups and non-group top-level measures stay in `general`, unchanged.
 */
export function partitionWindowMeasures(measures: readonly WindowMeasure[], activeUtilityId?: string): { readonly general: WindowMeasure[]; readonly utilityOptions: WindowMeasure[] } {
  const general: WindowMeasure[] = [];
  const utilityOptions: WindowMeasure[] = [];
  for (const measure of measures) {
    if (measure.kind === "group" && measure.activeUtilityId !== undefined) {
      if (measure.activeUtilityId === activeUtilityId) utilityOptions.push(...measure.children);
      continue;
    }
    general.push(measure);
  }
  return { general, utilityOptions };
}

const INTERACTION_VERB_IDS: ReadonlySet<string> = new Set([INTERACTION_SELECT_ACTION_ID, INTERACTION_HOVER_ACTION_ID, CLEAR_SELECTION_ACTION_ID, SELECT_ALL_ACTION_ID, SET_SELECTION_MODE_ACTION_ID, SET_INTERACTION_GRANULARITY_ACTION_ID]);

/** 🎯️ Whether a window kind has selection: it declares at least one interaction domain. Hand-written twin of Rust `window_kind_has_selection` (`🛂️manifest/🧱️app-surface/🧭️layout-and-action-resolution/🦀️.rs`). */
export function windowKindHasSelection(windowKind: { readonly interactions?: readonly unknown[] }): boolean {
  return (windowKind.interactions?.length ?? 0) > 0;
}

/** 🧲️ An unclaimed app action enters a window's roster only when its interaction domain is available. */
export function windowAcceptsAppAction(windowKind: { readonly interactions?: readonly unknown[] }, id: string): boolean {
  return !INTERACTION_VERB_IDS.has(id) || windowKindHasSelection(windowKind);
}

/**
 * 🕹️ Every action dispatchable in one window kind, in declaration order: the window kind's OWN
 * roster first, then every `AppDefinition.actions` row that no window kind of this app claims for
 * itself. An id declared by ANY window kind is that window's authored declaration and is never
 * re-offered from the app roster. Hand-written twin of Rust `window_kind_actions`
 * (`🛂️manifest/🦀️.rs`); the roster lives on the app because copying it into every window kind made
 * the package descriptor grow as `apps × window kinds × actions`. `app` is a RESOLVED app
 * (`resolveManifestApp`, `🛂️manifest/🧺️action-sets/🟦️.ts`): the action sets of its plugin are already part of its roster.
 * A window kind that declares no `interactions` has no selection ({@link windowKindHasSelection}), so the six framework
 * interaction verbs of the roster are not offered there.
 */
export function resolveWindowActions(
  app: { readonly windowKinds: readonly { readonly actions?: readonly ActionDefinition[] }[]; readonly actions?: readonly ActionDefinition[] },
  windowKind: { readonly actions?: readonly ActionDefinition[]; readonly interactions?: readonly unknown[] },
): ActionDefinition[] {
  const claimed = new Set<string>();
  for (const kind of app.windowKinds ?? []) for (const action of kind.actions ?? []) if (action) claimed.add(action.id);
  const resolved: ActionDefinition[] = [];
  const seen = new Set<string>();
  for (const action of windowKind.actions ?? []) {
    if (action && !seen.has(action.id)) {
      seen.add(action.id);
      resolved.push(action);
    }
  }
  for (const action of app.actions ?? []) {
    if (action && !claimed.has(action.id) && !seen.has(action.id) && windowAcceptsAppAction(windowKind, action.id)) {
      seen.add(action.id);
      resolved.push(action);
    }
  }
  return resolved;
}

/** 🧲️ A viewer omits mutations. Every window's Actions pane excludes a History-kind verb (the framework History rail owns undo, redo, checkpoints, alternatives, history edits and tool runs) and the utility/tool switches. Hand-written twin of Rust `action_is_panel_eligible`; pinned by the host component fixture in `🧪️tests/🧲️pane-eligibility`. */
export function actionIsPanelEligibleV1(action: Pick<ActionDefinition, "id" | "kind">, role?: AppRole): boolean {
  return !(role === "viewer" && action.kind === "mutation") && action.kind !== "history" && action.id !== SET_ACTIVE_UTILITY_ACTION_ID && action.id !== SET_ACTIVE_TOOL_ACTION_ID;
}

/** 🪟️ The rows one window's Actions pane offers: {@link resolveWindowActions} that are in the palette and panel-eligible. Twin of the wgpu pane's `resolve_window_actions(..).filter(in_palette)`. */
export function resolveWindowPaneActionsV1(
  app: Parameters<typeof resolveWindowActions>[0] & { readonly role?: AppRole },
  windowKind: Parameters<typeof resolveWindowActions>[1],
): ActionDefinition[] {
  return resolveWindowActions(app, windowKind).filter((action) => action.inPalette && actionIsPanelEligibleV1(action, app.role));
}

/**
 * 🛠️ Hand-written twin of Rust `resolve_mode_tools`: resolves the active mode's tools in declared
 * order. Unlike `resolveWindowActions`, unresolvable or unreferenced tools have no orphan fallback —
 * tools are opt-in per mode, never automatically shown everywhere.
 */
export function resolveModeTools(
  app: { readonly tools?: readonly ToolDefinition[]; readonly modes: readonly { readonly id: string; readonly tools?: readonly ToolRef[] }[] } | undefined,
  activeModeId: string | undefined,
): ToolDefinition[] {
  const tools = app?.tools ?? [];
  const mode = app?.modes.find((entry) => entry.id === activeModeId);
  if (!mode) return [];
  const resolved: ToolDefinition[] = [];
  const seen = new Set<string>();
  for (const ref of mode.tools ?? []) {
    const tool = tools.find((entry) => entry.id === ref);
    if (tool && !seen.has(tool.id)) {
      seen.add(tool.id);
      resolved.push(tool);
    }
  }
  return resolved;
}
//#endregion 🧰️ActionUtilities
// #endregion 🎯️ActionBus

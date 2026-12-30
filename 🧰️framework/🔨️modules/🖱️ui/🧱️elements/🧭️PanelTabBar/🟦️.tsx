// #region 🧲️Header
// 💻️ framework/ui/elements/📑️PanelTabBar/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import { focusTabByKey } from "../📑️Tabs/navigation.ts";
import { type IconName } from "@semio-tech/assets";
import { type DockSkeleton, type DockTabSkeleton } from "../../🔨️modules/🐳️dock-skeleton/🟦️.ts";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { revealScrollFocus, revealScrollTarget } from "../📜️Scrollable/focus.ts";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { type UiLabel } from "../🎗️UiLabel/🟦️.tsx";
import { Icon, type ControlIcon, renderControlIcon } from "../🔣️Icons/🟦️.tsx";
import { DragHandle } from "../🧱️DragHandle/🟦️.tsx";
import { Ribbon, type RibbonRow } from "../🎀️Ribbon/🟦️.tsx";
import { sharedBorderlessBoxProps, useSharedBorderFrameRef } from "../🗂️WindowChrome/shared-border.ts";
import { type FlowBlock, FlowProvider, useFlow } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { useLabel, useControlInlineText } from "../🏷️Label/🟦️.tsx";
import { useLevel, useSurfaceActive } from "../🌈️Surface/🟦️.tsx";
import { interactiveActiveFillClass } from "../../🔨️modules/🖱️interaction-presentation/🟦️.ts";
import { ChromeControlHint } from "../💡️ChromeControlHint/🟦️.tsx";
import { useNativeDragArm, useUiDriverDragSurface } from "../🚗️UiDriver/🟦️.tsx";
import { chromeControlTabItemClass, modeDockTabClassName } from "../../🔨️modules/🎛️chrome-control-presentation/🟦️.ts";
import { type UiStatus } from "@semio-tech/ui-styling";
import { type TreePanelSource } from "../🖼️Panel/🌲️tree-source/🟦️.ts";
import { usePanelDragOwner, usePanelDockContext, PANEL_TREE_UNIT_MIME, endPanelTreeUnitDrag, readActivePanelTreeUnitDrag, usePanelTreeUnitDragActive, type PanelDockContextValue } from "../../🔨️modules/🧲️panel-dock/🟦️.tsx";
import { type Anchor, anchorHorizontal, flowFromAnchor, ANCHORS } from "../../🔨️modules/⚓️panel-anchor/🟦️.ts";
import { type DropPlaceState, dragSourceAttributes, dropPlaceAttributes, insertSlot, useNativeDropOver } from "../../🔨️modules/🫳️pointer-drag/🟦️.tsx";
import { panelTabIconSlotClass, panelTabLabelClass, panelTabButtonClass, panelTabBarClass, panelTabBarScrollRowClass, panelTabBarEdge, panelTabButtonDividerClass, panelWindowInactiveTabClass, modeDockInactiveTabBeforeGapClass, modeDockInactiveTabClass, modeDockActiveTabClass, modeDockActiveTabFillClass, modeDockTabLabelClassName, panelAnchorTabBarClass, mobilePanelTabBarClass, mobilePanelTabButtonClass, panelAnchorTabButtonClass, panelWrappedTabBarClass, panelWrappedTabRowClass, panelWrappedTabButtonClass } from "../../🔨️modules/🎨️chrome-class-names/🟦️.ts";
// #endregion 🔌️Adapters

// #region 📑️PanelTabBar
export type PanelTabBarVariant = "panel" | "mobile" | "chrome";

/** 🧭️ Validates a path's segments against a node tree, truncating at the first segment that no longer exists at its level — no first-sibling substitution, no auto-descend (progressive reveal owns how deep a path goes). `[]` is a valid result. */
export function reconcileActivePath<T extends { readonly id: string }>(nodes: readonly T[], path: readonly string[], childrenOf: (node: T) => readonly T[] | undefined): string[] {
  let current = nodes;
  const reconciled: string[] = [];
  for (const id of path) {
    const node = current.find((candidate) => candidate.id === id);
    if (!node) break;
    reconciled.push(id);
    current = childrenOf(node) ?? [];
  }
  return reconciled;
}

/** ⚓️ Eight anchors a panel or pane can grow from: the display's four corners, plus the four edge middles (top/bottom/left/right) — no center anchor, since floating chrome must never fully occlude the canvas. */
export interface PanelTreeUnit {
  readonly id: string;
  readonly tree: TreePanelSource;
  readonly label?: UiLabel;
  readonly icon?: React.ComponentType<{ size?: number }>;
  readonly order?: number;
}

/** 🍃️ Leaf tab — its `trees` are the panel-body units shown when active, each rendered as its own section. */
export interface PanelTabLeaf {
  readonly kind: "leaf";
  readonly id: string;
  readonly icon: React.ComponentType<{ size?: number }>;
  /** 🏷️ Mandatory tab label shown after the icon. */
  readonly name: string;
  readonly order?: number;
  /** 🌲️ Tree units for this tab — draggable between leaf tabs, rendered as sections. */
  readonly trees: readonly PanelTreeUnit[];
}

/** 🍁️ Builds a {@link PanelTabLeaf} with exactly one tree, wrapped as a single {@link PanelTreeUnit} (unit id: `` `${id}.tree` ``). */
export function singleTreeLeaf(leaf: { readonly id: string; readonly icon: React.ComponentType<{ size?: number }>; readonly name: string; readonly order?: number; readonly tree: TreePanelSource }): PanelTabLeaf {
  return { kind: "leaf", id: leaf.id, icon: leaf.icon, name: leaf.name, order: leaf.order, trees: [{ id: `${leaf.id}.tree`, tree: leaf.tree }] };
}

/** 🌿️ Branch tab — its `children` render as the row below this one when active. */
export interface PanelTabBranch {
  readonly kind: "branch";
  readonly id: string;
  readonly icon: React.ComponentType<{ size?: number }>;
  readonly name: string;
  readonly order?: number;
  readonly children: readonly PanelTabNode[];
}

/** 🌴️ One node in the arbitrarily nestable panel tab tree. */
export type PanelTabNode = PanelTabLeaf | PanelTabBranch;

/** 🌳️ `childrenOf` for {@link reconcileActivePath} over a {@link PanelTabNode} tree. */
export function panelTabChildren(node: PanelTabNode): readonly PanelTabNode[] | undefined {
  return node.kind === "branch" ? node.children : undefined;
}

/** 🔍️ Walks a path from the root, returning the node at its end (or undefined if the path doesn't resolve). */
export function findPanelTabNode(tabs: readonly PanelTabNode[], path: readonly string[]): PanelTabNode | undefined {
  let nodes = tabs;
  let found: PanelTabNode | undefined;
  for (const id of path) {
    found = nodes.find((node) => node.id === id);
    if (!found) return undefined;
    nodes = panelTabChildren(found) ?? [];
  }
  return found;
}

function tabOrder(left: PanelTabNode, right: PanelTabNode): number {
  return (left.order ?? 0) - (right.order ?? 0);
}

function firstPanelTab(tabs: readonly PanelTabNode[]) {
  return tabs.reduce<PanelTabNode | undefined>((first, tab) => !first || tabOrder(tab, first) < 0 ? tab : first, undefined);
}

/** 📱️ `path` carried down to a leaf: at each level the tab `memory` names for the branch, else the first. */
export function openPanelTabLeafPath(tabs: readonly PanelTabNode[], path: readonly string[], memory: Readonly<Record<string, string>>): string[] {
  const open = reconcileActivePath(tabs, path, panelTabChildren);
  for (;;) {
    const children = open.length === 0 ? tabs : panelTabChildren(findPanelTabNode(tabs, open)!);
    const next = children?.find((node) => node.id === memory[open[open.length - 1] ?? ""]) ?? (children && firstPanelTab(children));
    if (!next) return open;
    open.push(next.id);
  }
}

/** 🛤️ Depth-first path from the root to the tab with `id`, or undefined if absent. */
export function findPanelTabPath(tabs: readonly PanelTabNode[], id: string): string[] | undefined {
  for (const node of tabs) {
    if (node.id === id) return [node.id];
    if (node.kind === "branch") {
      const childPath = findPanelTabPath(node.children, id);
      if (childPath) return [node.id, ...childPath];
    }
  }
  return undefined;
}

/** 🌱️ A node's own id plus every descendant's id — the memory entries a collapsed/reset branch must forget. */
function panelTabSubtreeIds(node: PanelTabNode): string[] {
  const children = panelTabChildren(node);
  return children ? [node.id, ...children.flatMap(panelTabSubtreeIds)] : [node.id];
}

/** 📋️ Result of interpreting one raw tab press: the next active path, the next per-branch drill-down memory, and whether the press should fold the hosting panel instead. */
export interface PanelTabSelectionResult {
  readonly path: readonly string[];
  readonly memory: Readonly<Record<string, string>>;
  readonly fold: boolean;
}

/**
 * ⏳️ Interprets a raw tab press for progressive reveal (see {@link PanelTabBar}): re-pressing the already-active
 * segment collapses it; a root re-press always folds the panel without changing its path or remembered state; a fresh pick adopts
 * the pressed path and extends it down to a leaf — each branch resumes its remembered child, else its first, pruning stale
 * memory entries — recording a fresh hop for every step of the resulting path, so highlight and body appear together.
 **/
export function progressPanelTabSelection(tabs: readonly PanelTabNode[], currentPath: readonly string[], selectedPath: readonly string[], memory: Readonly<Record<string, string>>): PanelTabSelectionResult {
  const validatedSelected = reconcileActivePath(tabs, selectedPath, panelTabChildren);
  const d = validatedSelected.length - 1;
  if (d < 0) return { path: currentPath, memory, fold: false };
  const pressed = validatedSelected[d];
  if(pressed===undefined)return{path:currentPath,memory,fold:false};

  const clearSubtreeMemory = (node: PanelTabNode | undefined, fallbackId: string): Readonly<Record<string, string>> => {
    const clearedIds = new Set(node ? panelTabSubtreeIds(node) : [fallbackId]);
    return Object.fromEntries(Object.entries(memory).filter(([key]) => !clearedIds.has(key)));
  };

  if (currentPath[d] === pressed) {
    if (d === 0) {
      return { path: currentPath, memory, fold: true };
    }
    return { path: currentPath.slice(0, d), memory: clearSubtreeMemory(findPanelTabNode(tabs, validatedSelected), pressed), fold: false };
  }

  let path: readonly string[] = validatedSelected;
  let nextMemory: Record<string, string> = { ...memory };
  let tailNode = findPanelTabNode(tabs, path);
  while (tailNode && tailNode.kind === "branch") {
    const remembered = nextMemory[tailNode.id];
    let child = tailNode.children.find((candidate) => candidate.id === remembered);
    if (remembered && !child) {
      const { [tailNode.id]: _stale, ...rest } = nextMemory;
      nextMemory = rest;
    }
    child ??= firstPanelTab(tailNode.children);
    if (!child) break;
    path = [...path, child.id];
    tailNode = child;
  }
  for (let i = 0; i < path.length - 1; i++){const parent=path[i],child=path[i+1];if(parent!==undefined&&child!==undefined)nextMemory[parent]=child;}
  return { path, memory: nextMemory, fold: false };
}

/** 🟢️ Controlled/uncontrolled selection state shared by every {@link PanelTabBar} host ({@link Panel}, {@link PanelChromeTabBar}, and Layout's private mobile panel). */
export interface PanelTabSelectionOptions {
  readonly tabs: readonly PanelTabNode[];
  readonly visible: boolean;
  /** 🎛️ Fired when a tab press opens or folds the hosting surface (see {@link usePanelTabSelection}). */
  readonly onVisibleChange?: (visible: boolean) => void;
  readonly activeTabPath?: readonly string[];
  readonly onActiveTabPathChange?: (path: readonly string[]) => void;
  /** 🐘️ Per-branch drill-down memory (see {@link progressPanelTabSelection}) — which child was last active under each branch, so returning to it restores the drill-down. */
  readonly pathMemory?: Readonly<Record<string, string>>;
  readonly onPathMemoryChange?: (memory: Readonly<Record<string, string>>) => void;
  readonly openToLeaf?: boolean;
  /** 🛠️ Extra drill-down applied only when a closed host opens — Tool category lands on Fill in one press. */
  readonly drillOnOpen?: (path: readonly string[], memory: Readonly<Record<string, string>>) => readonly string[];
}

/**
 * 🔓️ Shared fold/open/drill-down state machine for every {@link PanelTabBar} host: resolves the active path
 * against `tabs`, and interprets a raw tab press via {@link progressPanelTabSelection} — opening a closed host
 * on first press from an empty current path so remembered drill-down (Fill under Tool) lands in that same
 * press, folding it on an active-root re-press while already open, and otherwise advancing the path/memory
 * (controlled when the matching value is supplied, else internal state). One instance of this state must
 * back a single anchor's tabs, however many hosts (panel chrome, navbar/footer chrome bar, mobile) render it
 * — hosting is presentation-only.
 **/
export function usePanelTabSelection({ tabs, visible, onVisibleChange, activeTabPath, onActiveTabPathChange, pathMemory, onPathMemoryChange, drillOnOpen, openToLeaf }: PanelTabSelectionOptions): {
  readonly resolvedPath: readonly string[];
  readonly memory: Readonly<Record<string, string>>;
  readonly handlePathChange: (raw: readonly string[]) => void;
} {
  const [internalActivePath, setInternalActivePath] = reactHostPort.useState<readonly string[]>(() => reconcileActivePath(tabs, [], panelTabChildren));
  const [internalMemory, setInternalMemory] = reactHostPort.useState<Readonly<Record<string, string>>>({});
  const memory = pathMemory ?? internalMemory;
  const [collapsed, setCollapsed] = reactHostPort.useState<readonly string[] | null>(null);
  const requested = activeTabPath ?? internalActivePath;
  const resolvedPath = reactHostPort.useMemo(() => {
    const folded = collapsed && collapsed.length === requested.length && collapsed.every((id, i) => requested[i] === id);
    return openToLeaf && !folded ? openPanelTabLeafPath(tabs, requested, memory) : reconcileActivePath(tabs, requested, panelTabChildren);
  }, [tabs, requested, memory, openToLeaf, collapsed]);

  const applyPath = (path: readonly string[], nextMemory: Readonly<Record<string, string>>) => {
    if (openToLeaf) setCollapsed(findPanelTabNode(tabs, path)?.kind === "branch" ? path : null);
    if (activeTabPath === undefined) setInternalActivePath(path);
    if (pathMemory === undefined) setInternalMemory(nextMemory);
    onActiveTabPathChange?.(path);
    onPathMemoryChange?.(nextMemory);
  };

  const handlePathChange = (raw: readonly string[]) => {
    if (!visible) {
      onVisibleChange?.(true);
      const kept = raw[raw.length - 1] === resolvedPath[raw.length - 1] && findPanelTabNode(tabs, resolvedPath)?.kind === "leaf";
      if (kept) return;
      const opened = progressPanelTabSelection(tabs, [], raw, memory);
      applyPath(drillOnOpen ? drillOnOpen(opened.path, opened.memory) : opened.path, opened.memory);
      return;
    }
    const result = progressPanelTabSelection(tabs, resolvedPath, raw, memory);
    if (visible && result.fold) {
      onVisibleChange?.(false);
      return;
    }
    applyPath(result.path, result.memory);
  };

  return { resolvedPath, memory, handlePathChange };
}

/** 🗄️ Full arrangement of tabs across all eight anchors — the pure, draggable dock model. */
export interface PanelDock {
  readonly anchors: Record<Anchor, readonly PanelTabNode[]>;
}

function panelTabNodeToSkeleton(node: PanelTabNode): DockTabSkeleton {
  if (node.kind === "branch") return { id: node.id, children: node.children.map(panelTabNodeToSkeleton) };
  return node.trees.length > 0 ? { id: node.id, trees: node.trees.map((unit) => unit.id) } : { id: node.id };
}

/** 🦴️ Reduces a full {@link PanelDock} to the id-only {@link DockSkeleton} persisted across sessions. */
export function dockSkeletonOf(dock: PanelDock): DockSkeleton {
  const anchors = {} as Record<Anchor, readonly DockTabSkeleton[]>;
  for (const anchor of ANCHORS) anchors[anchor] = dock.anchors[anchor].map(panelTabNodeToSkeleton);
  return { version: 3, anchors };
}

function dockTabSkeletonsEqual(a: DockTabSkeleton, b: DockTabSkeleton): boolean {
  if (a.id !== b.id) return false;
  const aChildren = a.children ?? [];
  const bChildren = b.children ?? [];
  if (aChildren.length !== bChildren.length || !aChildren.every((child, index) => dockTabSkeletonsEqual(child, bChildren[index]!))) return false;
  const aTrees = a.trees ?? [];
  const bTrees = b.trees ?? [];
  return aTrees.length === bTrees.length && aTrees.every((id, index) => id === bTrees[index]);
}

/** ⚖️ Structural equality between two {@link DockSkeleton} values — used to decide whether an arrangement equals its computed default and therefore needs no persistence. */
export function dockSkeletonsEqual(a: DockSkeleton | null, b: DockSkeleton | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return ANCHORS.every((anchor) => {
    const aTabs = a.anchors[anchor] ?? [];
    const bTabs = b.anchors[anchor] ?? [];
    return aTabs.length === bTabs.length && aTabs.every((tab, index) => dockTabSkeletonsEqual(tab, bTabs[index]!));
  });
}

/** 📇️ Every node/unit in a default {@link PanelDock}, indexed by id, for identity-preserving reconciliation. */
function indexPanelDockById(dock: PanelDock): { readonly nodes: Map<string, PanelTabNode>; readonly units: Map<string, PanelTreeUnit> } {
  const nodes = new Map<string, PanelTabNode>();
  const units = new Map<string, PanelTreeUnit>();
  const visit = (node: PanelTabNode) => {
    nodes.set(node.id, node);
    if (node.kind === "branch") node.children.forEach(visit);
    else node.trees.forEach((unit) => units.set(unit.id, unit));
  };
  for (const anchor of ANCHORS) dock.anchors[anchor].forEach(visit);
  return { nodes, units };
}

/**
 * 🧩️ Rearranges (never reconstructs) `defaultDock`'s nodes/units to match a persisted {@link DockSkeleton} diff:
 * ids the default no longer declares are dropped, a tab whose kind no longer matches its default shape falls back
 * to the default's own shape, and any default tab/unit the skeleton doesn't mention is appended at its default
 * location. Subtrees untouched by the skeleton keep their exact default object identity.
 **/
/** 📌️ Collects every tab id and tree-unit id the skeleton explicitly mentions (across all anchors), gated by whether the corresponding default node's own kind agrees — a mismatched entry's `children`/`trees` are never recursed into. */
function collectDockSkeletonMentions(entries: readonly DockTabSkeleton[], nodes: ReadonlyMap<string, PanelTabNode>, tabIds: Set<string>, unitIds: Set<string>): void {
  for (const entry of entries) {
    tabIds.add(entry.id);
    const defaultNode = nodes.get(entry.id);
    if (defaultNode?.kind === "branch" && entry.children) collectDockSkeletonMentions(entry.children, nodes, tabIds, unitIds);
    if (defaultNode?.kind === "leaf" && entry.trees) entry.trees.forEach((id) => unitIds.add(id));
  }
}

/** 💾️ True if `node` itself, or any node in its default subtree, is explicitly mentioned somewhere in the persisted skeleton — distinguishes "this whole branch was deliberately emptied out by a move" (some descendant reappears elsewhere) from "this branch is simply missing from a stale skeleton" (nothing under it is mentioned anywhere, safe to re-seed from defaults). */
function defaultSubtreeMentioned(node: PanelTabNode, mentionedTabIds: ReadonlySet<string>): boolean {
  if (mentionedTabIds.has(node.id)) return true;
  return node.kind === "branch" && node.children.some((child) => defaultSubtreeMentioned(child, mentionedTabIds));
}

export function applyDockSkeleton(defaultDock: PanelDock, skeleton: DockSkeleton | null): PanelDock {
  if (!skeleton) return defaultDock;
  const { nodes, units } = indexPanelDockById(defaultDock);
  const mentionedTabIds = new Set<string>();
  const mentionedUnitIds = new Set<string>();
  for (const anchor of ANCHORS) collectDockSkeletonMentions(skeleton.anchors[anchor] ?? [], nodes, mentionedTabIds, mentionedUnitIds);
  const resolvedTabIds = new Set<string>();

  const resolveNode = (entry: DockTabSkeleton): PanelTabNode | null => {
    const defaultNode = nodes.get(entry.id);
    if (!defaultNode || resolvedTabIds.has(entry.id)) return null;
    resolvedTabIds.add(entry.id);
    if (defaultNode.kind === "branch") {
      if (!entry.children) return defaultNode;
      const explicit = entry.children.map(resolveNode).filter((node): node is PanelTabNode => node !== null);
      const appended = defaultNode.children.filter((child) => !defaultSubtreeMentioned(child, mentionedTabIds));
      appended.forEach((child) => resolvedTabIds.add(child.id));
      const merged = [...explicit, ...appended];
      const unchanged = merged.length === defaultNode.children.length && merged.every((child, index) => child === defaultNode.children[index]);
      return unchanged ? defaultNode : { ...defaultNode, children: merged };
    }
    if (!entry.trees) return defaultNode;
    const explicitUnits = entry.trees.map((id) => units.get(id)).filter((unit): unit is PanelTreeUnit => unit !== undefined);
    const appendedUnits = defaultNode.trees.filter((unit) => !mentionedUnitIds.has(unit.id));
    const mergedUnits = [...explicitUnits, ...appendedUnits];
    const unchanged = mergedUnits.length === defaultNode.trees.length && mergedUnits.every((unit, index) => unit === defaultNode.trees[index]);
    return unchanged ? defaultNode : { ...defaultNode, trees: mergedUnits };
  };

  const anchors = {} as Record<Anchor, readonly PanelTabNode[]>;
  for (const anchor of ANCHORS) {
    const explicit = (skeleton.anchors[anchor] ?? []).map(resolveNode).filter((node): node is PanelTabNode => node !== null);
    const defaultTabs = defaultDock.anchors[anchor];
    const appended = defaultTabs.filter((tab) => !defaultSubtreeMentioned(tab, mentionedTabIds));
    appended.forEach((tab) => resolvedTabIds.add(tab.id));
    const merged = [...explicit, ...appended];
    const unchanged = merged.length === defaultTabs.length && merged.every((tab, index) => tab === defaultTabs[index]);
    anchors[anchor] = unchanged ? defaultTabs : merged;
  }
  return { anchors };
}

/**
 * ↔️ The place a dragged tab is inserted at, shown as a rectangle inside the row over half of the tab that follows it
 * (at the end over the second half of the last one) — nothing is inserted between the tabs, so nothing moves.
 * @see ../../🔨️modules/🫳️pointer-drag/places.ts `insertSlot`
 */
const PanelTabInsertSlot: React.FC<{ readonly index: number; readonly excluded: ReadonlySet<string> | null }> = ({ index, excluded }) => {
  const self = reactHostPort.useRef<HTMLDivElement>(null);
  const [slot, setSlot] = reactHostPort.useState<{ readonly left: number; readonly top: number; readonly width: number; readonly height: number } | null>(null);
  reactHostPort.useLayoutEffect(() => {
    const row = self.current?.parentElement;
    if (!row) return;
    const bounds = row.getBoundingClientRect();
    const items = [...row.querySelectorAll<HTMLElement>("[data-tab-id]")]
      .filter((button) => !excluded?.has(button.dataset.tabId ?? "") && button.closest("[data-slot$='-tabs']") === row)
      .map((button) => {
        const rect = button.getBoundingClientRect();
        return { left: rect.left - bounds.left + row.scrollLeft, top: rect.top - bounds.top, right: rect.right - bounds.left + row.scrollLeft, bottom: rect.bottom - bounds.top };
      });
    const line = items[Math.min(Math.max(0, index), items.length - 1)] ?? { top: 0, bottom: bounds.height };
    const found = insertSlot({ left: 0, top: line.top, right: Math.max(bounds.width, row.scrollWidth), bottom: line.bottom }, items, index);
    setSlot({ left: found.left, top: found.top, width: found.right - found.left, height: found.bottom - found.top });
  }, [index, excluded]);
  return <div ref={self} data-slot="panel-tab-insert-preview" aria-hidden="true" {...dropPlaceAttributes("active")} className="pointer-events-none absolute" style={slot ? { left: slot.left, top: slot.top, width: slot.width, height: slot.height } : { display: "none" }} />;
};

/**
 * 📑️ One tab button; a child component (not inlined in {@link PanelTabRow}'s `.map`) so it can call
 * driver-aware hooks per tab.
 *
 * ♿️ Which tab is open was carried by `data-active`/`data-state` alone — styling hooks a screen reader
 * cannot read — so every tab in a bar announced identically and the open one was indistinguishable from the
 * rest. It is a toggle (pressing the open tab folds it), so `aria-pressed` reflects which content is open independently of the active colour.
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/button/#keyboardinteraction
 */
const PanelTabButton: React.FC<{
  readonly tab: PanelTabNode;
  readonly variant: PanelTabBarVariant;
  readonly buttonClass: string;
  readonly tabSlot: string;
  readonly isActive: boolean;
  readonly showActiveColor: boolean;
  readonly stackIndex: number;
  readonly stackSize: number;
  readonly isDragSource: boolean;
  readonly isChildDropTarget: boolean;
  readonly isNestReady: boolean;
  readonly isUnitDropReady: boolean;
  readonly anchor?: Anchor;
  readonly dock: PanelDockContextValue | null;
  readonly onSelect: (tabId: string) => void;
  readonly compactLabels: boolean;
  readonly groupTabIndex?: 0 | -1;
  readonly wrap: boolean;
}> = ({ tab, variant, buttonClass, tabSlot, isActive, showActiveColor, stackIndex, stackSize, isDragSource, isChildDropTarget, isNestReady, isUnitDropReady, anchor, dock, onSelect, compactLabels, groupTabIndex, wrap }) => {
  const Icon = tab.icon;
  const inlineText = useControlInlineText(tab.id, tab.name);
  const surfaceDrag = useUiDriverDragSurface();
  const level = useLevel();
  const draggable = Boolean(anchor && dock);
  const dragged = reactHostPort.useRef(false);
  reactHostPort.useLayoutEffect(() => {
    if (isDragSource) dragged.current = true;
  }, [isDragSource]);
  const dragOwner = usePanelDragOwner();
  const unitOver = useNativeDropOver();
  const placeState: DropPlaceState | undefined = isChildDropTarget ? "active" : isNestReady ? "available" : isUnitDropReady ? (unitOver.over ? "active" : "available") : undefined;
  const windowTabChrome = variant === "panel" || variant === "chrome";
  const inactiveTabChromeClass = windowTabChrome ? panelWindowInactiveTabClass : stackIndex === stackSize - 1 ? modeDockInactiveTabBeforeGapClass : modeDockInactiveTabClass;
  return (
    <ChromeControlHint id={tab.id} text={tab.name}>
      <button
        type="button"
        data-slot={`${tabSlot}-tab-button`}
        data-shared-border-cell=""
        data-hover-scope
        data-tab-id={tab.id}
        data-tab-kind={tab.kind}
        style={wrap ? undefined : { maxInlineSize: TAB_MAX_INLINE_SIZE }}
        {...dragSourceAttributes(isDragSource)}
        {...dropPlaceAttributes(placeState)}
        data-shared-border-state={isChildDropTarget ? "active" : undefined}
        id={tab.id}
        data-level={level}
        data-active={isActive ? "true" : undefined}
        data-state={isActive && showActiveColor ? "on" : undefined}
        {...(groupTabIndex !== undefined ? { role: "tab", "aria-selected": isActive, tabIndex: groupTabIndex } : { "aria-pressed": isActive })}
        onKeyDown={groupTabIndex === undefined ? undefined : event => {
          const next = focusTabByKey(event, "horizontal", "ltr");
          if (next?.dataset.tabId !== undefined && next.getAttribute("aria-selected") !== "true") onSelect(next.dataset.tabId);
        }}
        onClick={(event) => {
          const released = dragged.current && event.detail > 0;
          dragged.current = false;
          if (!released) onSelect(tab.id);
        }}
        onPointerDownCapture={() => {
          dragged.current = false;
        }}
        onPointerDown={draggable && surfaceDrag ? (event) => dock!.startTabDrag(anchor!, tab.id, tab.name, event) : undefined}
        onDragEnter={anchor && dock && tab.kind === "leaf" ? unitOver.bind.onDragEnter : undefined}
        onDragLeave={anchor && dock && tab.kind === "leaf" ? unitOver.bind.onDragLeave : undefined}
        onDragOver={
          anchor && dock && tab.kind === "leaf"
            ? (event) => {
                if (dragOwner && readActivePanelTreeUnitDrag(dragOwner) && event.dataTransfer.types.includes(PANEL_TREE_UNIT_MIME)) event.preventDefault();
              }
            : undefined
        }
        onDrop={
          anchor && dock && tab.kind === "leaf"
            ? (event) => {
                unitOver.reset();
                if (!event.dataTransfer.types.includes(PANEL_TREE_UNIT_MIME)) return;
                if (!dragOwner) return;
                const session = readActivePanelTreeUnitDrag(dragOwner);
                if (!session || event.dataTransfer.getData(PANEL_TREE_UNIT_MIME) !== session.unitId) return;
                event.preventDefault();
                endPanelTreeUnitDrag(dragOwner);
                dock.onTreeUnitDockDrop({ unitId: session.unitId, fromTabId: session.tabId, target: { anchor, tabId: tab.id, index: Number.MAX_SAFE_INTEGER } });
              }
            : undefined
        }
        className={cn(
          windowTabChrome ? modeDockTabClassName : buttonClass,
          windowTabChrome && !wrap && "h-full",
          windowTabChrome && !isActive && inactiveTabChromeClass,
          windowTabChrome && isActive && showActiveColor && modeDockActiveTabClass,
          !windowTabChrome && isActive && showActiveColor && modeDockActiveTabFillClass,
          windowTabChrome && panelTabButtonDividerClass,
          wrap && panelWrappedTabButtonClass,
        )}
      >
        {windowTabChrome ? (
          <div className={modeDockTabLabelClassName}>
            <span className={panelTabIconSlotClass}><Icon size={12} /></span>
            {inlineText !== undefined ? (
              <span data-slot="inline-label" className={compactLabels ? "sr-only" : "truncate"}>
                {inlineText}
              </span>
            ) : null}
          </div>
        ) : (
          <>
            <span className={panelTabIconSlotClass}>
              <Icon size={12} />
            </span>
            {inlineText !== undefined ? (
              <span data-slot="inline-label" className={compactLabels ? "sr-only" : panelTabLabelClass}>
                {inlineText}
              </span>
            ) : null}
          </>
        )}
        {draggable && !surfaceDrag ? <DragHandle labelId="ui.tree.drag.sort" subject={tab.name} onPointerDown={(event) => dock!.startTabDrag(anchor!, tab.id, tab.name, event)} emphasized={(isActive && showActiveColor) || placeState !== undefined} /> : null}
      </button>
    </ChromeControlHint>
  );
};

/** ⚙️ Props for {@link PanelTabRow}. */
interface PanelTabRowProps {
  readonly variant: PanelTabBarVariant;
  /** 🧲️ Present only for {@link Panel} rows — enables drag-and-drop wiring via {@link usePanelDockContext}. */
  readonly anchor?: Anchor;
  readonly parentPath?: readonly string[];
  readonly tabs: readonly PanelTabNode[];
  readonly activeId?: string;
  readonly onSelect: (tabId: string) => void;
  /** 🪟 Whether the panel shows its selected content. */
  readonly panelOpen?: boolean;
  /** 🎨 Paint the active fill without changing selection or the shared edge. */
  readonly showActiveColor?: boolean;
  /** 🎀️ Stacking direction from {@link PanelTabBar} — flips the row's divider to the content-facing side for `"panel"` variant. */
  readonly direction?: "up" | "down";
  /** 📏️ Extends a body-hosted tab line across the panel instead of sizing it like a glass chip overlaid on the frame. */
  readonly fullWidth?: boolean;
  /** 🗜️ Icon-only chips whose names stay the buttons' accessible names — see {@link PanelTabBarProps.compactLabels}. */
  readonly compactLabels?: boolean;
  /** 🪜️ See {@link PanelTabBarProps.wrap}. */
  readonly wrap?: boolean;
  /** 🏷️ Name of the open parent tab — present only for nested rows, which are exposed as a labelled `tablist` of `tab`s so their names stay distinct from same-named root toggles. */
  readonly parentName?: string;
}

/** ↔️ Room an overflow arrow takes at an edge of a tab row: the fade ends there and a focused tab scrolls clear of it. */
const TAB_ARROW_ROOM = "var(--tab-arrow-room, 2rem)";

/** 📏️ A tab is at most 12rem and leaves room for both arrows within the nearest size container, else the viewport. A percentage would resolve against the hint that shrink-wraps the tab and collapse its label. */
const TAB_MAX_INLINE_SIZE = `max(2.75rem, min(12rem, calc(100cqi - 2 * ${TAB_ARROW_ROOM})))`;

/** ↔️ Whether a horizontally scrolling tab row hides tabs before or after what it shows, and the one step its arrows move. When the focused arrow is about to go, focus moves to the tab at that edge. */
function useTabRowOverflow(rowRef: React.RefObject<HTMLDivElement | null>, contentKey: string, wrap: boolean) {
  const [hidden, setHidden] = reactHostPort.useState({ back: false, forward: false });
  const arrows = reactHostPort.useRef<{ back: HTMLButtonElement | null; forward: HTMLButtonElement | null }>({ back: null, forward: null });
  reactHostPort.useLayoutEffect(() => {
    const row = rowRef.current;
    if (!row) return;
    let returningFocus = false;
    const measure = (): void => {
      const next = { back: row.scrollLeft > 1, forward: row.scrollLeft + row.clientWidth < row.scrollWidth - 1 };
      for (const side of ["back", "forward"] as const) {
        if (next[side] || arrows.current[side] === null || row.ownerDocument.activeElement !== arrows.current[side]) continue;
        const tabs = row.querySelectorAll<HTMLElement>("button[data-tab-id]");
        returningFocus = true;
        tabs[side === "back" ? 0 : tabs.length - 1]?.focus({ preventScroll: true });
        returningFocus = false;
      }
      setHidden((current) => (current.back === next.back && current.forward === next.forward ? current : next));
    };
    measure();
    row.addEventListener("scroll", measure, { passive: true });
    const cap = wrap ? row.closest<HTMLElement>("[data-window-frame-chip]") : null;
    const revealFocusedTab = () => {
      if (!returningFocus && row.querySelector("button[data-tab-id]:focus-visible")) revealScrollFocus(cap ?? row);
    };
    row.addEventListener("focusin", revealFocusedTab);
    const observer = typeof ResizeObserver === "function" ? new ResizeObserver(() => {
      if (!wrap) {
        const tab = row.querySelector("button[data-tab-id]:focus") ?? row.querySelector('button[data-tab-id][data-active="true"]');
        if (tab) revealScrollTarget(row, tab);
      }
      measure();
      if (!cap || cap.scrollHeight <= cap.clientHeight) return;
      const button = cap.querySelector<HTMLElement>("button[data-tab-id]:focus") ?? Array.from(cap.querySelectorAll<HTMLElement>('button[data-tab-id][data-active="true"]')).at(-1);
      if (!button || !row.contains(button)) return;
      const bounds = cap.getBoundingClientRect();
      const tab = button.getBoundingClientRect();
      if (tab.top < bounds.top) cap.scrollTop -= bounds.top - tab.top;
      else if (tab.bottom > bounds.bottom) cap.scrollTop += tab.bottom - bounds.bottom;
    }) : null;
    if (cap) observer?.observe(cap);
    for (const element of [row, ...row.children]) observer?.observe(element);
    return () => {
      row.removeEventListener("focusin", revealFocusedTab);
      row.removeEventListener("scroll", measure);
      observer?.disconnect();
    };
  }, [rowRef, contentKey, wrap]);
  const scroll = (direction: 1 | -1): void => {
    const row = rowRef.current;
    const view = row?.ownerDocument.defaultView;
    if (!row || !view) return;
    const style = view.getComputedStyle(row);
    const room = (parseFloat(style.scrollPaddingLeft) || 0) + (parseFloat(style.scrollPaddingRight) || 0);
    const step = Math.max(1, Math.min(row.clientWidth * 0.8, row.clientWidth - room));
    const behavior = view.matchMedia?.("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth";
    row.scrollBy({ left: direction * step, behavior });
  };
  const fade = hidden.back || hidden.forward ? `linear-gradient(to right, ${hidden.back ? `transparent, black ${TAB_ARROW_ROOM}` : "black"}, ${hidden.forward ? `black calc(100% - ${TAB_ARROW_ROOM}), transparent` : "black"})` : undefined;
  return { hidden, arrows, scroll, style: fade === undefined ? undefined : { maskImage: fade, scrollPaddingInline: TAB_ARROW_ROOM } };
}

/** 🗂️ One row of sibling tabs; stacked by {@link PanelTabBar} into a {@link Ribbon}. Tab rows keep declared left-to-right order independently of a right anchor's spatially mirrored panel flow, so folding and unfolding never reverses visual or keyboard progression. */
const PanelTabRow: React.FC<PanelTabRowProps> = ({ variant, anchor, parentPath = [], tabs, activeId, onSelect, panelOpen = true, showActiveColor = true, direction = "down", fullWidth = false, compactLabels = false, parentName, wrap = false }) => {
  const groupLabel = useLabel("ui.tree.tabGroups", { target: parentName ?? "" });
  const barRef = reactHostPort.useRef<HTMLDivElement>(null);
  const frameRef = useSharedBorderFrameRef<HTMLDivElement>();
  const dock = usePanelDockContext();
  const tabSlot = variant === "mobile" ? "mobile-panel" : "panel";
  const resolvedActiveId = panelOpen ? activeId : undefined;

  const tabIdsKey = tabs.map((tab) => tab.id).join("\u0000");
  reactHostPort.useLayoutEffect(() => {
    const bar = barRef.current;
    if (!bar) return;
    const activeButton = bar.querySelector<HTMLElement>(`[data-slot="${tabSlot}-tab-button"][data-active="true"]`);
    const viewport = wrap ? bar.closest<HTMLElement>("[data-window-frame-chip]") : bar;
    if (viewport && activeButton) revealScrollTarget(viewport, activeButton);
    else bar.scrollLeft = 0;
  }, [resolvedActiveId, tabIdsKey, tabSlot, wrap]);

  const overflow = useTabRowOverflow(barRef, `${tabIdsKey}\u0000${compactLabels}`, wrap);
  const earlierLabel = useLabel("ui.tree.tabsEarlier");
  const laterLabel = useLabel("ui.tree.tabsLater");

  const parentPathKey = parentPath.join("/");
  const setRowRef = reactHostPort.useCallback(
    (element: HTMLDivElement | null) => {
      barRef.current = element;
      if (anchor && dock) dock.registerTabRowDropTarget(anchor, parentPath, element);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [anchor, dock, parentPathKey],
  );

  if (tabs.length === 0) return null;

  const resolvedVariant = variant === "chrome" ? "panel" : variant;
  const frameClass = resolvedVariant !== "panel" ? mobilePanelTabBarClass : wrap ? panelWrappedTabBarClass : panelAnchorTabBarClass;
  const edge = panelTabBarEdge(resolvedVariant, direction, panelOpen);
  const buttonClass = resolvedVariant === "mobile" ? mobilePanelTabButtonClass : panelAnchorTabButtonClass;
  const dropTarget = dock?.dropTarget;
  const isDropRow = Boolean(anchor && dropTarget?.kind === "insert" && dropTarget.anchor === anchor && dropTarget.parentPath.length === parentPath.length && dropTarget.parentPath.every((id, index) => id === parentPath[index]));
  const dropInsertIndex = isDropRow && dropTarget?.kind === "insert" ? dropTarget.index : null;
  const tabDragActive = Boolean(dock?.dragTabId);
  const rowDropReady = tabDragActive && Boolean(anchor) && !parentPath.some((id) => dock?.draggedSubtreeIds?.has(id));
  const unitDragActive = usePanelTreeUnitDragActive();
  const ghostDim = true;

  return (
    <div ref={frameRef} style={variant === "mobile" ? { "--tab-arrow-room": "var(--layout-touch-min)" } as React.CSSProperties : undefined} data-slot={`${tabSlot}-tab-frame`} {...(edge ? { "data-shared-border-frame": "", "data-shared-border-edges": edge } : {})} className={cn(frameClass, variant === "panel" && anchor && anchorHorizontal(anchor) === "middle" && "mx-auto max-w-full", fullWidth && "w-full")}>
    <div ref={setRowRef} {...(ghostDim ? { "data-dim": true } : {})} dir="ltr" data-slot={`${tabSlot}-tabs`} {...(parentName === undefined ? {} : { role: "tablist", "aria-label": groupLabel })} data-shared-border-group="" data-orientation="horizontal" {...dropPlaceAttributes(rowDropReady ? "available" : undefined)} className={wrap ? panelWrappedTabRowClass : panelTabBarScrollRowClass} style={overflow.style}>
      {tabs.map((tab, index) => {
        const isActive = tab.id === resolvedActiveId;
        const isDragSource = Boolean(anchor && dock?.dragTabId === tab.id);
        const isChildDropTarget = Boolean(anchor && dropTarget?.kind === "child" && dropTarget.anchor === anchor && dropTarget.parentId === tab.id);
        const isNestReady = rowDropReady && tab.kind === "branch" && !dock?.draggedSubtreeIds?.has(tab.id);
        const isUnitDropReady = unitDragActive && Boolean(anchor) && tab.kind === "leaf";
        return (
          <React.Fragment key={tab.id}>
            <PanelTabButton
              tab={tab}
              variant={variant}
              buttonClass={buttonClass}
              tabSlot={tabSlot}
              isActive={isActive}
              showActiveColor={showActiveColor}
              stackIndex={index}
              stackSize={tabs.length}
              isDragSource={isDragSource}
              isChildDropTarget={isChildDropTarget}
              isNestReady={isNestReady}
              isUnitDropReady={isUnitDropReady}
              anchor={anchor}
              dock={dock}
              onSelect={onSelect}
              compactLabels={compactLabels}
              wrap={wrap}
              groupTabIndex={parentName === undefined ? undefined : isActive || (resolvedActiveId === undefined && index === 0) ? 0 : -1}
            />
          </React.Fragment>
        );
      })}
      {dropInsertIndex !== null ? <PanelTabInsertSlot index={dropInsertIndex} excluded={dock?.draggedSubtreeIds ?? null} /> : null}
    </div>
    {(["back", "forward"] as const).map((side) =>
      overflow.hidden[side] ? (
        <button
          key={side}
          {...sharedBorderlessBoxProps}
          ref={(element) => {
            overflow.arrows.current[side] = element;
          }}
          type="button"
          data-slot="tab-row-arrow"
          style={variant === "mobile" ? { width: "var(--layout-touch-min)" } : undefined}
          data-side={side}
          aria-label={side === "back" ? earlierLabel : laterLabel}
          title={side === "back" ? earlierLabel : laterLabel}
          className={cn("absolute inset-y-0 z-50 flex w-6 cursor-pointer items-center justify-center text-element hover:text-emphasized focus-visible:outline-2 focus-visible:-outline-offset-2", side === "back" ? "left-0" : "right-0")}
          onClick={() => overflow.scroll(side === "back" ? -1 : 1)}
        >
          <Icon icon={side === "back" ? "chevron-left" : "chevron-right"} size="small" />
        </button>
      ) : null,
    )}
    </div>
  );
};

/** 🔧️ Props for {@link PanelTabBar}. */
export interface PanelTabBarProps {
  readonly variant: PanelTabBarVariant;
  /** 📍️ Present only when hosted by a {@link Panel} under a {@link PanelDockProvider}. */
  readonly anchor?: Anchor;
  readonly tabs: readonly PanelTabNode[];
  readonly activePath: readonly string[];
  readonly onActivePathChange: (path: readonly string[]) => void;
  /** 🥞️ Stacking direction for nested rows — `"up"` for bottom panels (rows grow toward the display center), `"down"` otherwise. */
  readonly direction?: "up" | "down";
  /** ▶️ Skips rows above this depth without skipping the descent through them — used when a host intentionally starts mid-tree (e.g. a secondary strip that continues after another bar already showed shallower rows). */
  readonly startDepth?: number;
  /** 🛑️ Stops after this many emitted rows — `1` is the generalization of the old "root row only" (a folded {@link Panel}'s button group, or a chrome-hosted bar, both of which only ever show one row). */
  readonly maxRows?: number;
  /** 🪟 Whether the panel shows its selected content. */
  readonly panelOpen?: boolean;
  /** 🎨 Paint the active fill without changing selection or the shared edge. */
  readonly showActiveColor?: boolean;
  /** 🔤️ Renders every chip icon-only, its name kept as the button's accessible name (visually hidden, never
   * dropped) — the tablet footer, whose full labelled chrome is wider than a 768–1023 px viewport and would clip its
   * trailing tabs out of reach (measured live at 768×1024, ticket 26/09/18 session 11 U5). */
  readonly compactLabels?: boolean;
  /** 🪜️ Keeps the strip to its host's width and continues the tabs on further rows — the open floating {@link Panel}; a strip in a shell band stays on one scrolling row. */
  readonly wrap?: boolean;
}

/** 🦓️ Panel tab strip shared by {@link Panel}, {@link PanelChromeTabBar}, and Layout's private mobile panel — one {@link PanelTabRow} per tree level (within `[startDepth, startDepth + maxRows)`), stacked in a {@link Ribbon}. */
export const PanelTabBar: React.FC<PanelTabBarProps> = ({ variant, anchor, tabs, activePath, onActivePathChange, direction = "down", startDepth = 0, maxRows = Infinity, panelOpen = true, showActiveColor = true, compactLabels = false, wrap = false }) => {
  const rows: RibbonRow[] = [];
  let level = tabs;
  let depth = 0;
  let parentName: string | undefined;
  while (level.length > 0) {
    const sorted = [...level].sort(tabOrder);
    const activeId = sorted.some((tab) => tab.id === activePath[depth]) ? activePath[depth] : undefined;
    const rowDepth = depth;
    const parentPath = activePath.slice(0, rowDepth);
    if (depth >= startDepth) {
      rows.push({
        key: `${variant}-row-${rowDepth}`,
        content: (
          <PanelTabRow
            variant={variant}
            anchor={anchor}
            parentPath={parentPath}
            tabs={sorted}
            activeId={activeId}
            panelOpen={panelOpen}
            onSelect={(tabId) => onActivePathChange([...activePath.slice(0, rowDepth), tabId])}
            showActiveColor={showActiveColor}
            direction={direction}
            fullWidth={startDepth > 0}
            compactLabels={compactLabels}
            parentName={parentName}
            wrap={wrap}
          />
        ),
      });
      if (rows.length >= maxRows) break;
    }
    const active = activeId ? sorted.find((tab) => tab.id === activeId) : undefined;
    level = (active && panelTabChildren(active)) ?? [];
    parentName = active?.name;
    depth++;
  }
  if (rows.length === 0) return null;
  return <Ribbon direction={direction} rows={rows} className={variant === "panel" ? (startDepth > 0 ? "w-full max-w-full" : "w-fit max-w-full") : undefined} />;
};

// #endregion 📑️PanelTabBar

// #region 🧲️Header
// 💻️ framework/ui/elements/🖼️Panel/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "react";
import chromeParityConstants from "../../🧬️schema/📐️chrome-parity-constants/🧮️values.json";
import { panelTabFirstDraggableElementId } from "../../🔨️modules/🆔️element-identity/🟦️.ts";
import { popupOwnsEscapeV1, ESCAPE_OWNING_POPUPS_V1 } from "../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
// 🧱️core: reactHostPort imported directly from 🫀️core/Ports, NOT via the barrel — this component calls
// reactHostPort.useRef/.useMemo at module top level, which requires a non-circular import (see
// 🧱️elements/🔌️Ports/🟦️.tsx's header comment for why the barrel import caused a real bug).
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { Scrollable } from "../📜️Scrollable/🟦️.tsx";
import { Tree } from "../🌳️Tree/🟦️.tsx";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { useFirstDraggableElementAlias } from "../🆔️ElementId/🟦️.tsx";
import { FlowProvider, useFlow } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { LevelProvider, getLevelZClass, useSurfaceActive } from "../🌈️Surface/🟦️.tsx";
import { shellOwnsInputV1, useShellScopeOptional } from "../🐚️ShellScope/🟦️.tsx";
import { notePanelKeyboardOpenV1, usePanelKeyboardOpenV1 } from "./⌨️keyboard-open/🟦️.ts";
import { WindowChrome } from "../🗂️WindowChrome/🟦️.tsx";
import { useNativeDragArm, useUiDriverDragSurface } from "../🚗️UiDriver/🟦️.tsx";
import { type UiStatus } from "@semio-tech/ui-styling";
import { chromeHostedPanelLeadingClearStyle, chromeHostedPanelTrailingClearStyle, useShellNavbarLeadingEndPx, publishShellChromePanelBox, safeAreaBoxFromRect, useShellNavbarTrailingEndWidthPx } from "../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
import { PANEL_TREE_UNIT_MIME, beginPanelTreeUnitDrag, endPanelTreeUnitDrag, readActivePanelTreeUnitDrag, usePanelDragOwner, usePanelDockContext, usePanelTreeUnitDragActive } from "../../🔨️modules/🧲️panel-dock/🟦️.tsx";
import { type Anchor, anchorHorizontal, anchorPositionStyle, chromeHostedOpenPanelPositionStyle, flowFromAnchor } from "../../🔨️modules/⚓️panel-anchor/🟦️.ts";
import { ResizeHandles } from "../↔️ResizeHandle/🟦️.tsx";
import { PanelGhostRoot, usePanelGhost } from "../👻️PanelGhost/🟦️.tsx";
import { panelWidthStyleV1, panelFitV1 } from "./📐️panel-fit/🟦️.ts";

export { PANEL_MAX_VIEWPORT_FRACTION, PANEL_MIN_EDITOR_WIDTH_PX, panelFitV1 } from "./📐️panel-fit/🟦️.ts";
import { PanelTabBar, type PanelTabNode, type PanelTabSelectionOptions, type PanelTreeUnit, findPanelTabNode, progressPanelTabSelection, usePanelTabSelection } from "../🧭️PanelTabBar/🟦️.tsx";
import { Icon } from "../🔣️Icons/🟦️.tsx";
import { DragHandle } from "../🧱️DragHandle/🟦️.tsx";
import { type TreePanelConfig, type TreePanelDefinition, type TreePanelSource } from "./🌲️tree-source/🟦️.ts";
// #endregion 🔌️Adapters

// #region 🧭️Panel



/** 📡️ A LIVE tree source: `read` answers the value the tree is built from (a new object only when it changed), `build`
 * turns it into the config once per value, and the pane re-reads it on every `subscribe` notification — so content that moves
 * on every keystroke (the History tab's entries) re-renders that one tree, never the host that composed the tab. */
export function liveTreePanelDefinition<Value>(subscribe: (listener: () => void) => () => void, read: () => Value, build: (value: Value) => TreePanelConfig): TreePanelDefinition {
  let built: { readonly value: Value; readonly config: TreePanelConfig } | null = null;
  return {
    subscribe,
    resolveTree: () => {
      const value = read();
      if (built === null || built.value !== value) built = { value, config: build(value) };
      return built.config;
    },
  };
}

/** 🌲️ Factory for a static {@link TreePanelDefinition}. */
export function staticTreePanelDefinition(config: TreePanelConfig): TreePanelDefinition {
  return { resolveTree: () => config };
}

function resolveTreePanelSource(tree: TreePanelSource): TreePanelConfig {
  if ("resolveTree" in tree) {
    return tree.resolveTree();
  }
  return tree;
}

/** 🔔️ One LIVE unit's config, re-read on every notification of its source. */
function PanelLiveTreeUnit({ source, render }: { readonly source: TreePanelDefinition & { subscribe(listener: () => void): () => void }; readonly render: (config: TreePanelConfig) => React.ReactNode }) {
  const config = reactHostPort.useSyncExternalStore(source.subscribe, source.resolveTree, source.resolveTree);
  return <>{render(config)}</>;
}

import { beginNativeDragGhost, dropPlaceAttributes, useNativeDropOver, usePointerDrag } from "../../🔨️modules/🫳️pointer-drag/🟦️.tsx";
import { PaneFaultBoundary } from "../📌️WindowPane/🧯️fault-boundary/🟦️.tsx";
export { usePointerDrag };

/** 📦️ Native HTML drag-and-drop event props for a host element. */
/** 🪧️ Panel tree-unit dock header — handle-only under the default driver, whole-header under surface drag. */
function PanelTreeUnitHeader({
  anchor,
  tabId,
  unit,
  index,
  unitDragActive,
}: {
  readonly anchor?: Anchor;
  readonly tabId: string;
  readonly unit: PanelTreeUnit;
  readonly index: number;
  readonly unitDragActive: boolean;
}) {
  const dock = usePanelDockContext();
  const surfaceDrag = useUiDriverDragSurface();
  const { armed, arm } = useNativeDragArm();
  const dragOwner = usePanelDragOwner();
  const unitOver = useNativeDropOver();
  const ghost = usePanelGhost();
  const cancelDrag = reactHostPort.useRef<(() => void) | null>(null);
  reactHostPort.useEffect(() => () => cancelDrag.current?.(), [dragOwner]);
  const unitDockDraggable = Boolean(dock && anchor);
  const effectiveDraggable = unitDockDraggable && (surfaceDrag || armed);
  const UnitIcon = unit.icon;
  return (
    <div
      data-slot="panel-tree-unit-header"
      draggable={effectiveDraggable}
      {...dropPlaceAttributes(unitDragActive ? (unitOver.over ? "active" : "available") : undefined)}
      onDragEnter={unitDockDraggable ? unitOver.bind.onDragEnter : undefined}
      onDragLeave={unitDockDraggable ? unitOver.bind.onDragLeave : undefined}
      onDragStart={
        unitDockDraggable
          ? (event) => {
              beginNativeDragGhost(event, String(unit.label ?? tabId));
              event.dataTransfer.effectAllowed = "move";
              event.dataTransfer.setData(PANEL_TREE_UNIT_MIME, unit.id);
              if (!dragOwner) return;
              cancelDrag.current = beginPanelTreeUnitDrag({ tabId, unitId: unit.id, label: unit.label ?? tabId }, dragOwner, ghost?.end);
              ghost?.begin(event.currentTarget);
            }
          : undefined
      }
      onDragEnd={unitDockDraggable ? () => cancelDrag.current?.() : undefined}
      onDragOver={
        unitDockDraggable
          ? (event) => {
              if (dragOwner && readActivePanelTreeUnitDrag(dragOwner) && event.dataTransfer.types.includes(PANEL_TREE_UNIT_MIME)) event.preventDefault();
            }
          : undefined
      }
      onDrop={
        unitDockDraggable
          ? (event) => {
              unitOver.reset();
              if (!event.dataTransfer.types.includes(PANEL_TREE_UNIT_MIME) || !dock || !anchor) return;
              if (!dragOwner) return;
              const session = readActivePanelTreeUnitDrag(dragOwner);
              if (!session || event.dataTransfer.getData(PANEL_TREE_UNIT_MIME) !== session.unitId) return;
              event.preventDefault();
              endPanelTreeUnitDrag(dragOwner);
              dock.onTreeUnitDockDrop({ unitId: session.unitId, fromTabId: session.tabId, target: { anchor, tabId, index } });
            }
          : undefined
      }
      className={cn(
        "flex shrink-0 items-center gap-single px-single py-half text-2xs",
        unitDragActive ? "text-emphasized" : "text-muted-foreground",
        unitDockDraggable && surfaceDrag && "cursor-grab active:cursor-grabbing",
      )}
    >
      {UnitIcon ? <UnitIcon size={12} /> : null}
      <span className="min-w-0 truncate">{unit.label}</span>
      {unitDockDraggable && !surfaceDrag ? (
        <DragHandle labelId="ui.tree.drag.sort" subject={unit.label} className="ms-auto" onPointerDown={arm} emphasized={unitDragActive} />
      ) : null}
    </div>
  );
}

export function useNativeDragAndDrop<TElement extends HTMLElement = HTMLDivElement>(
  handlers: {
    onDragStart?: React.DragEventHandler<TElement>;
    onDragEnd?: React.DragEventHandler<TElement>;
    onDragOver?: React.DragEventHandler<TElement>;
    onDrop?: React.DragEventHandler<TElement>;
  },
  draggable = true,
): Pick<React.HTMLAttributes<TElement>, "draggable" | "onDragEnd" | "onDragOver" | "onDragStart" | "onDrop"> {
  return reactHostPort.useMemo(
    () => ({
      draggable,
      onDragStart: handlers.onDragStart,
      onDragEnd: handlers.onDragEnd,
      onDragOver: handlers.onDragOver,
      onDrop: handlers.onDrop,
    }),
    [draggable, handlers.onDragEnd, handlers.onDragOver, handlers.onDragStart, handlers.onDrop],
  );
}

/** 📏️ The inline extent an open anchored panel takes when its caller states no `size`.
 * The panel floats over the window column at that width; the column itself does not shrink. */
export const PANEL_DEFAULT_SIZE_PX = chromeParityConstants.sizes.panelDefaultPx;

/**
 * 🔲️ Props interface for the Panel component.
 **/
export interface PanelProps {
  anchor: Anchor;
  visible?: boolean;
  /** 🎛️ Fired when the panel's own tab button group opens or folds it (see {@link Panel}). */
  onVisibleChange?: (visible: boolean) => void;
  size?: number;
  onSizeChange?: (size: number) => void;
  tabs: readonly PanelTabNode[];
  activeTabPath?: readonly string[];
  onActiveTabPathChange?: (path: readonly string[]) => void;
  /** 🌱️ Per-branch drill-down memory (see {@link progressPanelTabSelection}) — which child was last active under each branch, so returning to it restores the drill-down. */
  pathMemory?: Readonly<Record<string, string>>;
  onPathMemoryChange?: (memory: Readonly<Record<string, string>>) => void;
  /** 📑️ Persisted tree section/group expansion across every leaf tab's units (see {@link PanelTreeUnitsPane}). */
  treeOpenStates?: Readonly<Record<string, boolean>>;
  onTreeOpenStateChange?: (id: string, open: boolean) => void;
  /**
   * ♻️ Busts {@link PanelTreeUnitsPane}'s memo when lazy `resolveTree` sources read host refs (tool measures,
   * active tool, staged command args). Without this, slider/option payloads refresh in shell state but the
   * memoized pane never re-calls `resolveTree`, so sibling distribution sliders stay visually stuck.
   */
  treeContentRevision?: unknown;
  /** 🛠️ Extra drill-down applied only when a closed host opens (see {@link PanelTabSelectionOptions.drillOnOpen}). */
  drillOnOpen?: PanelTabSelectionOptions["drillOnOpen"];
  minSize?: number;
  maxSize?: number;
  zIndex?: 10 | 20 | 30 | 40;
  className?: string;
  /** 🌀️ Drives the panel chrome frame border while a tab body is still loading. */
  status?: UiStatus;
  /**
   * ⚓️ Where this anchor's folded root tab row lives — `"panel"` (default) keeps the chip-only
   * folded bar on the floating panel; `"chrome"` parks the folded root row in a sibling
   * {@link PanelChromeTabBar} in the navbar/footer. While open, the floating panel hosts the full tab
   * strip as {@link WindowChrome} in-content chips and is positioned via
   * {@link chromeHostedOpenPanelPositionStyle} so that cap stays in the shell chrome band (unfold in
   * place). Pair the two by passing the SAME controlled `visible`/`activeTabPath`/`pathMemory` (+ their
   * `on*Change`) to both.
   */
  tabBarHost?: "panel" | "chrome";
  /** 🫧️ A strip-style popover rather than a pinned workbench: while visible it folds through `onVisibleChange(false)` on Escape and on a press outside the panel. */
  transient?: boolean;
  /** 📝️ A transient panel with a form in progress stays open on a press outside, so the person can act elsewhere and come back; Escape and its tab still fold it. */
  holdsInput?: boolean;
}

/** 🌳️ Leaf-tab tree body shared by {@link Panel} and Layout's private mobile panel — one section per unit (sorted by order); skipped when the active tab has no units. Under a {@link PanelDockProvider}, labeled (or multi-unit) headers become native-DnD handles draggable to another leaf tab's unit list (see {@link PANEL_TREE_UNIT_MIME}). Unlabeled single-unit tabs omit the unit header so trees are not topped by a lonely grip. */
export const PanelTreeUnitsPane = reactHostPort.memo(function PanelTreeUnitsPane({
  anchor,
  tabId,
  units,
  treeOpenStates,
  onTreeOpenStateChange,
  treeContentRevision: _treeContentRevision,
}: {
  readonly anchor?: Anchor;
  readonly tabId: string;
  readonly units: readonly PanelTreeUnit[];
  /** 🔓️ Persisted tree expansion, namespaced `${unitId}:${innerId}` across every unit this pane hosts. */
  readonly treeOpenStates?: Readonly<Record<string, boolean>>;
  readonly onTreeOpenStateChange?: (id: string, open: boolean) => void;
  /** 🪪️ Identity-only prop — included so memo re-renders when lazy tree sources must re-resolve. */
  readonly treeContentRevision?: unknown;
}) {
  const flow = useFlow();
  const sortedUnits = [...units].sort((a, b) => (a.order ?? 0) - (b.order ?? 0));
  const unitDragActive = usePanelTreeUnitDragActive();
  return (
    <>
      {sortedUnits.map((unit, index) => {
        const unitPrefix = `${unit.id}:`;
        const unitOpenStates = treeOpenStates
          ? Object.fromEntries(
              Object.entries(treeOpenStates)
                .filter(([key]) => key.startsWith(unitPrefix))
                .map(([key, value]) => [key.slice(unitPrefix.length), value]),
            )
          : undefined;
        const onUnitOpenStateChange = onTreeOpenStateChange ? (id: string, open: boolean) => onTreeOpenStateChange(`${unitPrefix}${id}`, open) : undefined;
        const showUnitHeader = Boolean(unit.label || unit.icon) || sortedUnits.length > 1;
        const renderTree = (config: TreePanelConfig) => (
          <Tree
            className={cn("min-w-0 w-full overflow-x-hidden", config.className)}
            defaultSelectedIds={config.defaultSelectedIds}
            dragAndDropController={config.dragAndDropController}
            emptyState={config.emptyState}
            highlightedIds={config.highlightedIds}
            indentMultiplier={config.indentMultiplier}
            onSelectionChange={config.onSelectionChange}
            onSectionsReorder={config.onSectionsReorder}
            sections={config.sections}
            selectedIds={config.selectedIds}
            selectionMode={config.selectionMode}
            sortableSections={config.sortableSections ?? config.sections.length > 1}
            direction={flow.block}
            openStates={unitOpenStates}
            onOpenStateChange={onUnitOpenStateChange}
          />
        );
        return (
          <React.Fragment key={unit.id}>
            {showUnitHeader ? (
              <PanelTreeUnitHeader anchor={anchor} tabId={tabId} unit={unit} index={index} unitDragActive={unitDragActive} />
            ) : null}
            {"subscribe" in unit.tree && unit.tree.subscribe ? (
              <PanelLiveTreeUnit source={unit.tree as TreePanelDefinition & { subscribe(listener: () => void): () => void }} render={renderTree} />
            ) : (
              renderTree(resolveTreePanelSource(unit.tree))
            )}
          </React.Fragment>
        );
      })}
    </>
  );
});

/**
 * 🎯️ Dashed drop-zone placeholder shown at an anchor with zero tabs while a dock drag is in flight — otherwise an
 * empty anchor renders nothing and could never be dropped onto. Registers under the same `` `${anchor}:` `` row key
 * as the anchor's root {@link PanelTabRow} — the two never coexist: the root row only mounts once `tabs.length > 0`,
 * and this zone only mounts while it's `0`.
 **/
export function PanelEmptyDockZone({ anchor }: { readonly anchor: Anchor }) {
  const dock = usePanelDockContext();
  const setRef = reactHostPort.useCallback(
    (element: HTMLDivElement | null) => {
      dock?.registerTabRowDropTarget(anchor, [], element);
    },
    [anchor, dock],
  );
  const dropTarget = dock?.dropTarget;
  const isDropAnchor = Boolean(dropTarget?.kind === "insert" && dropTarget.anchor === anchor);
  return (
    <div
      ref={setRef}
      data-slot="panel-empty-drop-zone"
      data-shared-border-cell=""
      data-active={isDropAnchor ? "true" : undefined}
      {...dropPlaceAttributes(isDropAnchor ? "active" : "available")}
      className={cn("flex h-medium min-w-[10rem] items-center justify-center", isDropAnchor ? "text-accent" : "text-emphasized")}
    >
      <Icon icon="grip-vertical" size="small" />
    </div>
  );
}

const Panel: React.FC<PanelProps> = ({
  anchor,
  visible = false,
  onVisibleChange,
  size = PANEL_DEFAULT_SIZE_PX,
  onSizeChange,
  tabs,
  activeTabPath,
  onActiveTabPathChange,
  pathMemory,
  onPathMemoryChange,
  treeOpenStates,
  onTreeOpenStateChange,
  treeContentRevision,
  drillOnOpen,
  minSize = 200,
  maxSize = 600,
  zIndex,
  className = "",
  tabBarHost = "panel",
  transient = false,
  holdsInput = false,
  status,
}) => {
  const dock = usePanelDockContext();
  const panelShellScope = useShellScopeOptional();
  const trailingEndWidthPx = useShellNavbarTrailingEndWidthPx(panelShellScope?.rootRef.current ?? undefined);
  const leadingEndPx = useShellNavbarLeadingEndPx(panelShellScope?.rootRef.current ?? undefined);
  const panelRootRef = reactHostPort.useRef<HTMLDivElement>(null);
  const [surfaceActive, surfaceActiveProps] = useSurfaceActive(panelRootRef);
  const panelContentRef = reactHostPort.useRef<HTMLDivElement>(null);
  const flow = flowFromAnchor(anchor);
  const horizontal = anchorHorizontal(anchor);
  const panelShellRoot = panelShellScope?.rootRef.current ?? undefined;
  reactHostPort.useLayoutEffect(() => {
    const key = `panel:${anchor}`;
    const root = panelRootRef.current;
    if (!root || !visible) {
      publishShellChromePanelBox(panelShellRoot, key, anchor, null);
      return () => publishShellChromePanelBox(panelShellRoot, key, anchor, null);
    }
    const sync = () => publishShellChromePanelBox(panelShellRoot, key, anchor, safeAreaBoxFromRect(root.getBoundingClientRect()));
    sync();
    const resizeObserver = typeof ResizeObserver !== "undefined" ? new ResizeObserver(sync) : null;
    resizeObserver?.observe(root);
    window.addEventListener("resize", sync);
    return () => {
      resizeObserver?.disconnect();
      window.removeEventListener("resize", sync);
      publishShellChromePanelBox(panelShellRoot, key, anchor, null);
    };
  }, [anchor, panelShellRoot, size, visible]);
  reactHostPort.useEffect(() => {
    if (!visible || typeof window === "undefined" || onVisibleChange === undefined) return;
    const fold = () => {
      if (panelFitV1(window.innerWidth, size).collapsed) onVisibleChange(false);
    };
    fold();
    window.addEventListener("resize", fold);
    return () => window.removeEventListener("resize", fold);
  }, [onVisibleChange, size, visible]);
  const isBottom = flow.block === "up";
  const isChromeHosted = tabBarHost === "chrome";
  const { resolvedPath, handlePathChange } = usePanelTabSelection({ tabs, visible, onVisibleChange, activeTabPath, onActiveTabPathChange, pathMemory, onPathMemoryChange, drillOnOpen });
  const activeNode = reactHostPort.useMemo(() => findPanelTabNode(tabs, resolvedPath), [tabs, resolvedPath]);
  const bodyLeaf = activeNode?.kind === "leaf" ? activeNode : undefined;
  const activeTabTrees = bodyLeaf?.trees ?? null;
  const firstDraggableAlias = visible && activeNode ? panelTabFirstDraggableElementId(activeNode.id) : null;
  useFirstDraggableElementAlias(panelContentRef, firstDraggableAlias);
  const dismissible = transient && visible && onVisibleChange !== undefined;
  reactHostPort.useEffect(() => {
    if (!dismissible || typeof document === "undefined") return;
    const page = panelRootRef.current?.ownerDocument ?? document;
    const owns = (target: EventTarget | null) => !panelShellRoot || shellOwnsInputV1(panelShellRoot, target);
    const dismiss = () => onVisibleChange?.(false);
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !event.defaultPrevented && !event.isComposing && owns(event.target) && !popupOwnsEscapeV1(event.target) && !(event.target instanceof Element && event.target.closest("input, textarea, select, [contenteditable], [role=dialog], [role=menu], [role=listbox]"))) dismiss();
    };
    const onPointer = (event: PointerEvent) => {
      const root = panelRootRef.current;
      if (!holdsInput && root && owns(event.target) && event.target instanceof Element && !root.contains(event.target) && event.target.closest(ESCAPE_OWNING_POPUPS_V1) === null) dismiss();
    };
    page.addEventListener("keydown", onKey);
    page.addEventListener("pointerdown", onPointer, true);
    return () => {
      page.removeEventListener("keydown", onKey);
      page.removeEventListener("pointerdown", onPointer, true);
    };
  }, [dismissible, holdsInput, onVisibleChange, panelShellRoot]);

  const close = reactHostPort.useCallback(() => onVisibleChange?.(false), [onVisibleChange]);
  const onPanelKeyDown = usePanelKeyboardOpenV1({ root: panelShellRoot, anchor, visible, tabId: resolvedPath[0], body: panelContentRef, onClose: onVisibleChange === undefined ? undefined : close });

  const stripOnly = isChromeHosted && transient && !activeTabTrees?.length;
  const openInChrome = isChromeHosted && visible;
  const chromeClearStyle = openInChrome ? (chromeHostedPanelTrailingClearStyle(anchor, trailingEndWidthPx) ?? chromeHostedPanelLeadingClearStyle(anchor, leadingEndPx)) : undefined;
  const positionStyle = {
    ...(openInChrome ? chromeHostedOpenPanelPositionStyle(anchor) : anchorPositionStyle(anchor)),
    ...chromeClearStyle,
    ...(visible && tabs.length ? panelWidthStyleV1(size, chromeClearStyle?.maxWidth) : {}),
    ...(zIndex !== undefined ? { zIndex } : {}),
  };
  const panelZClass = getLevelZClass("panel");

  if (tabs.length === 0) {
    if (isChromeHosted || !dock?.dragTabId) return null;
    return (
      <LevelProvider level="panel">
        <PanelGhostRoot
          ref={panelRootRef}
          {...surfaceActiveProps}
          data-slot="panel"
          data-anchor={anchor}
          data-panel-visible="false"
          data-panel-empty="true"
          className={cn("absolute min-w-0 overflow-visible flex box-border text-foreground w-fit", panelZClass, isBottom ? "flex-col-reverse" : "flex-col", className)}
          style={{ ...positionStyle, width: undefined }}
        >
          <PanelEmptyDockZone anchor={anchor} />
        </PanelGhostRoot>
      </LevelProvider>
    );
  }

  if (isChromeHosted && !visible) return null;


  return (
    <LevelProvider level="panel">
      <PanelGhostRoot
        ref={panelRootRef}
        {...surfaceActiveProps}
        data-slot="panel"
        data-anchor={anchor}
        data-panel-visible={visible ? "true" : "false"}
        data-panel-chrome-hosted={isChromeHosted ? "true" : undefined}
        data-active-tab-id={activeNode?.id}
        onKeyDown={onPanelKeyDown}
        onClickCapture={visible ? undefined : (event) => notePanelKeyboardOpenV1(event, panelShellRoot ?? document, anchor)}
        id={visible && activeNode ? `framework.panelTab.${activeNode.id}` : undefined}
        dir={flow.inline === "rtl" ? "rtl" : undefined}
        className={cn("absolute min-w-0 overflow-visible flex box-border text-foreground", panelZClass, isBottom ? "flex-col-reverse" : "flex-col", !visible && "w-fit", className)}
        style={positionStyle}
      >
        <FlowProvider inline={flow.inline} block={flow.block}>
          {visible ? (
            <>
              <WindowChrome
                stackSlot="window-chrome-stack"
                active={surfaceActive}
                level="panel"
                borderKind={status === "loading" ? "loading" : status === "waiting" ? "waiting" : undefined}
                capDock={isBottom ? "bottom" : "top"}
                centerCap={horizontal === "middle"}
                capReservesHeight={!stripOnly}
                stackClassName={cn("w-full flex-1 min-h-0 bg-transparent", stripOnly && "overflow-visible")}
                bodyClassName="flex min-h-0 flex-1 flex-col"
                bodySlot="panel-content"
                bodyRef={panelContentRef}
                titleChips={<PanelTabBar anchor={anchor} activePath={resolvedPath} onActivePathChange={handlePathChange} tabs={tabs} variant="panel" direction={flow.block} wrap={!isChromeHosted} />}
                body={
                  <div data-slot="panel-body-stack" className={cn("relative flex min-h-0 min-w-0 w-full flex-1", isBottom ? "flex-col-reverse" : "flex-col")}>
                    <Scrollable aria-label={activeNode?.name} className="relative flex-1 min-h-0" viewportClassName={isBottom ? "flex min-h-full flex-col justify-end" : undefined}>
                      {activeTabTrees && bodyLeaf ? (
                        <PaneFaultBoundary key={bodyLeaf.id}><PanelTreeUnitsPane anchor={anchor} tabId={bodyLeaf.id} units={activeTabTrees} treeOpenStates={treeOpenStates} onTreeOpenStateChange={onTreeOpenStateChange} treeContentRevision={treeContentRevision} /></PaneFaultBoundary>
                      ) : null}
                    </Scrollable>
                    {onSizeChange && <ResizeHandles kind="panel" horizontal={horizontal} controlId={activeNode?.id} label={activeNode?.name || tabs.map((tab) => tab.name).join(", ")}
                      size={size} minSize={minSize} maxSize={maxSize} onSizeChange={onSizeChange} />}
                  </div>
                }
              />
            </>
          ) : (
            <WindowChrome
              chipOnly
              level="panel"
              capDock={isBottom ? "bottom" : "top"}
              stackSlot="window-chrome-stack"
              titleChips={<PanelTabBar anchor={anchor} activePath={resolvedPath} onActivePathChange={handlePathChange} tabs={tabs} variant="panel" direction={flow.block} maxRows={1} panelOpen={visible} />}
            />
          )}
        </FlowProvider>
      </PanelGhostRoot>
    </LevelProvider>
  );
};
export { Panel };

// #endregion 🧭️Panel

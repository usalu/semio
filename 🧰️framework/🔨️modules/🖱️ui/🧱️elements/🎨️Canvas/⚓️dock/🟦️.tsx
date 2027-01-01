import type { IconName } from "@semio-tech/assets";
import { type WindowLayoutAxis, type WindowLayoutPanel, type WindowLayoutPath, type WindowLayoutStackNode, type WindowStackCorner, WINDOW_STACK_CORNERS, windowIdOf } from "@semio-tech/ui-layout";
import * as React from "react";
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";
import { useLabel } from "../../🏷️Label/🟦️.tsx";
import { modeDockTabLabelClassName, modeDockActiveTabClass, modeDockInactiveTabClass, modeDockActiveTabFillClass } from "../../../🔨️modules/🎨️chrome-class-names/🟦️.ts";
import { Icon, Minimize2Icon, Maximize2Icon, CloseIcon } from "../../🔣️Icons/🟦️.tsx";
import { cn } from "../../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { modeDockTabClassName } from "../../../🔨️modules/🎛️chrome-control-presentation/🟦️.ts";
import { ChromeControlHint } from "../../💡️ChromeControlHint/🟦️.tsx";
import { DragHandle } from "../../🧱️DragHandle/🟦️.tsx";
import { useSurfaceActive, SurfaceScope } from "../../🌈️Surface/🟦️.tsx";
import { Window } from "../../🪟️Window/🟦️.tsx";
import { WindowChrome } from "../../🗂️WindowChrome/🟦️.tsx";
import { useChromePanelSafeArea } from "../../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
import { type ResizableGroupHandle, type ResizableJoinCornerResizeHandler, ResizableHandle, ResizablePanel, ResizablePanelGroup } from "../../↔️Resizable/🟦️.tsx";
import { type ModeDragState, type ModeTabInsertPreview, modeDockTabsWithInsertPreview } from "../🎯️drop/🟦️.ts";
import { modePathKey, modeStackTabsByCorner } from "../🗺️layout/🟦️.ts";
import { modeDockTabInsertPreviewClass } from "../🧲️drag-preview/🟦️.tsx";
import { dropPlaceAttributes } from "../../../🔨️modules/🫳️pointer-drag/🟦️.tsx";
import type { ModeWindowDescriptor } from "../🪟️template-drag/🟦️.ts";
import { modeJoinCornerSpecsForCrossSeparator, modeJoinCornerSpecsForSeparator } from "../🔗️join-corners/🟦️.ts";

//#region 🧭️ModeDockTabBar

export interface ModeDockContextValue {
  dragState: ModeDragState | null;
  tabInsertPreview: ModeTabInsertPreview | null;
  draggedInsertTabs: readonly { id: string; title: string; iconId: IconName }[];
  registerStackDropTargets: (path: WindowLayoutPath, corner: WindowStackCorner, tabBarElement: HTMLElement | null, bodyElement: HTMLElement | null) => void;
  startTabDrag: (windowId: string, stackPath: WindowLayoutPath, tabIndex: number, label: string, event: React.PointerEvent<HTMLElement>) => void;
  clearPendingDrag: (pointerId: number) => void;
  closeWindow: (windowId: string) => void;
  /** 🚪️ Whether a tab offers to close its window. */
  closable: boolean;
  activateWindow: (windowId: string) => void;
  deactivateActiveWindow: () => void;
  maximizedStackPath: WindowLayoutPath | null;
  /** ⛶️ False when the canvas has only one window — Focus/Unfocus has nothing to enlarge against. */
  canMaximize: boolean;
  toggleMaximize: (stackPath: WindowLayoutPath) => void;
}

export const ModeDockContext = reactHostPort.createContext<ModeDockContextValue | null>(null);

interface ModeDockTabBarProps {
  stackPath: WindowLayoutPath;
  corner: WindowStackCorner;
  tabs: readonly { id: string; title: string; iconId: IconName; dataAttributes?: ModeWindowDescriptor["tabDataAttributes"] }[];
  activeId: string | undefined;
  activeWindowId: string | null;
  onSelectTab: (windowId: string) => void;
  /** 📱️ Windows always take the full space on mobile — the Focus/Unfocus control is meaningless there and is hidden; Close stays. */
  mobile?: boolean;
  showMaximize?: boolean;
  isMaximized?: boolean;
}

const modeDockTabDomId = (stackPath: WindowLayoutPath, windowId: string) => `mode-dock-tab-${encodeURIComponent(modePathKey(stackPath) || "root")}-${encodeURIComponent(windowId)}`;
const modeDockPanelDomId = (stackPath: WindowLayoutPath) => `mode-dock-panel-${encodeURIComponent(modePathKey(stackPath) || "root")}`;
const modeDockTabActionClass = "flex h-medium w-medium shrink-0 items-center justify-center border-0 bg-transparent transition-colors";

const ModeDockTabBar = reactHostPort.forwardRef<HTMLDivElement, ModeDockTabBarProps>(({ stackPath, corner, tabs, activeId, activeWindowId, onSelectTab, mobile = false, showMaximize = false, isMaximized = false }, ref) => {
  const dock = reactHostPort.useContext(ModeDockContext);
  const modeDragActive = Boolean(dock?.dragState);
  const stackGloballyActive = Boolean(activeId && activeWindowId === activeId);
  const displayTabs = reactHostPort.useMemo(() => modeDockTabsWithInsertPreview(tabs, dock?.tabInsertPreview ?? null, stackPath, corner, dock?.draggedInsertTabs ?? []), [tabs, dock?.tabInsertPreview, modePathKey(stackPath), corner, dock?.draggedInsertTabs]);
  const tabRefs = reactHostPort.useRef(new Map<string, HTMLButtonElement>());
  const focusLabel = useLabel("ui.window.focus");
  const unfocusLabel = useLabel("ui.window.unfocus");
  const closeLabel = useLabel("ui.window.close");
  const tabsLabel = useLabel("ui.window.tabs");

  const focusTab = (index: number) => {
    const tab = tabs[(index + tabs.length) % tabs.length];
    if (!tab) return;
    tabRefs.current.get(tab.id)?.focus();
  };

  const onTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>, tabIndex: number, windowId: string) => {
    switch (event.key) {
      case "ArrowLeft":
        event.preventDefault();
        focusTab(tabIndex - 1);
        break;
      case "ArrowRight":
        event.preventDefault();
        focusTab(tabIndex + 1);
        break;
      case "Home":
        event.preventDefault();
        focusTab(0);
        break;
      case "End":
        event.preventDefault();
        focusTab(tabs.length - 1);
        break;
      case "Enter":
      case " ":
        event.preventDefault();
        onSelectTab(windowId);
        break;
    }
  };

  const renderGhostTab = (tab: { id: string; title: string; iconId: IconName }) => (
    <div data-slot="mode-dock-tab-insert-preview" data-shared-border-cell="" data-shared-border-state="active" {...dropPlaceAttributes("active")} className={modeDockTabInsertPreviewClass} aria-hidden>
      <div className={modeDockTabLabelClassName}>
        <Icon icon={tab.iconId} size="small" className="shrink-0" />
        <span data-slot="inline-label" className="truncate">
          {tab.title}
        </span>
      </div>
    </div>
  );

  const renderTab = (tab: (typeof tabs)[number], stackIndex: number) => {
    const tabActive = activeId === tab.id && stackGloballyActive;
    const tabWindowActive = activeWindowId === tab.id;
    const controlPath = modePathKey(stackPath) || "root";
    return (
      <div
        key={tab.id}
        {...tabs[stackIndex]?.dataAttributes}
        data-slot="mode-dock-tab"
        data-hover-scope
        data-window-id={tab.id}
        data-stack-active={activeId === tab.id ? "true" : undefined}
        data-active={activeWindowId === tab.id ? "true" : undefined}
        className={cn(
          "pointer-events-auto flex items-stretch",
          modeDockTabClassName,
          "max-w-none",
          tabActive ? modeDockActiveTabClass : modeDockInactiveTabClass,
          activeWindowId === tab.id && modeDockActiveTabFillClass,
        )}
      >
        <button
          type="button"
          id={modeDockTabDomId(stackPath, tab.id)}
          role="tab"
          aria-selected={activeId === tab.id}
          aria-controls={modeDockPanelDomId(stackPath)}
          tabIndex={activeId === tab.id ? 0 : -1}
          ref={(element) => {
            if (element) tabRefs.current.set(tab.id, element);
            else tabRefs.current.delete(tab.id);
          }}
          className={cn("flex min-w-0 max-w-[12rem] flex-1 items-center border-0 bg-transparent px-0 text-inherit", mobile && "min-h-[var(--layout-touch-min)] min-w-[var(--layout-touch-min)]")}
          onClick={() => onSelectTab(tab.id)}
          onKeyDown={(event) => onTabKeyDown(event, stackIndex, tab.id)}
          onPointerUp={(event) => {
            if (event.button !== 0) return;
            dock?.clearPendingDrag?.(event.pointerId);
          }}
        >
          <div className={modeDockTabLabelClassName}>
            <Icon icon={tab.iconId} size="small" className="shrink-0" />
            <span data-slot="inline-label" className="truncate">
              {tab.title}
            </span>
          </div>
        </button>
        {!mobile && showMaximize ? (
          <ChromeControlHint id={`framework.modeDock.${controlPath}.tab.${tab.id}.focus`} text={`${isMaximized ? unfocusLabel : focusLabel}: ${tab.title}`} always>
            <button
              type="button"
              data-slot="mode-dock-tab-focus"
              className={modeDockTabActionClass}
              onClick={(event) => {
                event.stopPropagation();
                dock?.activateWindow(tab.id);
                dock?.toggleMaximize(stackPath);
              }}
            >
              {isMaximized ? <Minimize2Icon className="size-small" /> : <Maximize2Icon className="size-small" />}
            </button>
          </ChromeControlHint>
        ) : null}
        {dock?.closable === false ? null : (
          <ChromeControlHint id={`framework.modeDock.${controlPath}.tab.${tab.id}.close`} text={`${closeLabel}: ${tab.title}`} always>
            <button
              type="button"
              data-slot="mode-dock-tab-close"
              className={cn(modeDockTabActionClass, mobile && "min-h-[var(--layout-touch-min)] min-w-[var(--layout-touch-min)]")}
              onClick={(event) => {
                event.stopPropagation();
                dock?.closeWindow(tab.id);
              }}
            >
              <CloseIcon className="size-small" />
            </button>
          </ChromeControlHint>
        )}
        <DragHandle labelId="ui.tree.drag.sort" subject={tab.title} onPointerDown={(event) => dock?.startTabDrag(tab.id, stackPath, stackIndex, tab.title, event)} onClick={(event) => event.stopPropagation()} emphasized={tabWindowActive} />
      </div>
    );
  };

  if (tabs.length === 0 && !modeDragActive && displayTabs.length === 0) return null;

  return (
    <div ref={ref} data-slot="mode-dock-tabs" data-corner={corner} {...dropPlaceAttributes(modeDragActive ? "available" : undefined)} className="relative flex min-w-0 items-stretch justify-start overflow-x-auto overflow-y-hidden">
      {tabs.length > 0 ? <div role="tablist" aria-label={tabsLabel} aria-owns={tabs.map((tab) => modeDockTabDomId(stackPath, tab.id)).join(" ")} className="pointer-events-none absolute inset-0" /> : null}
      {displayTabs.map((tab) =>
        tab.preview === "ghost" ? (
          <div key={`ghost-${tab.id}`}>{renderGhostTab(tab)}</div>
        ) : (
          renderTab(
            tab,
            tabs.findIndex((row) => row.id === tab.id),
          )
        ),
      )}
      {modeDragActive && tabs.length === 0 ? <div data-slot="mode-dock-corner-drop-pad" className="min-h-medium min-w-medium shrink-0" aria-hidden /> : null}
    </div>
  );
});

ModeDockTabBar.displayName = "ModeDockTabBar";

//#endregion 🧭️ModeDockTabBar

//#region 🧭️ModeDockStack

interface ModeDockStackProps {
  stackPath: WindowLayoutPath;
  node: WindowLayoutStackNode;
  windowsById: ReadonlyMap<string, ModeWindowDescriptor>;
  activeWindowId: string | null;
  /** 📲️ Skips the per-tab active-chrome grid (which sizes tab columns to their content and doesn't scroll) in favor of the plain scrollable tab strip, and drops the Focus control (windows always take the full space on mobile) so only Close stays reachable when many windows collapse into one mobile tab stack. Desktop also hides Focus when the canvas has only one window. */
  mobile?: boolean;
}

/** 🧭️ How far the top-left tab chips must step down to clear the navbar band painted over the first row of every stack that touches the top edge. Left under the band, Focus, Unfocus and Close of those windows were covered by the navbar controls and unreachable by pointer; the chips now start where the band ends (the window body follows the chips, which it already measures), while stacks below the band keep their own row. */
export function useNavbarBandShift(hostRef: React.RefObject<HTMLElement | null>): number {
  const [shift, setShift] = reactHostPort.useState(0);
  const active = reactHostPort.useRef<{ host: HTMLElement; stop: () => void } | null>(null);
  reactHostPort.useLayoutEffect(() => {
    const host = hostRef.current;
    if (active.current?.host === host) return;
    active.current?.stop();
    active.current = null;
    if (!host) { setShift(0); return; }
    const doc = host.ownerDocument, view = doc.defaultView;
    if (!view) return;
    let frame = 0;
    const selector = '[data-layout-band="start"]';
    let bands = [...doc.querySelectorAll<HTMLElement>(selector)];
    const measure = () => {
      frame = 0;
      const top = host.getBoundingClientRect().top;
      const bottom = Math.max(0, ...bands.map((band) => band.getBoundingClientRect().bottom));
      const next = top < bottom ? Math.ceil(bottom - top) : 0;
      setShift((previous) => previous === next ? previous : next);
    };
    const schedule = () => { if (!frame) frame = view.requestAnimationFrame(measure); };
    const resize = typeof ResizeObserver === "function" ? new ResizeObserver(schedule) : undefined;
    const observe = () => {
      const next = [...doc.querySelectorAll<HTMLElement>(selector)];
      for (const band of bands) if (!next.includes(band)) resize?.unobserve(band);
      for (const band of next) if (!bands.includes(band)) resize?.observe(band);
      bands = next;
    };
    const containsBand = (node: Node) => node instanceof view.Element && (node.matches(selector) || node.querySelector(selector) !== null || bands.some((band) => node.contains(band)));
    const mutation = new MutationObserver((records) => {
      const topology = records.some((record) => record.attributeName === "data-layout-band" || record.type === "childList" && [...record.addedNodes, ...record.removedNodes].some(containsBand));
      if (topology) observe();
      if (topology || records.some((record) => record.target.contains(host) || bands.some((band) => record.target.contains(band) || band.contains(record.target)))) schedule();
    });
    resize?.observe(host);
    bands.forEach((band) => resize?.observe(band));
    mutation.observe(doc.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["class", "style", "hidden", "data-layout-band"] });
    view.addEventListener("resize", schedule);
    doc.addEventListener("scroll", schedule, true);
    schedule();
    active.current = { host, stop: () => { if (frame) view.cancelAnimationFrame(frame); mutation.disconnect(); resize?.disconnect(); view.removeEventListener("resize", schedule); doc.removeEventListener("scroll", schedule, true); } };
  });
  reactHostPort.useLayoutEffect(() => () => { active.current?.stop(); active.current = null; }, []);
  return shift;
}

/** 🛟️ Keeps a stack's top-left tab chips (title, Focus, Close) clear of the anchored chrome panels that float over the canvas region (inline) and of the navbar band above it (block): the chips step past them instead of hiding under them. */
const ModeDockTabsClear: React.FC<{ readonly hostRef: React.RefObject<HTMLElement | null>; readonly children: React.ReactNode }> = ({ hostRef, children }) => {
  const affordanceRef = reactHostPort.useRef<HTMLDivElement>(null);
  const safeArea = useChromePanelSafeArea({ hostRef, affordanceRef, anchor: "top-left", yieldAxis: "inline" });
  const bandShift = useNavbarBandShift(hostRef);
  const style: React.CSSProperties | undefined = safeArea.inlinePx > 0 || bandShift > 0 ? { marginInlineStart: safeArea.inlinePx > 0 ? safeArea.inlinePx : undefined, marginBlockStart: bandShift > 0 ? bandShift : undefined } : undefined;
  return (
    <div ref={affordanceRef} data-slot="mode-dock-tabs-clear" data-safe-area-inline={safeArea.inlinePx || undefined} data-band-shift={bandShift || undefined} className="flex min-w-0" style={style}>
      {children}
    </div>
  );
};

/** 🪟️ The shown window of a stack. It renders when its own descriptor or its activity changed, not whenever the mode does. */
const StackWindow = React.memo(({ descriptor, active, onActivate }: { readonly descriptor: ModeWindowDescriptor; readonly active: boolean; readonly onActivate: (windowId: string) => void }) => {
  const { children, tabDataAttributes, ...windowProps } = descriptor;
  return (
    <Window {...windowProps} fill={descriptor.fill ?? true} active={active} onActivate={() => onActivate(descriptor.id)}>
      {children}
    </Window>
  );
});

export const ModeDockStack: React.FC<ModeDockStackProps> = ({ stackPath, node, windowsById, activeWindowId, mobile = false }) => {
  const dock = reactHostPort.useContext(ModeDockContext);
  const dockRef = reactHostPort.useRef(dock);
  dockRef.current = dock;
  const activate = reactHostPort.useCallback((windowId: string) => dockRef.current?.activateWindow(windowId), []);
  const stackRef = reactHostPort.useRef<HTMLDivElement>(null);
  const [, surfaceActiveProps] = useSurfaceActive(stackRef);
  const setStackNode = reactHostPort.useCallback((element: HTMLDivElement | null) => {
    stackRef.current = element;
  }, []);
  const cornerTabBarRefs = reactHostPort.useRef<Record<WindowStackCorner, HTMLDivElement | null>>({
    topLeft: null,
    topRight: null,
    bottomLeft: null,
    bottomRight: null,
  });
  const bodyRef = reactHostPort.useRef<HTMLDivElement>(null);
  const activeId = node.activeWindowId ?? (node.children[0] && windowIdOf(node.children[0]));
  const byCorner = modeStackTabsByCorner(node.children);
  const dragActive = Boolean(dock?.dragState);
  const isMaximized = dock?.maximizedStackPath != null && modePathKey(dock.maximizedStackPath) === modePathKey(stackPath);
  const showMaximize = !mobile && Boolean(dock?.canMaximize);

  const mapCornerTabs = (corner: WindowStackCorner) =>
    byCorner[corner].map((child) => {
      const id = windowIdOf(child);
      const descriptor = windowsById.get(id);
      return { id, title: child.title ?? descriptor?.title ?? id, iconId: descriptor?.iconId ?? "app-window", dataAttributes: descriptor?.tabDataAttributes };
    });

  reactHostPort.useLayoutEffect(() => {
    for (const corner of WINDOW_STACK_CORNERS) {
      dock?.registerStackDropTargets(stackPath, corner, cornerTabBarRefs.current[corner], stackRef.current);
    }
    return () => {
      for (const corner of WINDOW_STACK_CORNERS) {
        dock?.registerStackDropTargets(stackPath, corner, null, null);
      }
    };
  }, [dock, modePathKey(stackPath), node.children.length, dragActive, byCorner.topLeft.length, byCorner.topRight.length, byCorner.bottomLeft.length, byCorner.bottomRight.length]);

  const activeDescriptor = activeId ? windowsById.get(activeId) : undefined;

  const renderCornerBar = (corner: WindowStackCorner) => {
    const tabs = mapCornerTabs(corner);
    if (tabs.length === 0 && !dragActive) return undefined;
    return (
      <ModeDockTabBar
        ref={(element) => {
          cornerTabBarRefs.current[corner] = element;
        }}
        stackPath={stackPath}
        corner={corner}
        tabs={tabs}
        activeId={activeId}
        activeWindowId={activeWindowId}
        onSelectTab={(windowId) => dock?.activateWindow(windowId)}
        mobile={mobile}
        showMaximize={showMaximize}
        isMaximized={isMaximized}
      />
    );
  };

  const topLeftBar = renderCornerBar("topLeft");

  const stackBody = (
    <div
      id={modeDockPanelDomId(stackPath)}
      role="tabpanel"
      aria-labelledby={activeId ? modeDockTabDomId(stackPath, activeId) : undefined}
      tabIndex={0}
      data-dock-window-host=""
      className="flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden"
    >
      {activeDescriptor
        ? <StackWindow descriptor={activeDescriptor} active={activeWindowId === activeId} onActivate={activate} />
        : null}
    </div>
  );

  return (
    <SurfaceScope level="window">
      <WindowChrome
        ref={setStackNode}
        active={Boolean(activeId && activeWindowId === activeId)}
        level="window"
        stackSlot="mode-dock-stack"
        capSlot="mode-dock-tabbar"
        bodySlot="mode-dock-stack-body"
        chipSlot="mode-dock-tab-cap"
        controlsSlot="mode-dock-controls-cap"
        frameBorderSlot="mode-dock-frame-border"
        bodyRef={bodyRef}
        stackBindProps={surfaceActiveProps}
        stackDataAttrs={{ "data-stack-path": modePathKey(stackPath) }}
        stackClassName="relative z-window h-full min-h-0 w-full min-w-0 overflow-hidden bg-transparent"
        bodyClassName="pointer-events-auto flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden p-0"
        bodySurfaceFill="surface"
        titleChips={topLeftBar && <ModeDockTabsClear hostRef={stackRef}>{topLeftBar}</ModeDockTabsClear>}
        capRightChips={renderCornerBar("topRight")}
        footerLeftChips={renderCornerBar("bottomLeft")}
        footerRightChips={renderCornerBar("bottomRight")}
        body={stackBody}
      />
    </SurfaceScope>
  );
};

//#endregion 🧭️ModeDockStack

export interface ModeRenderContext {
  windowsById: ReadonlyMap<string, ModeWindowDescriptor>;
  activeWindowId: string | null;
  onAxisLayoutChanged: (axisPath: WindowLayoutPath, sizes: Record<string, number>) => void;
  onJoinCornerResize: ResizableJoinCornerResizeHandler;
  registerAxisGroup: (axisPath: WindowLayoutPath, group: ResizableGroupHandle | null) => void;
  registerAxisElement: (axisPath: WindowLayoutPath, element: HTMLDivElement | null) => void;
}

interface ModeRenderParentAxis {
  path: WindowLayoutPath;
  axis: WindowLayoutAxis;
  panelIndex: number;
}

export function renderModeDockNode(node: WindowLayoutPanel, path: WindowLayoutPath, ctx: ModeRenderContext, parentAxis?: ModeRenderParentAxis): React.ReactNode {
  if (node.kind === "stack") {
    return <ModeDockStack key={modePathKey(path) || "root-stack"} stackPath={path} node={node} windowsById={ctx.windowsById} activeWindowId={ctx.activeWindowId} />;
  }
  const orientation = node.axis;
  const childCount = node.children.length;
  const rawSizes = node.children.map((child) => child.size);
  const hasAllDefinedSizes = rawSizes.length === childCount && rawSizes.every((s) => typeof s === "number" && s > 0);
  let sizeList: number[];
  if (hasAllDefinedSizes) {
    const sum = (rawSizes as number[]).reduce((a, b) => a + b, 0);
    if (Math.abs(sum - 1) < 0.0001 && sum > 0) {
      sizeList = (rawSizes as number[]).map((s) => s * 100);
    } else if (sum > 0) {
      sizeList = (rawSizes as number[]).map((s) => (s / sum) * 100);
    } else {
      sizeList = node.children.map(() => 100 / childCount);
    }
  } else {
    sizeList = node.children.map(() => 100 / childCount);
  }
  if (sizeList.length !== childCount) {
    sizeList = node.children.map(() => 100 / childCount);
  }
  const defaultLayout: Record<string, number> = {};
  const panels: React.ReactNode[] = [];
  node.children.forEach((child, index) => {
    const childPath = [...path, index];
    const childKey = modePathKey(childPath);
    const size = sizeList[index] ?? 100 / childCount;
    defaultLayout[childKey] = size;
    if (index > 0) {
      const prevChild = node.children[index - 1]!;
      const joinCorners = [...modeJoinCornerSpecsForSeparator(path, node.axis, index, prevChild, child), ...(parentAxis ? modeJoinCornerSpecsForCrossSeparator(path, node.axis, index, parentAxis) : [])];
      panels.push(<ResizableHandle key={`sep-${childKey}`} joinCorners={joinCorners} onJoinCornerResize={ctx.onJoinCornerResize} orientation={orientation} />);
    }
    panels.push(
      <ResizablePanel key={childKey} id={childKey} defaultSize={size} minSize={8} className="box-border min-h-0 min-w-0 overflow-hidden">
        {renderModeDockNode(child, childPath, ctx, { path, axis: node.axis, panelIndex: index })}
      </ResizablePanel>,
    );
  });
  const axisIdentity = `${modePathKey(path) || "root"}-n${childCount}-${sizeList.map((s) => Math.round(s)).join(".")}`;
  return (
    <ResizablePanelGroup
      key={`root-axis-${axisIdentity}`}
      id={`mode-axis-${axisIdentity}`}
      elementRef={(element) => ctx.registerAxisElement(path, element)}
      groupRef={(group) => ctx.registerAxisGroup(path, group)}
      orientation={orientation}
      defaultLayout={defaultLayout}
      onLayoutChanged={(sizes) => ctx.onAxisLayoutChanged(path, sizes)}
      className="h-full min-h-0 w-full min-w-0"
    >
      {panels}
    </ResizablePanelGroup>
  );
}

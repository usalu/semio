/** 🪟️ Panel exclusivity of the shell's anchored panels: opening a panel closes the open panels on its edge whose span would overlap it, in the same step, and Escape closes the one opened last. The geometric rule is `appPanelsToCloseV1` of `@semio-tech/ui-react`, shared with the window panes. */
import { useCallback, useEffect, useLayoutEffect, useRef, type Dispatch } from "../../⚛️react-port/🟦️.ts";
import { ANCHORS, ESCAPE_RANK_PANEL_V1, ESCAPE_RANK_PANE_V1, shellOwnsInputV1, registerEscapeSurfaceV1, appPanelEscapeTargetV1, appPanelSpanV1, appPanelsToCloseV1, type Anchor } from "@semio-tech/ui-react";
import { keyboardStepBackV1 } from "../../../../../../../../🔨️modules/🖱️ui/🔨️modules/⌨️keyboard-areas/🟦️.ts";
import type { ShellAction } from "../../🐚️Shell/🎛️shell-actions/🟦️.ts";
import { resolveUpdatable } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";

/** 📐️ What the open transition knows about the host row and the panels. */
export type PanelOpenGeometryV1 = {
  readonly host: { readonly leftPx: number; readonly widthPx: number };
  readonly visible: Readonly<Record<Anchor, boolean>>;
  readonly measuredWidthPx: Readonly<Partial<Record<Anchor, number>>>;
  readonly requestedWidthPx: Readonly<Record<Anchor, number>>;
  readonly lastWidthPx: Readonly<Partial<Record<Anchor, number>>>;
};

/** 🚪️ The anchors an action that opens `anchor` closes alongside: the width of the panel about to render is its last measured width, else its requested width capped to the 45% viewport fraction. */
export function panelOpenClosesV1(anchor: Anchor, geometry: PanelOpenGeometryV1): readonly Anchor[] {
  const { host } = geometry;
  const opening = appPanelSpanV1(anchor, geometry.lastWidthPx[anchor] ?? Math.min(geometry.requestedWidthPx[anchor], host.widthPx * 0.45), host.leftPx, host.widthPx);
  const open = ANCHORS.filter((other) => other !== anchor && geometry.visible[other] && geometry.measuredWidthPx[other] !== undefined).map((other) => appPanelSpanV1(other, geometry.measuredWidthPx[other]!, host.leftPx, host.widthPx));
  return appPanelsToCloseV1(opening, open);
}

/** 🔭️ The anchored panels the DOM currently paints, with their measured widths, keyed by anchor. */
export function measureOpenPanelWidthsV1(root: HTMLElement): Partial<Record<Anchor, number>> {
  const widths: Partial<Record<Anchor, number>> = {};
  for (const element of root.querySelectorAll<HTMLElement>('[data-slot="panel"][data-panel-visible="true"][data-anchor]')) {
    if (shellOwnsInputV1(root, element)) widths[element.dataset.anchor as Anchor] = element.getBoundingClientRect().width;
  }
  return widths;
}

type PanelsState = Readonly<Record<Anchor, { readonly visible: boolean; readonly size: number }>>;

/** ⚡️ Wraps the shell dispatch so a `SET_PANEL_VISIBLE` that opens a panel first emits the closes of the overlapping sibling panels, and tracks the open order Escape reads. While `selectionPending` answers true Escape belongs to `clearSelection` (a docked panel is not a dismissable layer, so it never takes the key from a selection). */
export function useExclusivePanelDispatchV1(dispatch: Dispatch<ShellAction>, panels: PanelsState, root: () => HTMLElement | null, selectionPending: () => boolean = () => false, readPanels?: () => PanelsState): Dispatch<ShellAction> {
  const selectionPendingRef = useRef(selectionPending);
  selectionPendingRef.current = selectionPending;
  const panelsSourceRef = useRef(readPanels);
  panelsSourceRef.current = readPanels;
  const panelsRef = useRef(panels);
  panelsRef.current = panels;
  const rootRef = useRef(root);
  rootRef.current = root;
  const lastWidthRef = useRef<Partial<Record<Anchor, number>>>({});
  const openOrderRef = useRef<Anchor[]>([]);
  const dispatchRef = useRef(dispatch);
  dispatchRef.current = dispatch;
  const exclusiveDispatch = useCallback((action: ShellAction) => {
    if (action.type !== "SET_PANEL_VISIBLE") return dispatchRef.current(action);
    const current = panelsSourceRef.current?.() ?? panelsRef.current;
    const shell = rootRef.current();
    const measured = shell ? measureOpenPanelWidthsV1(shell) : {};
    Object.assign(lastWidthRef.current, measured);
    const opens = resolveUpdatable(action.value, current[action.anchor].visible);
    const order = openOrderRef.current.filter((anchor) => anchor !== action.anchor);
    if (opens && !current[action.anchor].visible && shell) {
      const rect = shell.getBoundingClientRect();
      const visible = Object.fromEntries(ANCHORS.map((anchor) => [anchor, current[anchor].visible])) as Record<Anchor, boolean>;
      const requestedWidthPx = Object.fromEntries(ANCHORS.map((anchor) => [anchor, current[anchor].size])) as Record<Anchor, number>;
      const closes = panelOpenClosesV1(action.anchor, { host: { leftPx: rect.left, widthPx: rect.width }, visible, measuredWidthPx: measured, requestedWidthPx, lastWidthPx: lastWidthRef.current });
      for (const anchor of closes) dispatchRef.current({ type: "SET_PANEL_VISIBLE", anchor, value: false });
      openOrderRef.current = [...order.filter((anchor) => !closes.includes(anchor)), action.anchor];
    } else openOrderRef.current = opens ? [...order, action.anchor] : order;
    dispatchRef.current(action);
  }, []);
  useEffect(() => {
    const open = openOrderRef.current.filter((anchor) => panels[anchor].visible);
    openOrderRef.current = [...open, ...ANCHORS.filter((anchor) => panels[anchor].visible && !open.includes(anchor))];
  }, [panels]);
  const previousVisibleRef = useRef<ReadonlySet<Anchor>>(new Set());
  useLayoutEffect(() => {
    const shell = rootRef.current();
    const visible = new Set(ANCHORS.filter((anchor) => panels[anchor].visible));
    const opened = openOrderRef.current.filter((anchor) => visible.has(anchor) && !previousVisibleRef.current.has(anchor));
    previousVisibleRef.current = visible;
    if (!shell || opened.length === 0) return;
    const rect = shell.getBoundingClientRect();
    const measured = measureOpenPanelWidthsV1(shell);
    Object.assign(lastWidthRef.current, measured);
    const requestedWidthPx = Object.fromEntries(ANCHORS.map((anchor) => [anchor, panels[anchor].size])) as Record<Anchor, number>;
    const gone = new Set<Anchor>();
    for (const anchor of opened) {
      if (gone.has(anchor)) continue;
      const open = Object.fromEntries(ANCHORS.map((other) => [other, visible.has(other) && !gone.has(other)])) as Record<Anchor, boolean>;
      for (const closed of panelOpenClosesV1(anchor, { host: { leftPx: rect.left, widthPx: rect.width }, visible: open, measuredWidthPx: measured, requestedWidthPx, lastWidthPx: measured })) {
        gone.add(closed);
        dispatchRef.current({ type: "SET_PANEL_VISIBLE", anchor: closed, value: false });
      }
    }
    if (gone.size > 0) openOrderRef.current = openOrderRef.current.filter((anchor) => !gone.has(anchor));
  }, [panels]);
  const lastCanvasRef = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const remember = (event: FocusEvent): void => {
      if (shellOwnsInputV1(rootRef.current(), event.target) && event.target instanceof HTMLElement && event.target.matches('[role="application"]')) lastCanvasRef.current = event.target;
    };
    document.addEventListener("focusin", remember);
    return () => document.removeEventListener("focusin", remember);
  }, []);
  useEffect(() => {
    const reached = (event: KeyboardEvent): HTMLElement | null => {
      const shell = rootRef.current();
      if (!shell || event.defaultPrevented || selectionPendingRef.current()) return null;
      return shellOwnsInputV1(shell, event.target) ? shell : null;
    };
    const releaseSteps = registerEscapeSurfaceV1(ESCAPE_RANK_PANE_V1 + 0.5, (event) => {
      const shell = reached(event);
      return shell !== null && keyboardStepBackV1(shell, event.target, lastCanvasRef.current);
    });
    const releasePanels = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, (event) => {
      if (!reached(event)) return false;
      const target = appPanelEscapeTargetV1(openOrderRef.current, (anchor) => (panelsSourceRef.current?.() ?? panelsRef.current)[anchor].visible);
      if (target === null) return false;
      exclusiveDispatch({ type: "SET_PANEL_VISIBLE", anchor: target, value: false });
      return true;
    });
    return () => {
      releaseSteps();
      releasePanels();
    };
  }, [exclusiveDispatch]);
  return exclusiveDispatch;
}

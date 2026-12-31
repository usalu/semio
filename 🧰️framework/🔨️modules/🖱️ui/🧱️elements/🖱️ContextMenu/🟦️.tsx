// #region 🧲️Header
// 💻️ framework/ui/elements/🖱️ContextMenu/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

import * as React from "react";
import { revealScrollTarget } from "../📜️Scrollable/focus.ts";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import type { UiLabel } from "../🎗️UiLabel/🟦️.tsx";
import type { IconSource } from "../🔣️Icons/🟦️.tsx";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import { useShellFloatingSurfaceHost } from "../🐚️ShellScope/🟦️.tsx";
import { useFlow } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { ContextMenuChrome, ContextMenuWingFrame, MenuSurfaceContext } from "./🥣️chrome/🟦️.tsx";
import { createDOMEventBinding, isControlActivationClick, isPlainActivationKey } from "../../🔨️modules/👂️dom-event-binding/🟦️.ts";
import { type ContextMenuItem, renderPortalInto } from "./🎨️item-render/🟦️.tsx";
import { contextMenuHoverEndItem, contextMenuHoverItem, contextMenuItemAtPath, contextMenuNavigationFromKey, contextMenuOpenSubmenuPath, contextMenuPathForOrdinal, contextMenuPathKey, contextMenuPathsEqual, refreshContextMenuPath, findContextMenuCheckedPath, isContextMenuEditableKeyTarget, moveContextMenuActivePath } from "./🧭️navigation/🟦️.tsx";
import { CONTEXT_MENU_NO_WINGS, type ContextMenuWingPlacement, type FixedContextMenuRenderOptions, contextMenuSubmenuPlacement, contextMenuWingPlacementsEqual, contextMenuOpenWings, renderFixedContextMenuItems } from "./🪜️submenu/🟦️.tsx";
import { buildTextSelectionContextMenuItems, copyDomTextSelection, cutDomTextSelection, isDomTextEditableTarget, isPointerEventOnDomTextSelection, pasteDomTextSelection, readDomTextSelection, selectAllDomText } from "./📝️text-selection/🟦️.ts";

export { ContextMenuTriggerButton, contextMenuAnchorPointV1, dispatchContextMenuAtV1, type ContextMenuTriggerButtonProps } from "./🔘️trigger/🟦️.tsx";
export { createDOMEventBinding, type DOMListenerTarget } from "../../🔨️modules/👂️dom-event-binding/🟦️.ts";

export interface ContextMenuProps {
  items?: readonly ContextMenuItem[];
  children: React.ReactNode;
  /** 🪟️ Title chip on the window-chrome chip row. */
  title: UiLabel;
  /** 🖼️ Catalog icon shown in the title chip before the title. */
  titleIcon?: IconSource;
}

/**
 * 👆️ Right-click host: always suppresses the native menu; opens the shared viewport-fixed menu only when `items` is non-empty.
 **/
export const ContextMenu: React.FC<ContextMenuProps> = ({ items, children, title, titleIcon = "list" }) => {
  const [open, setOpen] = reactHostPort.useState(false);
  const [point, setPoint] = reactHostPort.useState<{ x: number; y: number } | null>(null);
  const hasItems = !!items?.length;
  const host = (
    <div
      className="contents"
      onContextMenu={(event) => {
        event.preventDefault();
        if (!hasItems) {
          return;
        }
        event.stopPropagation();
        setPoint({ x: event.clientX, y: event.clientY });
        setOpen(true);
      }}
    >
      {children}
    </div>
  );
  if (!hasItems) {
    return host;
  }
  return (
    <>
      {host}
      <ContextMenuController open={open} position={point} items={items} onOpenChange={setOpen} title={title} titleIcon={titleIcon} />
    </>
  );
};

let nextWindowFocusOwner = 0;

/** 📏️ How far beside a finger a menu opens, so that it does not lie under the press that asked for it. */
export const CONTEXT_MENU_TOUCH_GUARD_PX = 24;

let pressedByTouch = false;
if (typeof window !== "undefined") window.addEventListener("pointerdown", (event) => { pressedByTouch = event.pointerType === "touch"; }, true);

export interface ContextMenuControllerProps {
  menuId?: string;
  open: boolean;
  position: { x: number; y: number } | null;
  items: readonly ContextMenuItem[];
  onOpenChange: (open: boolean) => void;
  /** 🏷️ Title chip on the window-chrome chip row. */
  title: UiLabel;
  /** 📚️ Catalog icon in the title chip. */
  titleIcon?: IconSource;
  /** 🍔️ Opens below `position` with no title chip, for a menu that hangs from a bar whose button already names it. */
  under?: boolean;
  /** ☑️ When false, selecting a row does not dismiss — the row action owns closing (e.g. acceptSuggestion). Outside pointer / Escape still dismiss. Default true. */
  closeOnSelect?: boolean;
  focusOwnerRef?: React.RefObject<HTMLElement | null>;
}

/** 🖱️ True when a pointer event targets any open context menu surface (including sibling menus from split world panes). */
export function isContextMenuPointerTarget(target: EventTarget | null): boolean {
  return Boolean(target instanceof Element && target.closest('[role="menu"]'));
}

/** ⌨️ Maps a keydown key to a context-menu digit shortcut (`1`–`9`), if any. */
export function contextMenuDigitFromKey(key: string): string | undefined {
  return key.length === 1 && key >= "1" && key <= "9" ? key : undefined;
}

/** 🔎️ Finds the first enabled top-level row marked `checked`. */
export function findCheckedContextMenuItem(items: readonly ContextMenuItem[]): ContextMenuItem | undefined {
  const path = findContextMenuCheckedPath(items);
  return path ? contextMenuItemAtPath(items, path) : undefined;
}

/**
 * 🧩️ Controlled right-click menu whose title chip bottom-left anchors at viewport coordinates (puzzle 2d canvas bridge), keeping the first row beside the pointer. Portals to the owning shell's floating layer (or `document.body` standalone) for unclipped `fixed` placement; outside-dismiss uses a `window` capture listener (same as {@link CanvasPickMenu}) so a canvas `stopImmediatePropagation` on pointer-down cannot swallow the bubble phase and leave the menu stuck open.
 **/
export const ContextMenuController: React.FC<ContextMenuControllerProps> = ({ menuId, open, position, items, onOpenChange, title, titleIcon = "list", closeOnSelect = true, focusOwnerRef, under = false }) => {
  const top = (y: number): string => (under ? `${y}px` : `calc(${y}px - var(--chip-row-height))`);
  const close = reactHostPort.useCallback(() => onOpenChange(false), [onOpenChange]);
  const floatingHost = useShellFloatingSurfaceHost();
  const flow = useFlow();
  const menuRef = reactHostPort.useRef<HTMLDivElement | null>(null);
  const chromeRef = reactHostPort.useRef<HTMLDivElement | null>(null);
  const [wingPlacements, setWingPlacements] = reactHostPort.useState<ReadonlyMap<string, ContextMenuWingPlacement>>(() => new Map());
  const itemsRef = reactHostPort.useRef(items);
  itemsRef.current = items;
  /** 👆️ The release of the press that opened the menu (a long press, a held button) raises a click on whatever row lies there; only a press that began on the open menu chooses. */
  const pressedOnMenu = reactHostPort.useRef(false);
  reactHostPort.useLayoutEffect(() => { pressedOnMenu.current = false; }, [open, position?.x, position?.y]);
  /** ⌨️ Those compatibility events arrive with no pointer press of their own; their `mousedown` must not take the focus out of the menu. */
  reactHostPort.useEffect(() => {
    if (!open) return undefined;
    let pressed = false;
    const bindings = createDOMEventBinding();
    bindings.listen(window, "pointerdown", () => { pressed = true; }, true);
    bindings.listen(window, "mousedown", (event: MouseEvent) => { if (!pressed) event.preventDefault(); }, true);
    return () => bindings.dispose();
  }, [open, position?.x, position?.y]);
  const accepts = reactHostPort.useCallback((event: MouseEvent) => isControlActivationClick(event) && (event.detail === 0 || pressedOnMenu.current), []);
  const visible = open && !!position && items.length > 0;
  const [selection, setSelection] = reactHostPort.useState(() => ({ items, visible, path: visible ? findContextMenuCheckedPath(items) ?? [] : [], collapsed: false }));
  if (selection.items !== items || selection.visible !== visible) {
    const path = !visible ? [] : !selection.visible ? findContextMenuCheckedPath(items) ?? [] : refreshContextMenuPath(selection.items, items, selection.path);
    setSelection({ items, visible, path: contextMenuPathsEqual(path, selection.path) ? selection.path : path, collapsed: selection.collapsed && visible });
  }
  const activePath = selection.path;
  const submenuCollapsedAt = selection.collapsed ? activePath : null;
  const keyboardFocus = reactHostPort.useRef(false);
  const focusRequested = reactHostPort.useRef(true);
  const activePathRef = reactHostPort.useRef(activePath);
  activePathRef.current = activePath;
  const previousHoverItemRef = reactHostPort.useRef<ContextMenuItem | undefined>(undefined);
  const rowNodesRef = reactHostPort.useRef<Map<string, HTMLElement>>(new Map());
  const registerRow = reactHostPort.useCallback((pathKey: string, node: HTMLElement | null): void => {
    if (node) {
      rowNodesRef.current.set(pathKey, node);
      return;
    }
    rowNodesRef.current.delete(pathKey);
  }, []);
  const surface = reactHostPort.useContext(MenuSurfaceContext);
  const menuOwner = reactHostPort.useCallback(() => focusOwnerRef?.current?.closest<HTMLElement>("[data-window-focus-boundary]") ?? surface?.ref.current ?? null, [focusOwnerRef, surface]);
  const portalRef = reactHostPort.useRef<HTMLDivElement | null>(null);
  const portalOwner = reactHostPort.useCallback((node: HTMLDivElement | null) => {
    portalRef.current = node;
    if (!node) return;
    const pane = menuOwner();
    if (!pane) return;
    const inherited = pane.closest<HTMLElement>("[data-window-focus-portal-owner]")?.dataset.windowFocusPortalOwner;
    const owner = inherited ?? pane.dataset.windowFocusOwner ?? `menu-owner-${++nextWindowFocusOwner}`;
    if (!inherited) pane.dataset.windowFocusOwner = owner;
    node.dataset.windowFocusPortalOwner = owner;
  }, [menuOwner]);
  reactHostPort.useLayoutEffect(() => {
    if (!open) {
      return undefined;
    }
    const portal = portalRef.current;
    const doc = portal?.ownerDocument;
    const previous = doc?.activeElement;
    if (!doc || !portal || !(previous instanceof HTMLElement)) return;
    return () => {
      if (previous.isConnected && (doc.activeElement === doc.body || portal.contains(doc.activeElement))) previous.focus({ preventScroll: true });
    };
  }, [open]);
  reactHostPort.useLayoutEffect(() => {
    if (!visible) {
      keyboardFocus.current = false;
      focusRequested.current = true;
      return;
    }
    const portal = portalRef.current;
    const doc = portal?.ownerDocument;
    if (!focusRequested.current && portal && doc && doc.activeElement !== doc.body && !portal.contains(doc.activeElement)) return;
    focusRequested.current = false;
    const node = activePath.length ? rowNodesRef.current.get(contextMenuPathKey(activePath)) : undefined;
    (node ?? menuRef.current)?.focus({ preventScroll: true });
    if (!node) return;
    const levels = activePath.flatMap((_, index) => {
      const row = rowNodesRef.current.get(contextMenuPathKey(activePath.slice(0, index + 1)));
      const view = row?.closest<HTMLElement>("[data-context-menu-scroll]");
      return row && view ? [{ row, view }] : [];
    });
    const reveal = () => {
      if (node.ownerDocument.activeElement !== node) return;
      for (const { row, view } of levels) revealScrollTarget(view, row);
    };
    reveal();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(reveal);
    for (const { row, view } of levels) {
      observer.observe(view);
      observer.observe(row);
    }
    return () => observer.disconnect();
  }, [visible, activePath]);
  const preview = reactHostPort.useCallback((item?: ContextMenuItem) => {
    const previous = previousHoverItemRef.current;
    if (previous !== item) {
      previousHoverItemRef.current = item;
      contextMenuHoverEndItem(previous);
      contextMenuHoverItem(item);
    }
    return () => previousHoverItemRef.current === item;
  }, []);
  const endPreview = reactHostPort.useCallback((item: ContextMenuItem) => {
    if (previousHoverItemRef.current === item) preview();
  }, [preview]);
  reactHostPort.useLayoutEffect(() => () => { preview(); }, [visible, preview]);
  reactHostPort.useLayoutEffect(() => {
    const current = previousHoverItemRef.current;
    if (!current) return;
    const active = contextMenuItemAtPath(items, activePath);
    if (current.id === active?.id) previousHoverItemRef.current = active;
    else preview();
  }, [items, activePath, preview]);
  const applyActivePath = reactHostPort.useCallback((nextPath: number[], collapseSubmenuAt: readonly number[] | null = null) => {
    const root = itemsRef.current;
    preview(contextMenuItemAtPath(root, nextPath));
    focusRequested.current = true;
    setSelection({ items: root, visible: true, path: nextPath, collapsed: collapseSubmenuAt !== null });
  }, [preview]);
  reactHostPort.useEffect(() => {
    if (!open || !items.length || !position) {
      return undefined;
    }
    let armed = false;
    const armTimer = window.setTimeout(() => {
      armed = true;
    }, 0);
    const handlePointerDown = (event: PointerEvent): void => {
      if (isContextMenuPointerTarget(event.target)) {
        pressedOnMenu.current = true;
        return;
      }
      if (!armed) return;
      onOpenChange(false);
    };
    const handleKeyDown = (event: KeyboardEvent): void => {
      const portal = portalRef.current;
      if (!portal || event.defaultPrevented || event.isComposing || event.ctrlKey || event.metaKey || event.altKey || (event.shiftKey && (event.key === "ArrowLeft" || event.key === "ArrowRight"))) return;
      if (event.shiftKey && event.key !== "Tab") return;
      const doc = portal.ownerDocument;
      const origin = event.target instanceof Element && event.target !== doc.body && event.target !== doc.documentElement ? event.target : doc.activeElement;
      if (!origin || !portal.contains(origin) || isContextMenuEditableKeyTarget(origin)) return;
      const root = itemsRef.current;
      const row = origin.closest("[data-context-menu-path]")?.getAttribute("data-context-menu-path");
      const path = row && rowNodesRef.current.get(row)?.contains(origin) ? row.split(".").map(Number) : activePathRef.current;
      const focusRow = (next: number[]) => {
        keyboardFocus.current = true;
        applyActivePath(next, next);
      };
      const direction = contextMenuNavigationFromKey(event.key);
      if (event.key === "Tab") {
        event.preventDefault();
        event.stopPropagation();
        onOpenChange(false);
        return;
      }
      if (direction === "escape") {
        event.preventDefault();
        event.stopPropagation();
        if (path.length > 1) {
          focusRow(path.slice(0, -1));
          return;
        }
        onOpenChange(false);
        return;
      }
      const digit = contextMenuDigitFromKey(event.key);
      if (digit) {
        const ordinal = Number(digit);
        const nextPath = contextMenuPathForOrdinal(root, path, ordinal);
        if (!nextPath) {
          return;
        }
        event.preventDefault();
        event.stopPropagation();
        focusRow(nextPath);
        return;
      }
      if (!direction) {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      if (direction === "up" || direction === "down" || direction === "home" || direction === "end") {
        focusRow(moveContextMenuActivePath(root, path, direction));
        return;
      }
      if (direction === "left") {
        if (path.length > 1) {
          focusRow(path.slice(0, -1));
        }
        return;
      }
      if (direction === "right") {
        const opened = contextMenuOpenSubmenuPath(root, path);
        if (opened) {
          focusRow(opened);
        }
        return;
      }
      if (direction === "activate") {
        const activeItem = path.length ? contextMenuItemAtPath(root, path) : undefined;
        if (!activeItem || activeItem.disabled) {
          return;
        }
        if (activeItem.children?.length) {
          const opened = contextMenuOpenSubmenuPath(root, path);
          if (opened) {
            focusRow(opened);
          }
          return;
        }
        activeItem.onSelect?.(new Event("select"));
        if (closeOnSelect) {
          close();
        }
      }
    };
    const bindings = createDOMEventBinding();
    bindings.listen(window, "pointerdown", handlePointerDown, true);
    bindings.listen(window, "keydown", handleKeyDown, false);
    return () => {
      window.clearTimeout(armTimer);
      bindings.dispose();
    };
  }, [applyActivePath, close, closeOnSelect, items.length, onOpenChange, open, position?.x, position?.y]);
  const wings = reactHostPort.useMemo(() => (open ? contextMenuOpenWings(items, activePath, submenuCollapsedAt) : CONTEXT_MENU_NO_WINGS), [open, activePath, items, submenuCollapsedAt]);
  reactHostPort.useLayoutEffect(() => {
    const chrome = chromeRef.current;
    if (!open || !position || !chrome) return;
    const frames = wings.map((wing) => {
      const key = contextMenuPathKey(wing.parentPath);
      return { key, node: portalRef.current?.querySelector<HTMLElement>(`[data-context-menu-submenu-of="${key}"]`) };
    });
    const measure = (): void => {
      const guard = pressedByTouch && !under ? CONTEXT_MENU_TOUCH_GUARD_PX : 0;
      chrome.style.left = `${position.x + guard}px`;
      chrome.style.top = top(position.y);
      if (guard && chrome.getBoundingClientRect().right > window.innerWidth) chrome.style.left = `${position.x - guard - chrome.getBoundingClientRect().width}px`;
      const rect = chrome.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        chrome.style.left = `${Math.min(Math.max(rect.left, 0), Math.max(0, window.innerWidth - rect.width))}px`;
        chrome.style.top = `${Math.min(Math.max(rect.top, 0), Math.max(0, window.innerHeight - rect.height))}px`;
      }
      const viewport = { width: window.innerWidth, height: window.innerHeight };
      const next = new Map<string, ContextMenuWingPlacement>();
      let parentRect = chrome.getBoundingClientRect();
      for (const { key, node } of frames) {
        const anchor = rowNodesRef.current.get(key);
        if (!node || !anchor) continue;
        const own = node.getBoundingClientRect();
        const first = node.querySelector<HTMLElement>('[role="menuitem"], [role="menuitemcheckbox"]');
        const inset = first ? first.getBoundingClientRect().top - own.top : 0;
        const placed = contextMenuSubmenuPlacement({ anchor: { left: parentRect.left, right: parentRect.right, top: anchor.getBoundingClientRect().top - inset }, panel: { width: own.width, height: own.height }, viewport });
        node.style.left = `${placed.left}px`;
        node.style.top = `${placed.top}px`;
        next.set(key, { left: placed.left, top: placed.top });
        parentRect = node.getBoundingClientRect();
      }
      setWingPlacements((previous) => (contextMenuWingPlacementsEqual(previous, next) ? previous : next));
    };
    measure();
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    observer?.observe(chrome);
    for (const { key, node } of frames) {
      if (node) observer?.observe(node);
      const anchor = rowNodesRef.current.get(key);
      if (anchor) observer?.observe(anchor);
    }
    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, true);
    return () => {
      observer?.disconnect();
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure, true);
    };
  }, [wings, open, position?.x, position?.y, floatingHost]);
  if (!items.length) {
    return null;
  }
  if (!open || !position) {
    return null;
  }
  const scrollClass = "w-full min-w-0 overflow-auto overscroll-contain";
  const renderOptions: FixedContextMenuRenderOptions = {
    rootItems: items,
    menuOwner,
    keyboardFocus,
    activePath,
    submenuCollapsedAt,
    setActivePath: applyActivePath,
    preview,
    endPreview,
    onClose: closeOnSelect ? close : () => undefined,
    registerRow,
    accepts,
  };
  return renderPortalInto(
    <div
      ref={portalOwner}
      data-window-focus-owner={surface?.id}
      style={{ display: "contents" }}
      onPointerDown={(event) => event.stopPropagation()}
      onPointerMove={(event) => event.stopPropagation()}
      onPointerUp={(event) => event.stopPropagation()}
      onPointerCancel={(event) => event.stopPropagation()}
      onKeyUp={(event) => {
        if (event.key === " " && isPlainActivationKey(event) && event.target instanceof Element && event.target.closest("[data-context-menu-path]")) event.preventDefault();
      }}
      onClickCapture={(event) => {
        if (accepts(event.nativeEvent)) return;
        event.preventDefault();
        event.stopPropagation();
      }}
    >
      <ContextMenuChrome ref={chromeRef} style={{ left: position.x, position: "fixed", top: top(position.y) }} title={under ? undefined : title} icon={titleIcon}>
        <div
          aria-label={title}
          id={menuId}
          data-context-menu-scroll=""
          data-slot="context-menu-primary"
          dir={flow.inline === "rtl" ? "rtl" : undefined}
          onContextMenu={(event) => event.preventDefault()}
          ref={menuRef}
          role="menu"
          data-shared-border-cells=""
          data-orientation="vertical"
          tabIndex={-1}
          className={scrollClass}
          style={{ maxHeight: "calc(100dvh - var(--window-frame-top-clearance, 0px))" }}
        >
          {renderFixedContextMenuItems(items, [], renderOptions)}
        </div>
      </ContextMenuChrome>
      {wings.map((wing) => {
        const wingKey = contextMenuPathKey(wing.parentPath);
        return (
          <ContextMenuWingFrame key={wingKey} parentKey={wingKey} style={{ position: "fixed", left: wingPlacements.get(wingKey)?.left ?? 0, top: wingPlacements.get(wingKey)?.top ?? 0 }}>
            <div
              aria-label={contextMenuItemAtPath(items, wing.parentPath)?.label ?? wingKey}
              data-context-menu-scroll=""
              dir={flow.inline === "rtl" ? "rtl" : undefined}
              onContextMenu={(event) => event.preventDefault()}
              role="menu"
              data-shared-border-cells=""
              data-orientation="vertical"
              tabIndex={-1}
              className={scrollClass}
              style={{ maxHeight: "100dvh" }}
            >
              {renderFixedContextMenuItems(wing.items, wing.parentPath, renderOptions)}
            </div>
          </ContextMenuWingFrame>
        );
      })}
    </div>,
    floatingHost,
  );
};

/**
 * 📋️ Global host: right-click on a DOM text selection opens Cut/Copy/Paste/Select All (native menus are suppressed by {@link installElementsSurfaceBrowserDefaultSuppression}).
 **/
export const TextSelectionContextMenuHost: React.FC = () => {
  const contextMenuTitle = useLabel("ui.common.actions");
  const cutLabel = useLabel("ui.contextMenu.cut");
  const copyLabel = useLabel("ui.contextMenu.copy");
  const pasteLabel = useLabel("ui.contextMenu.paste");
  const selectAllLabel = useLabel("ui.contextMenu.selectAll");
  const [open, setOpen] = reactHostPort.useState(false);
  const [position, setPosition] = reactHostPort.useState<{ x: number; y: number } | null>(null);
  const [items, setItems] = reactHostPort.useState<readonly ContextMenuItem[]>([]);
  const targetRef = reactHostPort.useRef<EventTarget | null>(null);
  const selectionRef = reactHostPort.useRef<string>("");
  reactHostPort.useEffect(() => {
    if (typeof document === "undefined") return undefined;
    const onContextMenu = (event: MouseEvent): void => {
      if (!isPointerEventOnDomTextSelection(event.target)) return;
      if (isContextMenuPointerTarget(event.target)) return;
      event.preventDefault();
      event.stopPropagation();
      targetRef.current = event.target;
      const editable = isDomTextEditableTarget(event.target);
      const captured = readDomTextSelection();
      selectionRef.current = captured;
      const hasSelection = Boolean(captured);
      setItems(
        buildTextSelectionContextMenuItems(
          { editable, hasSelection },
          { cut: cutLabel, copy: copyLabel, paste: pasteLabel, selectAll: selectAllLabel },
          {
            cut: () => {
              void cutDomTextSelection(targetRef.current, selectionRef.current);
            },
            copy: () => {
              void copyDomTextSelection(selectionRef.current);
            },
            paste: () => {
              void pasteDomTextSelection(targetRef.current);
            },
            selectAll: () => {
              selectAllDomText(targetRef.current);
            },
          },
        ),
      );
      setPosition({ x: event.clientX, y: event.clientY });
      setOpen(true);
    };
    document.addEventListener("contextmenu", onContextMenu, true);
    return () => document.removeEventListener("contextmenu", onContextMenu, true);
  }, [cutLabel, copyLabel, pasteLabel, selectAllLabel]);
  return <ContextMenuController open={open} position={position} items={items} onOpenChange={setOpen} title={contextMenuTitle} />;
};

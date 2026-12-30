import * as React from "react";
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";
import { sharedBorderlessBoxProps } from "../../🗂️WindowChrome/shared-border.ts";
import { type ContextMenuItem, contextMenuItemClassName, contextMenuShortcutClassName, renderContextMenuLeading } from "../🎨️item-render/🟦️.tsx";
import { contextMenuItemAtPath, contextMenuOrdinals, contextMenuPathKey, contextMenuPathsEqual, contextMenuReasonId, renderContextMenuOrdinalBadge, renderContextMenuReason } from "../🧭️navigation/🟦️.tsx";

export type FixedContextMenuRenderOptions = {
  readonly keyboardFocus: React.RefObject<boolean>;
  readonly menuOwner: () => HTMLElement | null;
  readonly rootItems: readonly ContextMenuItem[];
  readonly activePath: readonly number[];
  readonly submenuCollapsedAt: readonly number[] | null;
  readonly setActivePath: (path: number[], collapseSubmenuAt?: readonly number[] | null) => void;
  readonly preview: (item: ContextMenuItem) => () => boolean;
  readonly endPreview: (item: ContextMenuItem) => void;
  readonly onClose: () => void;
  /** 🎯️ Every rendered row hands its element in under {@link contextMenuPathKey}, so the controller can move real DOM focus onto the active row wherever that row was portaled to. */
  readonly registerRow: (pathKey: string, node: HTMLElement | null) => void;
  /** 👆️ Whether a click may choose a row: a keyboard or programmatic one, or one whose press began on this open menu. */
  readonly accepts: (event: MouseEvent) => boolean;
};

export function contextMenuWingPlacementsEqual(a: ReadonlyMap<string, ContextMenuWingPlacement>, b: ReadonlyMap<string, ContextMenuWingPlacement>): boolean {
  if (a.size !== b.size) {
    return false;
  }
  for (const [key, value] of a) {
    const other = b.get(key);
    if (!other || other.left !== value.left || other.top !== value.top) {
      return false;
    }
  }
  return true;
}

/** 📐️ Viewport-fixed placement of a submenu wing frame beside its parent frame; the wing's left edge coincides with the parent's right edge (or the reverse when flipped), so the shared border compositor resolves both to one line. */
export interface ContextMenuWingPlacement {
  readonly left: number;
  readonly top: number;
}

function isContextMenuSubmenuOpen(activePath: readonly number[], parentPath: readonly number[]): boolean {
  if (activePath.length <= parentPath.length) {
    return false;
  }
  return parentPath.every((value, index) => activePath[index] === value);
}

/** ⏱️ Delay before hovering a parent row opens its submenu, so a pointer merely passing over the row doesn't flash it open. */
const CONTEXT_MENU_SUBMENU_HOVER_DELAY_MS = 150;

/** ↔️ Gap between a parent row and its submenu panel, in px. */
const CONTEXT_MENU_SUBMENU_GAP_PX = 0;

/** 📍️ Viewport-fixed placement of a submenu panel beside its parent row. */
export interface ContextMenuSubmenuPlacement {
  readonly left: number;
  readonly top: number;
  readonly flipped: boolean;
}

/** 🧩️ One submenu wing: its own rectangular frame abutting the frame of its parent row. */
export interface ContextMenuWing {
  readonly parentPath: readonly number[];
  readonly items: readonly ContextMenuItem[];
}

/** 🫙 The wings of a closed menu: one object, so a closed menu handed fresh `items` measures nothing. */
export const CONTEXT_MENU_NO_WINGS: readonly ContextMenuWing[] = [];

/** 📂 Open submenu wings, in chain order: each is a rectangular frame abutting the frame before it (no nested title chips). */
export function contextMenuOpenWings(
  root: readonly ContextMenuItem[],
  activePath: readonly number[],
  submenuCollapsedAt: readonly number[] | null,
): readonly ContextMenuWing[] {
  const panels: ContextMenuWing[] = [];
  for (let depth = 0; depth < activePath.length; depth += 1) {
    const parentPath = activePath.slice(0, depth + 1);
    const item = contextMenuItemAtPath(root, parentPath);
    if (item?.disabled || !item?.children?.length) {
      break;
    }
    const submenuOpen =
      isContextMenuSubmenuOpen(activePath, parentPath) ||
      (contextMenuPathsEqual(activePath, parentPath) && !(submenuCollapsedAt && contextMenuPathsEqual(submenuCollapsedAt, parentPath)));
    if (!submenuOpen) {
      break;
    }
    panels.push({ parentPath, items: item.children });
  }
  return panels;
}

/**
 * ⚓️ Places a submenu panel beside its anchor row in viewport coordinates, flipping to the
 * anchor's start side when the end side would overflow and clamping the top edge into view.
 **/
export function contextMenuSubmenuPlacement(input: {
  readonly anchor: { readonly left: number; readonly right: number; readonly top: number };
  readonly panel: { readonly width: number; readonly height: number };
  readonly viewport: { readonly width: number; readonly height: number };
  readonly gap?: number;
}): ContextMenuSubmenuPlacement {
  const gap = input.gap ?? CONTEXT_MENU_SUBMENU_GAP_PX;
  const endLeft = input.anchor.right + gap;
  const startLeft = input.anchor.left - input.panel.width - gap;
  const overflowsEnd = endLeft + input.panel.width > input.viewport.width;
  const flipped = overflowsEnd && startLeft >= 0;
  const left = Math.max(0, Math.min(flipped ? startLeft : endLeft, Math.max(0, input.viewport.width - input.panel.width)));
  const top = Math.max(0, Math.min(input.anchor.top, Math.max(0, input.viewport.height - input.panel.height)));
  return { left, top, flipped };
}

/** 🖱️ Scrolling can move a row under a stationary pointer without changing input devices. */
function pointerPreview(keyboard: React.RefObject<boolean>, enter: () => void, leave: () => void) {
  const resume = () => {
    if (!keyboard.current) return;
    keyboard.current = false;
    enter();
  };
  return {
    onPointerEnter: () => { if (!keyboard.current) enter(); },
    onPointerMove: resume,
    onPointerDown: resume,
    onPointerLeave: () => { if (!keyboard.current) leave(); },
  };
}

type ContextMenuSubmenuRowProps = {
  readonly keyboardFocus: React.RefObject<boolean>;
  readonly item: ContextMenuItem;
  readonly rowPath: readonly number[];
  readonly ordinal: number | undefined;
  readonly isActive: boolean;
  readonly submenuOpen: boolean;
  readonly setActivePath: FixedContextMenuRenderOptions["setActivePath"];
  readonly registerRow: FixedContextMenuRenderOptions["registerRow"];
  readonly preview: FixedContextMenuRenderOptions["preview"];
  readonly endPreview: FixedContextMenuRenderOptions["endPreview"];
};

/** 🌿 Parent menuitem toggles its wing on click and opens on delayed hover. The menu controller owns keyboard activation. */
function ContextMenuSubmenuRow({ keyboardFocus, item, rowPath, ordinal, isActive, submenuOpen, setActivePath, registerRow, preview, endPreview }: ContextMenuSubmenuRowProps): React.ReactElement {
  const hoverTimerRef = reactHostPort.useRef<number | undefined>(undefined);
  const pathKey = contextMenuPathKey(rowPath);
  const clearHoverTimer = reactHostPort.useCallback((): void => {
    if (hoverTimerRef.current !== undefined) {
      window.clearTimeout(hoverTimerRef.current);
      hoverTimerRef.current = undefined;
    }
  }, []);
  reactHostPort.useLayoutEffect(() => clearHoverTimer, [clearHoverTimer, pathKey, item.disabled]);
  const toggleSubmenu = (): void => {
    clearHoverTimer();
    if (item.disabled) return;
    setActivePath([...rowPath], submenuOpen ? [...rowPath] : null);
  };
  return (
    <div
      className="relative"
      {...pointerPreview(keyboardFocus, () => {
        clearHoverTimer();
        const pending = preview(item);
        if (item.disabled) return;
        hoverTimerRef.current = window.setTimeout(() => {
          hoverTimerRef.current = undefined;
          if (!keyboardFocus.current && pending()) setActivePath([...rowPath], null);
        }, CONTEXT_MENU_SUBMENU_HOVER_DELAY_MS);
      }, () => {
        clearHoverTimer();
        endPreview(item);
      })}
    >
      <div
        {...sharedBorderlessBoxProps}
        data-shared-border-cell=""
        id={item.id}
        ref={(node) => registerRow(pathKey, node)}
        aria-keyshortcuts={item.keyshortcuts}
        aria-disabled={item.disabled || undefined}
        aria-describedby={contextMenuReasonId(item)}
        aria-expanded={submenuOpen}
        aria-haspopup="menu"
        className={contextMenuItemClassName(item)}
        data-active={isActive ? "true" : undefined}
        data-context-menu-path={pathKey}
        data-disabled={item.disabled ? "" : undefined}
        data-selected={item.checked ? "true" : undefined}
        data-menu-action={item.action}
        onClick={toggleSubmenu}
        role="menuitem"
        tabIndex={-1}
      >
        {renderContextMenuOrdinalBadge(ordinal)}
        {renderContextMenuLeading(item)}
        <span className="min-w-0">{item.label ?? item.id}</span>
        {renderContextMenuReason(item)}
        {item.shortcut ? (
          <span aria-hidden className={contextMenuShortcutClassName}>
            {item.shortcut}
          </span>
        ) : null}
        <span aria-hidden className="ms-auto shrink-0 ps-tiny text-xs text-muted-foreground">
          ›
        </span>
      </div>
    </div>
  );
}

export function renderFixedContextMenuItems(items: readonly ContextMenuItem[], pathPrefix: readonly number[], options: FixedContextMenuRenderOptions): React.ReactNode {
  const ordinals = contextMenuOrdinals(items);
  const { activePath, submenuCollapsedAt, setActivePath, onClose, registerRow, preview, endPreview } = options;
  return items.map((item, index) => {
    const rowPath = [...pathPrefix, index];
    if (item.separator) {
      if (item.label) {
        return (
          <div key={`${item.id}-sep`} {...sharedBorderlessBoxProps} data-shared-border-cell="" className="flex min-h-(--chip-row-height)! [overflow-wrap:anywhere] select-none items-center px-single text-xs text-muted-foreground" role="separator" aria-label={item.label}>
            {item.label}
          </div>
        );
      }
      return <div key={`${item.id}-sep`} className="h-0" role="separator" />;
    }
    const ordinal = ordinals.get(item.id);
    const isActive = contextMenuPathsEqual(activePath, rowPath);
    const activateRow = (): void => {
      setActivePath(rowPath, null);
    };
    if (item.children?.length) {
      const submenuOpen = !item.disabled && (
        isContextMenuSubmenuOpen(activePath, rowPath) ||
        (isActive && !(submenuCollapsedAt && contextMenuPathsEqual(submenuCollapsedAt, rowPath)))
      );
      return (
        <ContextMenuSubmenuRow keyboardFocus={options.keyboardFocus} key={item.id} item={item} rowPath={rowPath} ordinal={ordinal} isActive={isActive} submenuOpen={submenuOpen} setActivePath={setActivePath} registerRow={registerRow} preview={preview} endPreview={endPreview} />
      );
    }
    const role = item.checked === undefined ? "menuitem" : "menuitemcheckbox";
    return (
      <div
        {...sharedBorderlessBoxProps}
        data-shared-border-cell=""
        key={item.id}
        id={item.id}
        ref={(node) => {
          registerRow(contextMenuPathKey(rowPath), node);
          if (node) Object.assign(node, { [Symbol.for("semio.menu-activation")]: item.disabled ? undefined : { owner: options.menuOwner, accepts: options.accepts, run: () => item.onSelect?.(new Event("select")), close: onClose } });
        }}
        aria-checked={item.checked}
        aria-keyshortcuts={item.keyshortcuts}
        aria-disabled={item.disabled || undefined}
        aria-describedby={contextMenuReasonId(item)}
        className={contextMenuItemClassName(item)}
        data-active={isActive ? "true" : undefined}
        data-context-menu-path={contextMenuPathKey(rowPath)}
        data-disabled={item.disabled ? "" : undefined}
        data-selected={item.checked ? "true" : undefined}
        data-menu-action={item.action}
        onClick={(event) => {
          if (item.disabled) return;
          item.onSelect?.(event.nativeEvent);
          onClose();
        }}
        {...pointerPreview(options.keyboardFocus, activateRow, () => endPreview(item))}
        role={role}
        tabIndex={-1}
      >
        {renderContextMenuOrdinalBadge(ordinal)}
        {renderContextMenuLeading(item)}
        <span className="min-w-0">{item.label ?? item.id}</span>
        {renderContextMenuReason(item)}
        {item.shortcut ? (
          <span aria-hidden className={contextMenuShortcutClassName}>
            {item.shortcut}
          </span>
        ) : null}
      </div>
    );
  });
}

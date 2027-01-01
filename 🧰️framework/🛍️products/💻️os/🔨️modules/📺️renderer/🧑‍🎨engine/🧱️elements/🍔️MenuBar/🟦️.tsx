/** 🍔️ The shell's menu bar: one `menubar` of the menus the manifest's and the shell's invocable entries fill, opened in the
 * shared context menu. Arrows move between menus, `Home`/`End` jump, `F10` enters the bar and `Escape` returns. */
import { menuBarV1, type AppDefinition, type MenuBarMenuV1 } from "@semio-tech/framework";
import { appShortcutRowsV1 } from "../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import { ContextMenuController, type ContextMenuItem, ariaKeyshortcutsText, formatKeybindingShortcut, publishShellNavbarLeadingEndPx, shellOwnsInputV1, uiDataLabel, useShellScope } from "@semio-tech/ui-react";
import { NAVBAR_LEADING_BAND_VARIABLE } from "@semio-tech/ui/modules/panel-anchor";
import { useCallback, useEffect, useId, useMemo, useRef, useState, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";
import { type UISearchItem } from "../🔎️ShellSearch/🟦️.tsx";
import { resolveManifestLabel } from "../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { readUiPreferences, subscribeUiPreferences } from "../🎚️UiPreferences/🟦️.ts";

export const MENU_BAR_LABEL = { en: "Menu bar", de: "Menüleiste" } as const;
export const COMPACT_MENU_LABEL = { en: "Menu", de: "Menü" } as const;

/** 📱️ Below this width the menus do not fit beside the other navbar items and fold into one button. */
export const COMPACT_MENU_QUERY = "(max-width: 1023px)";

/** 📄️ Below this width the navbar has no room for the document's name, which the compact menu offers instead. */
export const FOLDED_DOCUMENT_QUERY = "(width < 480px)";

function useMediaQuery(media: string): boolean {
  const subscribe = useCallback((listener: () => void) => {
    const query = globalThis.matchMedia?.(media);
    query?.addEventListener("change", listener);
    return () => query?.removeEventListener("change", listener);
  }, [media]);
  return useSyncExternalStore(subscribe, () => globalThis.matchMedia?.(media).matches ?? false, () => false);
}

/** 📄️ The open document as a menu row: its label, and what choosing it does where the person may rename it. */
export type MenuBarDocumentV1 = Readonly<{ label: string; onSelect?: () => void }>;

/** 🧺️ The rows of one menu: its sections with separators between them. */
export function menuBarRows(menu: MenuBarMenuV1, entries: ReadonlyMap<string, UISearchItem>, shortcuts: ReadonlyMap<string, string>): ContextMenuItem[] {
  return menu.sections.flatMap((section, index) => [
    ...(index > 0 ? [{ id: `menu-bar.${menu.id}.separator.${index}`, separator: true }] : []),
    ...section.map((id): ContextMenuItem => {
      const entry = entries.get(id)!;
      const keys = shortcuts.get(entry.menu?.controlId ?? "") ?? entry.menu?.shortcut;
      return { id, label: uiDataLabel(entry.label), shortcut: keys ? formatKeybindingShortcut(keys) : undefined, keyshortcuts: ariaKeyshortcutsText(keys), disabled: entry.disabled, reason: entry.reason === undefined ? undefined : uiDataLabel(entry.reason), onSelect: () => entry.onSelect() };
    }),
  ]);
}

/** 📱️ The rows of the compact menu: the folded document first, then one submenu per menu. */
export function compactMenuRows(menus: readonly MenuBarMenuV1[], locale: "en" | "de", entries: ReadonlyMap<string, UISearchItem>, shortcuts: ReadonlyMap<string, string>, document?: MenuBarDocumentV1): ContextMenuItem[] {
  const folded: ContextMenuItem[] = document === undefined ? [] : [{ id: "menu-bar.document", label: uiDataLabel(document.label), disabled: document.onSelect === undefined, onSelect: document.onSelect }, { id: "menu-bar.document.separator", separator: true }];
  return [...folded, ...menus.map((menu) => ({ id: `menu-bar.${menu.id}`, label: uiDataLabel(menu.label[locale]), children: menuBarRows(menu, entries, shortcuts) }))];
}

/** 🧭️ The menu an arrow, `Home` or `End` key leads to, `null` for any other key. */
export function menuBarStep(key: string, index: number, count: number): number | null {
  if (count === 0) return null;
  if (key === "ArrowRight") return (index + 1) % count;
  if (key === "ArrowLeft") return (index - 1 + count) % count;
  if (key === "Home") return 0;
  return key === "End" ? count - 1 : null;
}

export function ShellMenuBar({ items, app, locale, terminology, mobile = false, document: shownDocument }: { readonly document?: MenuBarDocumentV1; readonly items: readonly UISearchItem[]; readonly app: AppDefinition | null; readonly locale: "en" | "de"; readonly terminology: string; readonly mobile?: boolean }) {
  const { storage, rootRef } = useShellScope();
  const barRef = useRef<HTMLDivElement | null>(null);
  const instanceId = useId();
  const menuId = `ui.menuBar.${instanceId}.menu`;
  const compact = useMediaQuery(COMPACT_MENU_QUERY) || mobile;
  const documentFolded = useMediaQuery(FOLDED_DOCUMENT_QUERY);
  const [overrides, setOverrides] = useState(() => readUiPreferences(storage).keybindingOverrides);
  useEffect(() => subscribeUiPreferences(storage, (preferences) => setOverrides(preferences.keybindingOverrides)), [storage]);
  const entries = useMemo(() => new Map(items.flatMap((item) => (item.menu ? [[item.id, item] as const] : []))), [items]);
  const menus = useMemo(() => menuBarV1([...entries.values()].map((item) => ({ id: item.id, category: item.menu!.category }))), [entries]);
  const shortcuts = useMemo(() => {
    const rows = app ? appShortcutRowsV1(app as Parameters<typeof appShortcutRowsV1>[0], (label, language) => resolveManifestLabel(label as never, terminology, language)) : [];
    return new Map(rows.map((row) => [row.controlId, overrides[row.controlId] ?? row.keys] as const));
  }, [app, overrides, terminology]);
  useEffect(() => {
    const root = rootRef.current;
    root?.style.setProperty(NAVBAR_LEADING_BAND_VARIABLE, "0px");
    return () => { root?.style.removeProperty(NAVBAR_LEADING_BAND_VARIABLE); };
  }, [rootRef]);
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const [focused, setFocused] = useState(0);
  const [open, setOpen] = useState<{ readonly index: number; readonly x: number; readonly y: number } | null>(null);
  const openMenu = useCallback((index: number) => {
    const rect = buttons.current[index]?.getBoundingClientRect();
    if (!rect) return;
    setFocused(index);
    setOpen({ index, x: rect.left, y: rect.bottom });
  }, []);
  const focusMenu = useCallback((index: number) => {
    setFocused(index);
    buttons.current[index]?.focus();
  }, []);
  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (!shellOwnsInputV1(rootRef.current, event.target)) return;
      if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
      if (open) {
        if (compact) return;
        const next = event.key === "ArrowLeft" || event.key === "ArrowRight" ? menuBarStep(event.key, open.index, menus.length) : null;
        if (next === null) return;
        event.preventDefault();
        event.stopPropagation();
        openMenu(next);
      } else if (event.key === "F10" && !event.shiftKey && menus.length > 0) {
        event.preventDefault();
        focusMenu(0);
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [open, compact, menus.length, openMenu, focusMenu, rootRef]);
  const current = open && !compact ? menus[open.index] : undefined;
  useEffect(() => {
    const root = rootRef.current ?? undefined;
    const bar = barRef.current ?? buttons.current[0]?.parentElement;
    if (!root || !bar) return;
    const publish = (): void => publishShellNavbarLeadingEndPx(root, Math.ceil(bar.getBoundingClientRect().right - root.getBoundingClientRect().left));
    publish();
    const observer = typeof ResizeObserver === "function" ? new ResizeObserver(publish) : null;
    observer?.observe(bar);
    observer?.observe(root);
    return () => {
      observer?.disconnect();
      publishShellNavbarLeadingEndPx(root, 0);
    };
  }, [rootRef, compact, menus.length, locale]);
  if (compact) {
    return (
      <>
        <button
          ref={(node) => {
            buttons.current[0] = node;
          }}
          type="button"
          id={`ui.menuBar.${instanceId}.compact`}
          data-slot="shell-compact-menu"
          aria-controls={open !== null && (menus.length > 0 || (documentFolded && shownDocument !== undefined)) ? menuId : undefined}
          aria-haspopup="menu"
          aria-expanded={open !== null}
          className="h-full px-single text-sm hover:bg-accent focus-visible:bg-accent aria-expanded:bg-accent"
          onClick={() => (open ? setOpen(null) : openMenu(0))}
        >
          {COMPACT_MENU_LABEL[locale]}
        </button>
        <ContextMenuController
          menuId={menuId}
          under
          title={uiDataLabel(COMPACT_MENU_LABEL[locale])}
          open={open !== null}
          position={open}
          items={open ? compactMenuRows(menus, locale, entries, shortcuts, documentFolded ? shownDocument : undefined) : []}
          onOpenChange={(value) => {
            if (!value) setOpen(null);
          }}
        />
      </>
    );
  }
  return (
    <div ref={barRef} role="menubar" aria-label={MENU_BAR_LABEL[locale]} data-slot="shell-menu-bar" className="flex h-full items-center">
      {menus.map((menu, index) => (
        <button
          key={menu.id}
          ref={(node) => {
            buttons.current[index] = node;
          }}
          type="button"
          role="menuitem"
          id={`ui.menuBar.${instanceId}.${menu.id}`}
          aria-controls={open?.index === index ? menuId : undefined}
          aria-haspopup="menu"
          aria-expanded={open?.index === index}
          tabIndex={index === Math.min(focused, menus.length - 1) ? 0 : -1}
          className="h-full px-single text-sm hover:bg-accent focus-visible:bg-accent aria-expanded:bg-accent"
          onClick={() => (open?.index === index ? setOpen(null) : openMenu(index))}
          onPointerEnter={() => {
            if (open && open.index !== index) openMenu(index);
          }}
          onKeyDown={(event) => {
            if (event.nativeEvent.isComposing || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
            const next = menuBarStep(event.key, index, menus.length);
            if (next !== null) {
              event.preventDefault();
              focusMenu(next);
            } else if (event.key === "ArrowDown") {
              event.preventDefault();
              openMenu(index);
            }
          }}
        >
          {menu.label[locale]}
        </button>
      ))}
      <ContextMenuController
        menuId={menuId}
          under
        title={uiDataLabel(current?.label[locale] ?? MENU_BAR_LABEL[locale])}
        open={current !== undefined}
        position={open}
        items={current ? menuBarRows(current, entries, shortcuts) : []}
        onOpenChange={(value) => {
          if (!value) setOpen(null);
        }}
      />
    </div>
  );
}

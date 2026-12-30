"""🎯 Replays the shared menu focus fix on the pinned Pages renderer."""

import sys
from pathlib import Path


checkout = Path(sys.argv[1])
context = checkout / "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx"
menu = checkout / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🍔️MenuBar/🟦️.tsx"


def patch(path, pairs):
    value = path.read_text()
    for previous, replacement in pairs:
        if replacement in value:
            continue
        if value.count(previous) != 1:
            raise ValueError(f"Pinned menu source changed at {previous!r}")
        value = value.replace(previous, replacement)
    if path.read_text() != value:
        path.write_text(value)


patch(context, [
    ("  focusOwnerRef?: React.RefObject<HTMLElement | null>;", "  focusOwnerRef?: React.RefObject<HTMLElement | null>;\n  /** 🎯️ The current return target when the menu's owner can change while it stays open. */\n  returnFocusRef?: React.RefObject<HTMLElement | null>;"),
    ("closeOnSelect = true, focusOwnerRef })", "closeOnSelect = true, focusOwnerRef, returnFocusRef })"),
    ("      const previous = focusReturnRef.current;", "      const previous = returnFocusRef?.current ?? focusReturnRef.current;"),
    ("  }, [open]);\n  reactHostPort.useLayoutEffect(() => {", "  }, [open, returnFocusRef]);\n  reactHostPort.useLayoutEffect(() => {"),
])
old_tab = '      if (event.key === "Tab") {\n        event.preventDefault();\n        event.stopPropagation();\n        onOpenChange(false);\n        return;\n      }\n'
new_tab = '      if (event.key === "Tab") {\n        const owner = returnFocusRef?.current ?? focusReturnRef.current;\n        if (owner?.isConnected) owner.focus({ preventScroll: true });\n        yieldFocusRef.current = true;\n        onOpenChange(false);\n        return;\n      }\n'
escape = '      if (direction === "escape") {'
tab_anchor = old_tab if old_tab in context.read_text() else escape
tab = new_tab if tab_anchor == old_tab else new_tab + escape
patch(context, [
    ('  const focusReturnRef = reactHostPort.useRef<HTMLElement | null>(null);', '  const focusReturnRef = reactHostPort.useRef<HTMLElement | null>(null);\n  const yieldFocusRef = reactHostPort.useRef(false);'),
    ('    return () => {\n      const previous = returnFocusRef?.current ?? focusReturnRef.current;', '    yieldFocusRef.current = false;\n    return () => {\n      const previous = returnFocusRef?.current ?? focusReturnRef.current;'),
    ('      if (previous?.isConnected) previous.focus({ preventScroll: true });', '      if (!yieldFocusRef.current && previous?.isConnected) previous.focus({ preventScroll: true });'),
    (tab_anchor, tab),
    ('  }, [applyActivePath, close, closeOnSelect, items.length, onOpenChange, open, position?.x, position?.y]);',
     '  }, [applyActivePath, close, closeOnSelect, items.length, onOpenChange, open, position?.x, position?.y, returnFocusRef]);'),
])
patch(menu, [
    ("  const buttons = useRef<(HTMLButtonElement | null)[]>([]);", "  const buttons = useRef<(HTMLButtonElement | null)[]>([]);\n  const returnFocusRef = useRef<HTMLElement | null>(null);"),
    ("    if (!rect) return;\n    setFocused(index);", "    if (!rect) return;\n    returnFocusRef.current = buttons.current[index] ?? null;\n    setFocused(index);"),
    ("        <ContextMenuController\n          title={uiDataLabel(COMPACT_MENU_LABEL[locale])}", "        <ContextMenuController\n          returnFocusRef={returnFocusRef}\n          title={uiDataLabel(COMPACT_MENU_LABEL[locale])}"),
    ("      <ContextMenuController\n        title={uiDataLabel(current?.label[locale]", "      <ContextMenuController\n        returnFocusRef={returnFocusRef}\n        title={uiDataLabel(current?.label[locale]"),
])

# Context menu shortcut metadata

MenuBar already supplied `ContextMenuItem.keyshortcuts`, but the real context-menu renderer dropped it, so assistive technology could not discover Copy and other shortcuts. Both leaf/checkbox rows and submenu owners now publish the supplied value as `aria-keyshortcuts`; the existing accessible name, visual shortcut, activation and submenu ownership remain unchanged.

The language-neutral fixture under `🖱️ContextMenu/🧪️tests/⌨️shortcuts` covers a leaf, submenu and checked child; its mounted React Testing Library witness failed before the change (`20261228T151338861Z-28301-9l2fec`) and passed after. The full focused menu-bar suite passes 21/21 (`20261228T151410198Z-31227-0llx4t`), including real Copy metadata. Context-menu component and new witness pass 14/14 (`20261228T151440923Z-33576-ls2niz`) with JSDOM, React Testing Library cleanup and a PointerEvent test shim. No actual browser, frozen B or Pages work was performed.

Production file: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🪜️submenu/🟦️.tsx`. Ticket-local configs: `menu-modifiers.vitest.config.ts`, `context-shortcut.vitest.config.ts`, `context-shortcut.setup.ts`.

The frozen submenu and leaf already carried the shortcut attribute. Its independent metadata fixture and complete combined menus suite passed in `20261228T151737507Z-42199-zc9djy`; only the older keyboard capture listener required the companion modifier guard.

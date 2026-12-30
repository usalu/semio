# Raster menu and clipboard keyboard accessibility

In both live and frozen R12 source, the Raster Edit > Copy menu uses `🍔️MenuBar/🟦️.tsx` to turn a raw command chord into a visual shortcut and the shared `🖱️ContextMenu/🪜️submenu/🟦️.tsx` renders the label and an `aria-hidden` shortcut. The R12 clipboard A/B trace observed an enabled Copy row displaying ⌘C, but the row supplied neither an accessible shortcut nor a description. Copy itself remains the accessible name.

Live now carries the raw chord through existing `ariaKeyshortcutsText` into `aria-keyshortcuts` on menu rows, retaining the visual badge and the exact localized name. `menuBarRows` now prefers the active control-id shortcut map, including a user override, before a supplied fallback, so the visual and accessible chords agree with that chosen binding. The same key formatter and UI adapter exist unchanged in B; no B files were changed.

A neutral JSON fixture covers English/German Copy, Mac/Linux mod mapping and a Control+Shift chord. Mounted Testing Library/Vitest checks the real accessible role/name, `aria-keyshortcuts`, and visible label, plus a control-id override. The two new cases were red before the change (20261228T115959843Z-65408-0bykw3); the complete menu-bar suite passed 9/9 (20261228T120033652Z-66958-qg405x). JSDOM does not prove a specific screen reader announces the metadata.

For normal keyboard text editing, both live and R12 `⌨️editor-input/🟦️.ts` classify textarea as editable, and `⌨️keyboard-chords/🟦️.ts` leaves modified non-history chords to editable controls before the shell dispatch loop. `🖌️Paint2dHost/🔤️text-editor/🟦️.tsx:75-120` is a native textarea; its keydown stops propagation but only prevents Escape or modified Enter, and it has no Copy/Paste override. Its `onChange` reports input. This source trace is not a real OS clipboard or browser event test. The separate text-selection context menu is conditional on a non-collapsed DOM selection and is not established by this keyboard finding.

No browser, B edit, download, or large build was run.

The frozen frontend now carries the same three surgical source changes and the neutral fixture. Its mounted suite passed 9/9 (20261228T120513882Z-78488-xt0jp5). The packed theme and windows scenario now also requires an exact accessible Copy name and a Meta+C or Control+C shortcut, then verifies that Escape dismisses the menu. That browser assertion awaits a built successor.

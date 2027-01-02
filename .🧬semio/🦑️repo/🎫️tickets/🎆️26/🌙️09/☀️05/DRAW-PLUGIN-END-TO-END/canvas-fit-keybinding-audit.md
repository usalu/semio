# Canvas fit keybinding audit

- Draw registers `shift+1` for `fitDrawing` and `shift+2` for `fitSelection` in `✏️editor/🛂️manifest/🦀️.rs:936-937`. Shell settings compose and persist user keybinding overrides in `🏛️ShellHost/🎨️theme-driver-settings/🎨️theme-and-driver-state/🟦️.tsx:46,324-328`.
- The production browser canvas independently attaches a document keydown listener (`📐️Canvas2dHost/🔶️scene/🟦️.tsx:270-277`). Its `canvasFitKeyScopeV1` hardcodes physical Shift+Digit1 and Shift+Digit2 (`🧭️navigation/🟦️.ts:88-92`) without consulting the configured bindings. When the old chord is unclaimed and the canvas owns focus, changing or removing the fit binding does not remove this direct fit behavior. The canvas context menu also displays fixed shortcut text (`🧭️navigation/🟦️.ts:82-83`).
- Route fit keyboard dispatch and displayed shortcuts through the same effective binding authority, retaining focus ownership and preventing duplicate dispatch. Cover rebinding, unbinding, competing commands, focus in controls, and both English and German labels in the browser path. This static finding applies at narrow and wide viewport widths; no runtime test was run.

## Change and verification

- The canvas now yields each declared fit command's keyboard chord to the app shortcut dispatcher. Standalone canvases retain the original local fit shortcuts. Context-menu rows use effective chord labels and invoke declared app commands; the local fit remains the standalone fallback.
- The language-neutral fixture covers standalone and managed remapped/unbound cases. Bun navigation suite passed 21 tests in `20270101T062600076Z-75835-vg9o0y`; the focused DOM keyboard cases passed 2 tests in `20270101T062642503Z-19638-omvajq`. The five touched TypeScript files parsed in `20270101T062531959Z-44631-eveili`. No build or full browser journey was run.
- The app shortcut dispatcher composes per-control overrides before matching (`🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:244,251-269`), consistent with the menu's effective binding map.

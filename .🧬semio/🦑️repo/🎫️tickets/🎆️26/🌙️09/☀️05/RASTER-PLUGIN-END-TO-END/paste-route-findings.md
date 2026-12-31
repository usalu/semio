# Raster clipboard paste route

The c07 snapshot and live Raster `📋️clipboard/📌️paste/🦀️.rs` use the same layer naming: a native fragment with geometry preserves its nonempty source layer name; a system PNG without geometry is called `Pasted Image` (lines 217–228). A locator for that name alone cannot establish that native-fragment paste failed.

The shell publishes Raster PNG and text together in `📋️clipboard-activation/🟦️.ts` lines 141–171. Its armed native paste event reads files from `ClipboardEvent.clipboardData` and text from `text/plain` (195–203), and `captureSystemMediaPaste` retains them subject to publication-generation checks (213–224). The app keybinding passes that capture into `systemPasteArgsV1` in `📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` lines 407–413. When matching text is delivered without files, `routePasteFragment` resolves to the retained native fragment (clipboard activation lines 87–93), which keeps the copied name.

The browser mock observed by the coordinator replays text but omits the stored PNG file, so it does not represent a system PNG paste. Verify the layer count and names as well as native event payload before attributing the timeout to Rust or history.

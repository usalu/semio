# SVG import for Raster (candidate 5, `~/.l/raster/second`)

Edit only. **Nothing typechecked, compiled, tested or tried in a browser.** TypeScript parses.

## How it works

A picked, dropped or pasted SVG is turned into a PNG by the page before the import; the guest never sees SVG. The PNG then takes the existing picture route, so it is one import and one undo step.

- The command takes SVG when it declares the hidden `vectorPictureBytes` argument (largest file in bytes).
- Size: `width`/`height` in absolute units; one side plus `viewBox` shape; `viewBox` alone; else 300 × 150 (CSS default).
- The dialog offers that size, or the largest of the same shape within the limits; editing one side sets the other. Limits: the device picture limit (16,777,216 pixels where none is stated) and 16384 per side.
- Rendering: a local blob decoded by an `<img>` element and drawn once on a canvas. An image element runs no script and loads nothing external.
- Refused with an en/de sentence: entity declarations, `foreignObject` (can taint the canvas), not well-formed or not SVG, zero size, file above the byte limit.
- Cancel and Escape stop it at any time; progress is shown while rendering (indeterminate: a browser decode reports none). Focus returns.

## Files

Mine (`🧰️framework/…/📺️renderer/🧑‍🎨engine`): `🧱️elements/🛠️ShellHelpers/🖋️vector-picture/**` (new), `ShellHost/⚡️host-effects/📥️document-load-effects`, `ShellHost/🔶️core`, `ShellHost/🟦️.tsx`, `shell-actions/input-funnel` (paste), `document-transfer-tabs/document-transfer-ref` (drop), React test config.

`a5124e75a1a686cb5` (agreed): raster `app-assembly` and `import-png` accept and picker types, the hidden argument, and dropping the SVG types in the wgpu host, which cannot render. **Without the Rust part nothing changes for the user.**

## Tests (not run)

`🖋️vector-picture/🧪️tests/📐️size-and-files`: size rules and hostile files from a JSON fixture, offers and limits, the dialog in en and de, Escape during rendering, render failure, a mixed pick. librsvg (`sharp`) is the oracle for declared and requested sizes and a rendered colour.

## Not covered

- The browser renderer itself (image decode, canvas) has no test here; jsdom cannot run it. Browser check: import an SVG with a `<script>` and an external `<image>`: no script runs, no request leaves, the external image is absent.
- Fonts not installed on the device render with a fallback; external fonts and images are not loaded.
- A file with several SVGs in one pick asks once per file.
- Pasted SVG text becomes `clipboard.svg` when a port renders SVG (`pastedVectorFileV1`), unless it is the program's own copy. A port without `vectorPictureBytes` keeps taking SVG as markup, as before (`takesVectorMarkupV1`, also used for drops).

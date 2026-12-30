# 🧰️ Layout of "Navigate and find" and help text of "Object"

Patch: `toolbar-layout.patch`. It applies on top of the whole `STEPS` list of `land-batch.py` (no fuzz). No live source changed. It is not yet in `STEPS`; append it as the last entry.

## Cause

- The React host forces `flex-wrap: nowrap` on every row of controls, although the UI schema has `StackLayout.wrap`.
- The React host ignores the leaf `width` of an input, so every field is as wide as its row.
- The pane body does not scroll, and its default share of the height is 20 % (12 % on tablets).
- Find and replace had an accessible name only, no visible label.
- The Object pane put long prose below the property tree.

## Change

Framework (the schema already had what is needed; only the React host lacked it):
- `container.tsx`: a horizontal stack with `wrap` wraps (`SharedBorderRow wrap`). This also affects any other plugin that already asks for `wrap` on a control row.
- Styling CSS: a wrapped cell is at most as wide as its line, so long hints break.
- `input-views`: a fixed leaf width sizes the input.

PDF editor:
- Every view-control row wraps. The root is a vertical `Scroll` layout with bottom padding.
- The page number field is `Fixed(Xxl)`.
- Find, replace and the tool-row fields (pen width, crop pages, stamp text, pages, first number) are `ui::field` with a visible label (existing English and German texts).
- Default share of the pane: 30 % (tablet 24 %). Saved user layouts keep theirs.
- Object pane: the box help is two rows inside "Page boxes"; the notice about Save and the removal notice are shorter.
  - The removal notice no longer lists what would be removed. The confirmation dialog, shown before any removal, lists it, says it cannot be undone and that originals and copies keep the content.

## Checked

- `rustc -Z parse-crate-root-only` on every changed Rust file.
- The patch applies to a freshly stacked copy and reproduces the edited files.
- Simulated in an own browser tab by setting the same styles on the served page (DOM only): at 1024x768 the field is narrow, "1 of 1" is one line, rows wrap and the pane scrolls to the last insert button; at 375x812 the insert rows fit.

## Not checked

- Nothing compiled or run: the new Rust test (`the_view_controls_wrap_scroll_and_label_their_fields`), the shortened notice bounds and the new interpreter test (`📐️control-row-wrap`) have not run; no TypeScript type check.
- The served build is older than the stack, so tool, stamp and text rows and the visible field labels were not seen in a browser. 1440x900 was not simulated.
- The wgpu renderer (its layout code reads `wrap` and fixed widths; not observed).
- The Object pane changes were not seen in a browser.
- The new tests have no third-party comparison beyond jsdom's CSS declaration.

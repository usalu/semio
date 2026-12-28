# Editor navigation and input ownership

## Scope and decisions

This pass covers shared renderer controls, the graph, table, ink, document and world surfaces exercised below. The repository-wide goal remains open. See [editor ownership](editor-ownership.md), [documents](editor-documents.md) and [overlays](editor-overlays.md) for the preceding work.

App tools and commands retain their app address. Utility and action dispatch follows its owning window. Embedded controls, handled events and input composition keep keyboard ownership. Held typing can return only to the same live editable target in its pane. Delayed file reads in graph and ink cancel on ownership changes or retirement. A revision within the same ink document can still receive its paste. Localized scope hints use the primary language.

Graph navigation uses joined rows, a foldable shortcut list and independent scrolling for controls and outline. The controls can take up to 66% of the available height. Shared form defaults permit wrapping and explicit minimum heights. The dialog reserves room for the close button and rounds the outer spacing to eliminate a fractional scrollbar. Shared button groups use the frame for their perimeter.

Virtual tables put action buttons after all logical columns, including hidden trailing columns. Row measurement uses the same whole pixel height as scrolling, with a 24 px minimum and 44 px on coarse pointers. The last data column fills leftover space. A single-column case exposed 104 px after the action group before this fix.

## Verification

The retained browser scripts compiled the imported theme and exercised 156 isolated Chromium layouts across desktop and touch at scale factors 1, 1.5 and 2.

| Script | Layouts | Checks |
| --- | ---: | --- |
| document-browser.cjs | 84 | Seven widths from 156 to 768 px and two offsets |
| graph-browser.cjs | 18 | Three operator form positions |
| navigation-browser.cjs | 30 | Five widths, scroll bounds, touch targets, dialog title clearance, folding and focus return |
| table-browser.cjs | 24 | Four action strips, joined edges, pitch and alignment with the header |

The browser fixtures use production components with limited host ports. Table fixtures mount the shared button group with the real column calculation in a sample grid. They do not load a full application.

The following focused checks passed.

- navigation-check.cjs and navigation-mount.cjs exercised keyboard origins, port submission, disclosure, localization, five scope locale cases and eleven last-picture cases. The React mount passed axe checks with region and contrast rules disabled. jsdom warned that canvas context was unavailable.
- held-check.cjs covered delayed search typing and seven delivery cases. clipboard-check.cjs covered nine ink paste cases. canvas-check.cjs covered seven focus cases.
- table-check.cjs checked five JSON track examples with PostCSS and eleven keyboard cases with Testing Library. A 27.5 px input now yields 28 px in both layout and scroll math.
- graph-check.cjs and document-check.cjs covered dismissal, replacement, cancellation, focus, frame geometry, block navigation, grouping, folding and drag data.
- editor-check.cjs exercised shell isolation, tools, utility rosters, activation order, nine utility shortcuts, twelve action chords and eight command and action routes.
- navigation-types.cjs passed with five focused modules checked against selected dependencies. Other files use partial declarations and omit unresolved import and inferred context diagnostics. This is not a workspace typecheck.

## Remaining integration

The six-file repo test request timed out and run 20261227T060358096Z-39411-4p3tuk was cancelled while waiting for tooling promotion. It produced no suite verdict. The renderer DocumentLibrary session module was absent at verification time. Full application startup, native Rust behavior, cross-platform builds, all locales and all editor modes remain unverified. Run the integrated suite when the tooling is available and continue the inventory of other editor hosts before closing the wider goal.

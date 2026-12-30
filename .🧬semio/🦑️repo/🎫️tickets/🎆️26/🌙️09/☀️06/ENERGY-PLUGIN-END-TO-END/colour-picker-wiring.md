# Colour picker wiring

- Published the shared ColourPicker through the UI element package and React target, and published its five colour contract modules.
- Added the compact swatch-only trigger used by staged arguments; it opens the same full picker.
- Updated the scope fixture to use the document-switch service and current dispatch-failure notice.
- The direct Bun test now imports successfully but lacks a DOM. The ticket's Vitest configuration supplies JSDOM for the scope suite and compact picker test. Run `20261227T162419574Z-6824-fizadh` passed all 11 tests, including swatch focus, popover Tab navigation, keyboard adjustment and a labelled validation error.
- The focused repo typecheck `20261227T162004224Z-66232-svjl89` ended with exit 130 and produced no compiler verdict. The duplicate repo test-file request was cancelled after the JSDOM run succeeded. A narrower check of the picker and document thumbnail integration is now queued with `--no-importers`.

- The focused check `20261227T162641436Z-14030-fac07j` reported picker labels against an older snapshot; the live translation schema and both language dictionaries already contain those entries. Channel labels now use schema-checked keys instead of an unchecked cast, and both picker actions supply the required button icons. A JSDOM rerun and narrow managed typecheck were submitted and are waiting for host capacity.
The current picker and shell scope suite reran after the button and translation typing repairs. Managed JSDOM run `20261228T010655975Z-79032-841tjq` passed all 12 tests in both files. Compiler verification remains a separate gate.

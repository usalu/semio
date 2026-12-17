# Command palette Escape ownership

The managed React browser initially left the command palette open for all three Escape attempts, with focus on `shell-1.ui.search.input`. The document-capture event trace showed the window-pane arbiter calling both `preventDefault` and `stopPropagation` before the Dialog claimed the key. An open palette made the Pool and Curated tabs inaccessible to following semantic Playwright queries. The mobile and desktop layout test still measured all four mounted windows and no horizontal overflow.

The shared arbiter now gives active page dialogs Escape everywhere and active scoped dialogs Escape from their own target subtree. Inert dialogs and scoped dialogs in another shell leave pane arbitration available. Popover, select and menu precedence remains covered by the existing tests. The browser journey waits for the actual focused dialog input before sending Escape, and waits for the dialog to close before proceeding.

The six language-neutral fixtures first failed three modal cases in jsdom (`20261216T010003878Z-69166-lpg5b1`). They all passed after the repair (`20261216T010021436Z-72208-2r2zrk`). Ajv validated the extended fixture schema and SQLite independently computed each expected owner. A clean Chromium retest on the managed Sourcing instance passed query, empty, and repeated-query dismissal (`20261216T010031985Z-74122-yhie9z`). The related broader bilingual surface run is pending.

The repository’s mounted component file also passed all 15 Vitest cases under jsdom (run `20261216T010108653Z-79211-gp6ewt`).

The final focused bilingual surface run passed all 12 checks, including localized Restock, palette execution and Escape, and actual split dragging (run `20261216T010056448Z-78195-2cj6vq`).

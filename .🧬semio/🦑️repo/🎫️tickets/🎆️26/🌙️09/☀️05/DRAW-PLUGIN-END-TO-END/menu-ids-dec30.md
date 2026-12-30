# Menu identifiers across shells

Two independently mounted shells previously rendered the same compact-menu trigger ID. The mounted regression measured one distinct ID for two triggers.

Each menu bar now combines its shell identity and React instance ID for stable, unique trigger and popup IDs. When open, the trigger names the actual menu with aria-controls. The shared context-menu controller accepts the optional popup ID. Desktop menu bars use the same relationship.

The neutral fixture specifies distinct triggers and shell-local popup targets. The mounted suite covers compact and desktop bars in separate React roots, checks ID stability across rerenders, verifies both ARIA targets, and independently counts distinct trigger IDs with SQLite. The prior code failed; the full menu suite passed 9/9.

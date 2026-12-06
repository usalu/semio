# Nx Bootstrap Surface Import

The Nx arguments module imported `../🧯️surface/🟨️.mjs`, but the peer's actual authored split is its child `./🧯️surface/🟨️.mjs`. That existing child exports both requested symbols and its own imports resolve. Correcting the relative path preserves its implementation.

A neutral fixture and SQLite path assertion reproduced the missing relative reference. After correction a managed Bun test imported both the real surface and the actual Nx arguments module successfully. The peer surface suite also passed its failure, thrown-error and orphan-cleanup cases, but its localization check referenced the wrong catalog-handle field and omitted the `nx.` key namespace. That test-only lookup was corrected; the complete managed rerun passed 5 tests and 21 assertions. No build was started.

# Shell chrome locale shape

The German and English shell chrome catalogs each contained tree.tabsAll although UiTranslationSchema does not declare it. Searches of shared UI, OS, s and test sources found no consumer. The neighboring previousBranch, nextBranch, tabsEarlier and tabsLater labels have live consumers and remain declared. Removed the two orphaned tabsAll entries.

Verification: the ticket-local TypeScript program checked the catalog and locale-totality test against the OS tsconfig with zero diagnostics. The existing translation-totality fixture passed under Bun: 2 tests, 576 assertions. Standard repo typecheck and test-file checks were queued for memory capacity and were cancelled after these focused checks passed.

## Concurrent canonical update

A later shared-tree change added tabsAll to UiTranslationSchema. The present PanelTabBar overflow still uses tabsEarlier and tabsLater, and no tabsAll consumer was found in the inspected UI and OS sources. To preserve the concurrent contract rather than undo it, restored the English and German tabsAll values and added explicit language-neutral vectors and i18next comparisons.

The locale-totality test passes: 3 tests, 656 assertions. Focused TypeScript checks passed for the exact two files reported in os-types-native-preview-after-import.log (shell-chrome and its i18n bundle), zero diagnostics; a separate check covering the catalog, canonical type, fixture test and PanelTabBar also passed with zero diagnostics. This is not a full native-preview recheck.

# Grid Keyboard Selection

The world selection lane opts into keyboard grid selection with `keyboardSelection: grid`. The renderer deduplicates semantic targets, exposes their names and selection state, and sends activation through the existing instance selection handler with modifiers. Sourcing opts in through the native world selection builder. Arrow keys move by grid rows and columns; Home and End move to the first and last item.

The mounted component fixture exercises target deduplication, navigation, modified activation, passive views, and child controls using Testing Library. The focused Vitest run passed with all these assertions (one test passed, 24 skipped). Managed test-file and typecheck attempts stalled on the fleet; local typecheck also remained pending. The DOM runner emits a jsdom canvas getContext warning.

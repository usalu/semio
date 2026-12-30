# Command selection scrolling

The active command option is represented by `aria-activedescendant` while keyboard focus stays in the input, outside the list. Calling the focus-based helper therefore ignored the selected option and also supplied an invalid second argument. The Command item now uses the shared `revealScrollTarget` helper with the list and selected item, preserving the existing resize observation.

A jsdom component regression uses a neutral geometry fixture validated with Ajv. Keyboard End keeps focus in the combobox, selects the last option and scrolls the list by the expected amount. Before the fix it failed with zero scroll instead of 50; afterward it passed. A standalone strict TypeScript check of the actual Command module and its imports passed. The existing Command component suite was not run because its separately referenced `viewport.json` fixture is absent.

## Restored navigation fixture

Restored the component suite’s missing `🧪️tests/🧩️component/viewport.json` as a neutral matrix covering changed host order, Home, End, arrow wrapping, and hidden-group exclusion. The focused real Command component suite and existing scroll regression passed together: 2 files, 17 tests, using `🧪️vitest-command-components.config.mjs`. No Command production code changed.

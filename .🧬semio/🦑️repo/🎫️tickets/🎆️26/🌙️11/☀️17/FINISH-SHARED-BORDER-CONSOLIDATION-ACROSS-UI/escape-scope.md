# Escape routing across editors

The [event owner registry](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🟦️.ts) now serves both shell shortcuts and floating controls. A key addressed to an editor reaches that editor even when another shell was active earlier. Page-level shortcuts follow the active shell. A local select or popover takes priority in its shell. A floating control mounted directly on the page still guards the pane below it.

## Reproduced behavior

- Two registered shells each displayed a select. Escape on the first shell called the second shell's close handler. The same test failed with two popovers. The [mounted controls](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🧪️tests/🧩️component/popup-owners.test.tsx) now verify that the addressed shell alone receives the change.
- A menu in a child editor blocked the parent panel. The [nine routing cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/escape-owners.json) cover nested and sibling editors and page-level events. Ajv validates the [schema](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/escape-owners.schema.json).
- The [footer integration](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️panel-exclusivity/🧪️tests/🧩️component/🟦️.tsx) reproduced an earlier active shell closing its panel on a sibling's key. It also exposed a nested panel width leaking into the parent's layout. Both focus history and measured widths now use the same event ownership rule.
- The [keyboard step](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️keyboard-areas/🟦️.ts) only consumes a focus transition when focus actually moves. A direct key on the panel root may close the panel. Returning from a tab ignores a remembered canvas in a nested editor.

## Verification

The initial focused run failed eight cases. The new nested focus and geometry cases also failed before their fixes. The first package run then caught a page popup that had lost priority. The final [focused run](vitest-escape-owners.config.ts) passed 116 checks in eight files, including the original window regression.

The [Chromium test](escape-scope-browser.cjs) mounted two shell portal layers with real select and popover controls. It checked the first popup, the next Escape reaching a registered panel handler and an independent Escape in the other shell. The [folded panel check](panel-focus-browser.cjs) also passed. The browser test uses a panel callback, while the React footer test mounts the real panels.

The [React package run](react-suite.cjs) passed 2,968 tests in 186 files. The [type check](escape-owners-types.cjs) reported no errors in 14 selected sources from 3,875 files. Counts overlap. The runner still warns about multiple Three.js instances.

All eight native handles remained live at the last poll. The host reported two Cargo grants and six Cargo requests queued for memory. The action-routing build reached the target package but has not reported its test result. Native, cross-platform and repository-wide verification remain open.

See also [gesture routing](gesture-ownership.md) and [panel focus](editor-chrome-verification.md).

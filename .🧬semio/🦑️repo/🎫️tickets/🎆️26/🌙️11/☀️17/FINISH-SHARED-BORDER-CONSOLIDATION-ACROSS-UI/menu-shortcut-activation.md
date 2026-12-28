# Keyboard and pointer activation in editor menus

[Playwright in Chromium](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/viewport.test.ts) exercised the [activation cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/activation.json) through a production React menu at three viewport sizes. The previous synthetic checks verified that an app could receive the modified key. Browser testing found a second route to the focused action.

## Reproductions and corrections

- Shift+Enter and all four modified Space combinations generated a native zero-detail click. The menu now filters those clicks while leaving the key available to the app. It also suppresses Space release activation when the modifier is released first. Plain Enter, Space, a zero-detail programmatic click and Shift+pointer click still activate once.
- A click generated while an app command was running could enter the shell queue before React filtered it. The [queue](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts) now asks the same [menu predicate](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🪜️submenu/🟦️.tsx) before holding the selection.
- After reordering a group and shrinking the viewport, a stationary pointer moved selection to child 17. Enter then ran that action instead of child 23. Keyboard navigation now retains focus until a pointer move or press. Chromium verified child 23 after resizing, then hovered and chose child 22.
- A pending submenu timer could reopen a branch after two clicks explicitly opened and closed it. An explicit toggle cancels that timer.

## Checks

The [context menu suite](vitest-context-menu.config.ts) passed 43 checks in six files. The [held input suite](vitest-held-menu.config.ts) passed 62 checks in three files with duplicate Three.js warnings. [TypeScript](menu-activation-types.cjs) reported zero errors for six selected sources in a 4,389-file program.

Chromium ran the browser activation cases. The queue checks use jsdom. Physical keyboard layouts, screen readers and other browser engines still need verification. The linked navigation, mounted pane shortcut and headless routing jobs were live and waiting on host capacity at the latest poll.

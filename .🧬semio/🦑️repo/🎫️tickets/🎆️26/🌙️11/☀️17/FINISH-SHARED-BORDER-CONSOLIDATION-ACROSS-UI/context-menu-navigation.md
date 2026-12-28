# Context menu ownership and keyboard navigation

The [geometry cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/viewport.json) cover 156 × 220, 320 × 280 and 768 × 460 editor viewports. [Playwright](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/viewport.test.ts) runs the React component and compiled theme in Chromium. [The placement suite](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/placement.tsx) also mounts two menus with matching child paths.

## Failures reproduced

- Shrinking the viewport hid both ends of the last focused row. Home left focus there and Enter invoked the top-level item instead of the requested child.
- Moving to a parent could open another level over the focused row. After fixing top-level navigation, entering a nested parent still reproduced this problem at all three sizes.
- Two open menus both positioned their first submenu at 420 px. Their separate anchors required 256 px and 420 px.

## Changes

[Menu placement](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx) now looks up each child frame inside its own portal. Focus uses the shared scroll helper and observes the selected row and its viewport. Resize cannot pull focus from another menu. [Keyboard navigation](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧭️navigation/🟦️.tsx) keeps Home and End inside the current level. Moving focus to a parent leaves that level visible until the user enters the next one. Pointer opening remains available.

## Verification

- [Context menu suite](vitest-context-menu.config.ts) passed 34 tests in five files. Chromium checked both ends of each focused row by hit testing through three levels, returning with Escape and ArrowLeft, resizing and invoking the selected child. At 2400 × 640 the measured space between the parent and child frames was zero CSS pixels in all three cases.
- [Search and navigation](vitest-search-navigation.config.ts) passed 119 tests across six files with duplicate Three.js import warnings.
- [TypeScript](context-menu-types.cjs) checked four selected sources in a 4,383-file program.

The simultaneous-menu geometry test uses simulated rectangles. Chromium used one menu tree at a time. The native action routing build and two queued native tests remain separate from this web verification.

# Menu action ownership through editor refresh

The [refresh cases](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/refresh.json) give two groups an action with the same leaf ID. Before the fix, pressing Enter after a reorder ran other.apply instead of edit.apply. Removing the edit group also ran other.apply. The [component checks](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/refresh.test.tsx) reproduced both errors and exposed disabled parents opening through keyboard and pointer input.

## Selection and previews

The [controller](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx) retains selection through each group ID. A missing owner clears the path. A disabled owner can receive focus to explain its state, but its children stay closed. An editor refresh leaves an outside focused control alone.

The menu now starts and ends each pointer preview once. A pending submenu timer cannot override a newer keyboard selection. The regression test previously saw two starts for the first row and focus jump from the last row back to a hovered parent.

The [Chromium exercise](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/viewport.test.ts) moves a group from first to last in a 240 px high viewport with scroll anchoring disabled. It initially lost the parent row while keeping the child visible. Resize and reordering now reveal the focused row and its ancestor rows in their respective scroll areas. The selected child runs after the window shrinks again.

## Tree checks

Two older tests assumed an empty-state message had a tree role. The [empty-state check](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx) now verifies the absence of that role and the automatic reading direction of both the root and the message. The [Chromium reading-order test](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🔤️text-flow/🟦️.tsx) uses a real expanded section with a child row. No tree runtime behavior changed.

## Evidence and limits

- [Context menu suite](vitest-context-menu.config.ts) passed 41 tests in six files. [TypeScript](menu-refresh-types.cjs) reported zero errors for five selected sources in a 4,383-file program.
- [Geometry suite](vitest-dialog-geometry.config.ts) passed 527 tests in 49 files including the 188 focused tree checks. Some React tests logged act environment warnings.
- The [headless routing test](window-action-routing.md) stopped before execution when Rust reported E0308 in the [shared clipboard caller](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs). The editor returns a fallible placement. The caller now propagates the typed paste refusal before emitting mutations. The [syntax check](paste-parse.cjs) passed. The Cargo retry, linked navigation and mounted-pane shortcut checks were all queued for host capacity at the latest poll. The native behavior remains unverified.

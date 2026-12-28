# Delayed menu actions and shortcut ownership

## What the tests reproduced

Only the 3D editor explicitly supplied a focus reference to its menu. Other editor menus mounted in portals could lose the pane’s focus identity. After a delayed click or Enter closed the menu, its queued callback could still run against a replacement pane or a different document. Moving keyboard focus alone should leave the original choice intact.

The [menu scenarios](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/menu-owners.json) failed in all eight cases before the shared surface supplied ownership. They distinguish simple focus movement from changes to the window, app, session, document, space or mounted node. The [control trace](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/control-owners.json) also reproduced delayed events reaching disabled or reassigned controls and controls moved into another panel or dialog.

## Decisions

- The [shared editor surface](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🧱️window-chrome/🟦️.tsx) supplies its focus identity and mounted element to the [menu controller](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx) through React context. The portal inherits the identity without a new layout wrapper. Standalone app menus keep their existing lifetime.
- The [input queue](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚦️held-controls/🟦️.ts) closes a chosen menu immediately and checks the captured pane again at delivery. [Owner checks](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts) use the boundary and mounted surface as well as the window, kind, app, session, space and document identities. The stale choice follows the existing localized notice path.
- A plain activation requires the same enabled control at capture and delivery. A previous test expected a replayed Enter to reach a disabled control. That could invoke an action through its key handler. The revised test drops that event and preserves modified shortcuts. The [shortcut cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/menu-shortcuts.json) exercise Ctrl+S, modified Enter and Alt+Space with and without a pending command.

## Verification

- [Delayed input and shell tests](vitest-held-menu.config.ts) passed 61 checks across three files. The ticket configuration maps two Bun suites’ test imports to Vitest to run them in the same jsdom environment. [Selected TypeScript diagnostics](held-menu-types.cjs) reported zero errors for seven sources.
- [Context menus](vitest-context-menu.config.ts) passed 41 checks including Chromium geometry. [Keyboard and action tests](vitest-keyboard-actions.config.ts) passed 425 checks across 19 files. The broader renderer suite passed 979 across 48 files. These runs preceded the last expansion of control identity checks and can overlap. Some logged duplicate Three.js imports or simulated dropped effects.
- Delayed input checks used synthetic events. They do not prove physical keyboard behavior across operating systems. All three native test jobs remained queued for memory at the latest poll. The complete editor and platform audit remains open.

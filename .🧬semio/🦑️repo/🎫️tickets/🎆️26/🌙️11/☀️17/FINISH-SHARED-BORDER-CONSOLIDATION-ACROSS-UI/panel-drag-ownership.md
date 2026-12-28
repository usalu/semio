# Panel and template drag ownership

The [panel scenarios](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/👻️PanelGhost/drag-owners.json) mount sibling editors in the same document. Four checks initially failed because one drag dimmed panels and offered dock destinations in both editors. [PanelGhost](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/👻️PanelGhost/🟦️.tsx) now checks the nearest shell before reacting to a press. [Dock state](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🧲️panel-dock/🟦️.tsx) belongs to the shell or standalone dock. The initiating panel supplies its own ghost and cleanup. Tab targets check the offered unit against the session before publishing a move. The document-wide ghost bridge is gone.

The [template scenarios](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🪟️template-drag/template-transfer.json) exercise overlapping editor bounds. Seven initial cases failed. A further case reproduced a preview that stayed visible after the source cancelled. The [Display panel](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🖥️display-panel/🟦️.tsx) and [Mode](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/📥️mode-template-drop-and-contexts/🟦️.tsx) now share a shell-owned transfer. Only the initiating pointer can place a template. A foreign pointer leaves the gesture intact. Release outside bounds, cancellation, focus loss and source removal retire the transfer. Releasing an older source cannot delete its replacement. Scoped release notifications retire previews without listening for document-wide drag endings.

## Checks

- Vitest and Testing Library passed 708 checks across five files using [the focused configuration](vitest-drag-owners.config.ts). The [mounted Tree test](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🧩️component/🟦️.tsx) uses user-event for the first press and DOM pointer events for a second pointer and source removal.
- All 89 host tests passed across three files using [the host configuration](vitest-drag-hosts.config.ts). React emitted act warnings. The UI tests also warned about multiple Three.js instances.
- [TypeScript diagnostics](drag-owners-types.cjs) found zero errors in 24 selected files from a program of 4,628 sources.
- The initial full package run passed 2,979 checks and failed one stale assertion for the Tree callback. The assertion now checks the pointer identifier too. The full rerun passed all 2,981 checks across 187 files.

## Native verification

The addressed-pane MCP action test passed with 25 filtered out in run 20261228T093745840Z-14420-houpkx. Cargo returned zero. The repo wrapper returned 2 during compiler partition custody with Unavailable(Identity). The Darwin linker also reported a large unwind section. Custody enforcement remains in place.

The native navigation retry followed a shared change to Pack cursor work demand. Scene and action compilation exposed a missing [FieldProjectionSource declaration](../../../../../../../🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🦀️.rs) required by the Pack cursor and its existing funded ranked-key JSON test. The trait now gives ordinary sources the direct traversal default and lets funded sources declare the restriction. The framework test uses its own workspace manifest. The scene and presentation filters now run after the test harness separator. Native validation remains pending.

## Remaining scope

Catalogue transfers still have separate shared state in the Tree module used by Board, Canvas, World and graph hosts. They require separate cross-editor and pointer checks. These results cover panels and window templates only.

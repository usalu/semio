# What a user can do in the wfc2d, grid3d and wfc3d editors

Read from the sources on 2026-12-27. **Everything marked "Added" is written in `~/.cache/semio-wfc/tree2` only: not compiled, not in the live tree** (planned for release 4; `capabilities-scripts/` replays it on a fresh copy).
 "Seen" means an `acceptance-*.md` browser run observed it; everything else is source only.
Paths are relative to each artifact's `🏅️standards/🔖️1/🪆️subsets/✳️any/`. E = `✏️editor`, F = the fill tool's `🦀️.rs`.

- wfc2d F = `✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs`
- grid3d F = `✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs`
- wfc3d F = `✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs`
- Framework history keys: `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs:47-52`

| Capability | wfc2d | grid3d | wfc3d |
| --- | --- | --- | --- |
| Run | yes: F:957, E/🚀️editor-assembly:83; command `solve`, inspector "Solve". Seen | yes: F:265, E/🦀️.rs:1322; `solve`, inspector "Collapse all". Seen | yes: F:966, E/🦀️.rs:125; `solve`, inspector "Solve". Seen |
| Pause / step / resume / cancel | yes, framework Tool runs panel over F:962. Pause, step, cancel seen; resume not tried | yes, over F:270. Pause, abort, resume seen; step effect not checked | yes, over F:971. All four seen |
| Undo / redo | yes, `mod+z`, `mod+shift+z`, `mod+y`; every mutation has an inverse. Seen | same. Seen | same. Seen |
| Keyboard | shift+enter, shift+p, shift+u, shift+k, shift+n, shift+c (E/🚀️editor-assembly:91-96) | arrows, alt+arrows, shift variants, 1-9, mod+a, delete, shift+u, shift+enter, shift+k (E/🦀️.rs:1309-1311); PageUp, PageDown, g (grid window commands) | shift+enter, shift+p, shift+u, shift+k, shift+n, shift+c (E/🦀️.rs:135-140) |
| Keys for the run | yes, reserved by the framework (`⏯️tool-run/🕹️actions/🦀️.rs:25`): mod+enter start, mod+alt+enter pause and resume, mod+alt+→ step, mod+. cancel, mod+shift+enter finalize; en/de labels | same | same |
| Re-roll seed | **was missing** (only a typed seed). Added: `reroll-seed`, shift+r, inspector button | **was missing**. Added, same | **was missing**, and the inspector had no seed control at all. Added: command, shift+r, inspector button |
| Typed seed | yes, inspector field and `change-seed` | yes, same | yes, `change-seed` command form only |
| Tile weights | yes, inspector tile field (📌️panels/🔍️inspection) and `change-tile-weight`. Seen | yes, inspector:396 and command | yes, inspector:452 and command |
| Periodicity | not a concept (explicit edges) | yes, command `change-periodicity` with three toggles (🪟️windows/🧱️grid:96, :211). No inspector control before; added one checkbox per axis (Added) | not a concept (explicit edges) |
| Touch selection | tap picks, rectangle by drag (preview `canvasPointerUp`); add and subtract by touch rely on the framework's selection-mode radios (`Canvas2dHost/👆️pointer-lane`, `modifiersForSelectionMode`). Not tried on a touch device | tap picks in both 3D views; Lasso, Pin and Mask utilities (🪟️windows/🧱️grid). Not tried on touch | tap picks; preview utilities (🪟️windows/🧊️preview:91). Not tried on touch |
| Export | svg, png, pdf, dxf, dwg, json, txt (🚪️io/🔀️exchange:9). SVG seen | glb, gltf, obj, stl, ply, png, json, txt (🚪️io/🔀️exchange:139). JSON seen | same as grid3d (:139) |
| Import | json, txt, wfc2d (🔀️exchange:11, :162). Seen | json, txt (:141, :320). Seen | json, txt (:141, :309). Seen |
| Duplicate tile | **was missing**. Added: `duplicate-tile`, shift+d, inspector button | **was missing**. Added | **was missing**. Added |

## Gap closed per editor

Re-roll seed in all three: it is the everyday way to ask a WFC solver for another result, and it was only possible by inventing a number.
The next seed is the first SplitMix64 output of the current one, cut to 53 bits, so replays and peers agree.

## Still open

- An earlier version of this table said the run had no keys; that was wrong, the framework binds them for every app with a tool run. Nothing was added, only a test per editor that its windows have them.
- Touch selection is not verified on a device.
- wfc3d and grid3d cannot duplicate a tile with a linked mesh (a child document may be named by one tile only); it is refused with a notice.

# Blueprint keyboard selection reveal

The next and previous frame commands previously selected objects in reading order without moving the viewport. A keyboard-only user could move the selection offscreen and lose its visual indicator.

Both editor dispatch routes now publish the selected frames and recenter the addressed Blueprint window on their visual bounds. The camera keeps the window’s saved zoom. The patch uses the existing per-window camera owner and adds no document mutation. Preview remains read-only, with separate page navigation. The camera policy centers the selection on every frame-navigation command because the editor command receives the saved camera and no renderer viewport dimensions.

The [language-neutral selection fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧺️selection-scope/🧪️tests/🔬️unit/keyboard-reveal.json) covers moving to an offscreen rotated frame and back. The independent SQLite projection confirms the new target appears at the viewport center at the original zoom. It passed in run `20261227T075050026Z-78607-il44l6`.

The repository-pinned Tree-sitter Rust parser accepted all five changed Rust files in run `20261227T075232056Z-83288-vkihdr`. The native fixture checks both traversal directions and the retained-dispatch test checks the Blueprint scene camera, preserved Preview camera, coded Preview refusal and unchanged document snapshot. Both Rust tests await native execution.

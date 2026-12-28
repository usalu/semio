# Window-local utility overflow

The native rail previously advanced by each full label width and registered that same unbounded rectangle for pointer input. The right edge of another pane could receive a painted label or a hit target belonging to the first pane.

## Layout and ownership

The bottom corner chips now use compact icons at the same breakpoint as the upper chips. At the smallest supported overlay size, each bottom corner can take up to half the width less one control. The open utility row starts after its toggle and stops before Projection where present. It reserves one control for navigation. Oversized first items shrink to the available width. Later items move to the next page. The final page links to the first. The row paints and registers each item using the same rectangle.

Each window owns its page offset. The pager consumes a shell hit, without dispatching an application command. Traversal skips earlier expanded children in the same order used to paint them. Window retirement removes the offset. If an updated tree ends before the saved offset, the first-page control is still available. Paging was selected to preserve whole hit targets in a single native row.

## Checks

The shared [rail cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🧪️tests/🗂️catalogue/rail.json) include 48, 164 and 280 pixel spans. Chromium flex wrapping reproduced the expected page widths in all cases. Four test suites passed, covering 45 tests. TypeScript checked 1,256 selected sources from 8,272 files without diagnostics. Tree-sitter parsed 20 Rust files. The [standalone harness](panel-edges.py) exercises the actual width function and corner geometry. The standalone run with the page checks passed 6,144 open anchor cases. The [linked navigation test](native-navigation.md) is waiting for capacity. See the [window controls verification](window-controls.md) for subsequent status layout work.

These checks do not establish native end-to-end rendering or activation. Additional scenarios include keyboard focus across page transitions, centred time travel and unsaved indicators, and expanded Projection content. Cross-platform checks and the complete editor matrix remain open.

See also [embedded editor geometry](embedded-editor-geometry.md) and [utility focus and ownership](utility-focus.md).

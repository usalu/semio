# History rows and checkpoint activation

## Window ownership

Two windows with the same history previously reused the table ID. The [mounted scene](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌳️GraphTimelineHost/🟦️.tsx) now uses its window identity for the table. Standalone scenes use the surface identity. Keyboard focus stays inside the current table and follows Home, End and the vertical arrows. Enter and Space dispatch one application checkout per press. The command carries only the checkpoint ID. Descriptions name the associated row through aria-describedby and remain outside the click target.

## Layout

The [shared table](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🕰️HistoryTable/🟦️.tsx) keeps labels on one line and aligns every graph lane using a common grid. The author track includes the last overlapping avatar. Adjacent labels touch, and each pair of rows shares a single divider. The pane owns overflow in both directions. Rows without labels show the checkpoint ID. The browser uses the existing English and German severity labels.

The [native renderer](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/📰️event-feed-and-timeline/🦀️.rs) measures label and author tracks without shrinking the labels under the graph. [Scroll input](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs) passes horizontal motion and Shift-wheel through to the [scene handler](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs). Paint clamps the offsets against content size after layout changes. Visible checkout bounds determine pointer targets, hover and accessibility. Native severity text still uses the uppercase level identifier.

## Evidence

- The [shared fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌳️GraphTimelineHost/🧪️tests/🧫️fixtures/history-rows.json) exercises four checkpoints and six overlapping authors in a 156 × 55 pane. The original implementation wrapped chips, misaligned lanes and reserved 104 of the required 140 pixels. A separate two-window test found nine unique IDs among ten elements.
- All four [history checks](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌳️GraphTimelineHost/🧪️tests/🎨️layout/🟦️.tsx) passed, including Chromium geometry with compiled styles, localized labels, and independent focus and dispatch. TypeScript reported zero errors for the four selected sources.
- The full React UI suite passed 2,985 tests in 187 files. The renderer suite passed 982 tests in 48 files. Both reported the existing multiple Three.js instances warning.
- [Tree-sitter](history-parse.cjs) parsed all four changed Rust sources. The [native checks](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-graph-timeline/🦀️.rs) cover label spacing, author width, scrolling, clipped checkout targets and viewport expansion. Cargo is waiting for repository memory capacity. Parsing does not establish native runtime behavior.

The broader consolidation and native verification remain open. See [surface starts](surface-starts.md) for the preceding checks.

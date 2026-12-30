# Desktop CAD workflow audit

## Grid snap disables orthogonal drawing

In `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🦀️.rs`, `aim` returns immediately whenever `scene.snap` succeeds (lines 150–154); orthogonal and polar constraints are evaluated only afterward (lines 155–158). In `🎬️scene/🎯️query/🦀️.rs`, grid snap always returns a rounded point when enabled and no object snap wins (lines 225–228). Thus with grid snap and ortho both enabled, a line can be diagonal even on an empty canvas. Polar tracking is also bypassed.

Reproduction: enable grid snap and ortho, begin a line at (0, 0), and click near (20, 10) with grid spacing 10 and object snap disabled. The second point becomes (20, 10), not a horizontal or vertical point. The preview and committed line use the same `aim` path.

Add a language-neutral interaction fixture with both toggles, assert that the preview and committed endpoint share an axis with the start, and cover a non-origin start and polar plus grid. Extend the existing `ortho_and_object_snap_aim_the_pointer` interaction test; it currently exercises ortho and object snaps separately. Compare the chosen constraint semantics against a third-party CAD implementation. This finding is source-derived; no running desktop reproduction or test was executed.

The editor now evaluates exact object snaps first, then applies the active orthogonal or polar ray to the grid point. A ray is selected with the unsnapped pointer so rounding cannot rotate an intentional axis. Polar still uses its existing attraction distance and falls back to the grid if no direction qualifies. The same target drives the ghost and committed point.

The independent Three.js ray oracle passed six cases in repo run `20261227T002420144Z-41382-xmc2zt`. The neutral fixture covers horizontal and vertical tracking, an off-grid anchor, a tie that grid rounding would otherwise reverse, active and inactive polar attraction, and grid-only behavior. The native regression checks both the preview and the line commit. It is queued in session 77276.

Grid-only pointer movement now returns without querying scene geometry. The same grid rounding is used when object snap is enabled but finds no eligible point.

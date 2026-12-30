# Terrain and model keyboard ownership

The focused managed Chromium and WebKit fixture mounts two actual terrain compass controls and a real CanvasChartReadout with the shared chart records. N and 1, 2, 4 and 5 address only the focused terrain window; an application-bound 3 and a modified key are left alone. While the chart slider has focus, ArrowRight changes its announced value and N does not move the terrain. English and German button names and advertised shortcuts were checked. The fixture has no authored product stylesheet, so its attempted WebKit pointer click did not establish pointer behavior and is not included in the pass claim.

The separate real WebGL World3d fixture passed in both browsers: ordinary arrow orbit, Shift pan, zoom, selected-item and application binding ownership, same-revision camera preservation, new-revision fit and independent non-background PNG pixels. It also checked the default shared orbit control. These are isolated authored-component fixtures, not a full Remodel release or native guest run.

The initial fixture build exposed a reverted shared `revealScrollTarget` export still used by Command, ContextMenu and PanelTabBar. Its previous viewport-contained implementation was restored without replacing the current overflow hook. The existing Command component and scroll suites then passed 15 tests.

# Dock mounted layout verification

A Chromium harness mounts the actual Layout, PanelChromeTabBar, Panel, tree and shared-border components with a fixture navbar, canvas and footer. It supplies English explicitly, eight tabs and 60 rows per tab. The harness is dock-layout-runtime.cjs in this ticket. It builds the production components with esbuild and generates Tailwind rules for the mounted DOM.

Run: SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/dock-layout-runtime.cjs

Passed at 1440 × 900, 768 × 600 and 375 × 812. Consecutive tree rows have less than one pixel of separation and shared-border segments are rendered. Each tree scrolls to the final row within its clipping ancestors and the row accepts keyboard focus. Sections collapse and reopen. Desktop panel height shrinks from 873 and 573 pixels respectively to 77 pixels; the mobile sheet retains its full height while its contents fold. Switching from tab 0 to tab 1 and back shows the corresponding sections and active panel state. On mobile Escape dismisses the sheet and the fixture reopen control restores it.

This confirms the mounted components at these sizes; it does not exercise the complete application shell or independently establish that each individual seam is painted exactly once. No production change was warranted by these checks.

## Existing Layout story

The separate dock-story-runtime.cjs harness mounts the repository’s existing desktop Default and Mobile Layout stories, including their real Navbar, Footer, Canvas, Window, panel and shared-border components. Chromium passed at 1440 × 900 and 375 × 812. At both sizes the work window touches the navbar and footer; desktop windows touch one another and the viewport edges, and the mobile panel touches the navbar, footer and viewport edges. Shared-border segments exist. Keyboard Enter opens and closes the desktop Workbench panel and the mobile panel, and the mobile work surface remains mounted and becomes visible on dismissal. There were no uncaught browser errors.

The long-tree harness additionally verifies Enter to expand, collapse and reopen a focused section and PageDown to scroll the focused tree at all three tested viewports.

These are mounted component and existing story checks, not a full FrameworkOsShell boot with a live editor document. They check geometric adjacency and rendered border presence, not the exact coverage and uniqueness of every painted seam.

## Measured shared-border seams

The story harness now parses rendered SVG M/L path segments, transforms them to screen coordinates, excludes hidden or unstroked paths and counts segments at one-pixel intervals. Every sampled point was covered by exactly one segment:

- Desktop navbar/window: y=30, x=300–500, 200 samples.
- Desktop window split: x=719, y=200–700, 500 samples.
- Desktop window/footer: y=838, x=100–700, 600 samples.
- Mobile navbar/panel: y=45, x=100–300, 200 samples.
- Mobile panel/footer: y=782, x=100–300, 200 samples.

Desktop viewport is 1440 × 900 and mobile is 375 × 812. These intervals intentionally avoid tab overlays and segment endpoints; the check measures path geometry and visibility, not rasterized pixels, arbitrary clipping or every seam. No gap or duplicate path was observed in the sampled intervals; no production edit was warranted.

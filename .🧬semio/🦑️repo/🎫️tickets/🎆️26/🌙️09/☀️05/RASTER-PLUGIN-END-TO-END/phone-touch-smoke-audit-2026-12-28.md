# Phone smoke source audit

Run `20261228T044052485Z-6257-qlqheo` had printed only `Checking phone` when inspected. The runner uses a 180-second timeout independently for shell boot, editor visibility, canvas visibility, document-open cover, Add pixel layer, and the changed-layer predicate; without stage logs the active wait cannot be identified until it times out.

The requested Add pixel layer button is produced by `Paint2dNoPixelLayer`, only when a loaded document targeting pixels has no active layer and either the pixel layer list is empty or an unselected paint context requests it. It is not a permanent toolbar control. The smoke does not empty the initial document before looking for it, and its subsequent `rows.length === 1` assumes an initially empty document. A pre-existing active layer would make the button absent; verify live state rather than assume this is the current failure.

Separately, when active utility maps to `layers`, the pixel editing overlay intentionally has `pointer-events-none`; the surface underneath receives pointer input. The test requires the overlay itself to win center hit-testing and receive touch, so it must explicitly select and await a paint utility or assert the active surface receiver. These source facts do not establish which stage the in-flight run reached. No browser or product changes were made.

## Confirmed handset overlap and live fix

In the authorized R7 touch probe `20261228T044508485Z-12538-7unwgi`, the Add button was x=230–281, y=64–127 and the navigator dock tab x=157–307, y=44–97; the dock won hit-testing. A temporary in-page vertical-center placement moved the notice below the dock, and a real Playwright touch tap succeeded. This tested the geometry, not a rebuilt stylesheet.

The live no-layer notice now retains its desktop top position and centers vertically for viewports below the small breakpoint. The mounted React/jsdom class and action fixture failed before the change and passed afterward, run `20261228T044610657Z-14253-ko2s3x`. The mobile packed build and actual responsive CSS still need integration verification, including navigator tab operation and the later canvas-touch assertion. No bundle synchronization was done.

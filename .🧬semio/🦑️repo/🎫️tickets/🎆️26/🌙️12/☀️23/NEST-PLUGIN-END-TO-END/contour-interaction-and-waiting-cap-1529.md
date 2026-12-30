# Contour interaction and waiting-copy rendering

## 2D outline controls

Selecting contour stock exposes a bounded page of authored points on the first visible copy of that stock kind. Picking and drawing use the same point IDs and fit. The inspector accepts any one-based authored point number and exposes X/Y in millimetres in English and German. Explicit closing aliases do not get a duplicate control. Deleting the stock or replacing its contour with a rectangle prunes the stale point selection.

Dragging captures the original stock outline identity and displayed sheet offset once. Pointer motion uses the frozen canvas fit and reads only the captured gesture fields and adjacent authored geometry for the extra draft. The draft moves the point and shows up to two sampled neighboring spans on top of the accepted outline. The existing scene still lays out and draws the accepted geometry. The drafting path does not run the solver against the new outline. No-op and cancelled releases leave the document alone. A moved point emits one guarded event on release; its final admission checks the actual outline and validates the whole stock before it can become the solver input. An independent cost edit remains eligible, while a changed outline cannot be overwritten by the old gesture.

The stock and part inspector parsers were moved into the existing editor-model package while preserving the original command entry points. A physical non-test module walk measured 259,357 source bytes for the 2D artifact and 240,551 for the 3D artifact during development, both below the 262,144-byte admission limit. The current repository-wide limits check waited for a tooling refresh reservation and was stopped to avoid competing with the release.

## 3D waiting copies

The canvas renders a 200-copy waiting page and at most 200 extra selected waiting copies. The stored selection stays intact. A selected single off-page copy remains visible, and the waiting pages can still reach it. A transform that depends on the projected waiting group refuses more than 200 waiting copies rather than applying a partial move. The existing overflow regression now uses the canonical copy target ID. See [the projection report](nest3d-waiting-render-cap-implementation.md).

## Verification

- The extracted-source Rust outline inspector, picker, guarded mutation and transient witness checks passed. SQLite independently checked ID, page, exact coordinates, local control shifts and closure cases. The sampled draft compared each path to the amended contour edge in mixed linear, arc and cubic fixtures, including a 20,000-segment input, and verified the subdivision cap.
- Rust parser checks passed 36 sampled source files, including the new integration fixture entry points. Full native and browser runs are still pending. The added workspace tests cover the localized fields, the frozen second-sheet drag with an independent metadata edit, cancellation, waiting-group admission and off-page reachability.
- Independent focused native planar engine checks passed world retirement, partial model retirement and exclusive solver model retirement. They cover logical work budgets. Other owned allocations remain, and these APIs do not yet authorize a retained command to retire the whole solver. See [solver model retirement](solver-model-retirement-evidence.md).

## Remaining release and runtime work

The managed release run is still waiting to increase its memory reservation from 640 MB to 4,743 MB. The native test is still waiting on its Cargo memory reservation. No accepted source snapshot digest, component receipt or current browser artifact has appeared. An outer graph-plan receipt is not a release source freeze. The driver emits a source-root line when it captures the build input. See [the source-freeze trace](nest-browser-release-source-freeze.md). The Pages checkout still contains the earlier package.

Progressive Fill while another solver job is active remains unfinished. So do cooperative committed-contour rebind for large geometry and exact canonical/visible validation of adopted 2D preview pin poses. The [acceptance matrix](nest-interaction-acceptance-matrix.md) and [release verification commands](release-output-audit-1228.md) track final native, browser and staging checks.

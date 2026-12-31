# Active Fill and mounted interaction acceptance

The reopened ticket requests co-editing placements and targets during active optimization, fully editable stock counts, and explicit target geometry and tunable solver strategies for linear, planar and volumetric workloads. The original ticket also requires a responsive, interruptible 2D and 3D plugin with redrag, pin and unpin. This audit reads current dispatch and existing evidence; no product code, build or browser was changed.

## Confirmed active Fill gap

- **Linear / Curve:** fill_remaining in 2D editor dispatch returns an empty outcome whenever a Nest run exists. An active Fill request therefore does nothing.
- **Planar / Sheet:** idle Fill starts a sheet Fill ToolRun. With ordinary Nest active, dispatch instead calls operations::fill_remaining synchronously against the preview. It is not independently progressive or cancellable.
- **Volumetric / 3D:** idle Fill starts a spatial Fill ToolRun; with ordinary Nest active dispatch calls the synchronous operation against the best suggestions. Repeating Fill during an existing Fill run returns an empty outcome. These facts do not imply that ordinary Nest cannot run or accept other edits.

## Existing incremental path and necessary concurrent ownership

Idle Curve Fill starts a warm linear solve from the accepted saved result. Idle sheet Fill runs a retained warm solver across turns, publishes candidate progress, waits on held gestures, rebinds to committed edits, and finalizes guarded additions together. Idle spatial Fill similarly prepares and steps a retained solver, publishes progress, observes held gestures and linked-child changes, and finalizes guarded additions. These paths include remaining synchronous construction, geometry, hashing or retirement work; incremental scheduling alone is not proof of bounded responsiveness.

A second mutating ToolRun cannot simply be started: the host admits mutating runs into the same exclusive lane. An independently owned retained command is a possible parallel path for sheet or spatial Fill: capture a paid, revision- and generation-matched immutable snapshot and candidate plus child geometry; retain budgeted incremental preparation, solve, progress, cancellation, output construction and funded retirement; respect held gestures and recheck packing, inventory, copy and linked-child sources at publication. Publish only Fill’s own guarded atomic history event, then let the existing regular run rebind. A captured candidate is not a frozen live view, and fairness, progress, stale-source rejection and cancellation ordering require host-level tests. The existing command is bounded-first-step and does not provide these ownership guarantees today.

Alternatively, a scoped request handled within the resident job needs an explicit typed, acknowledged ingress bound to the instance, exact run generation and request ID, a child work owner with independent progress/cancel and funded close, and acknowledged atomic publication. It must preserve the main run’s actions and provisional stream; ordinary pause, resume, abort and finalize cannot be redefined as Fill controls. Neither approach is implemented by reusing the present synchronous dispatch or unacknowledged effect port. See [retained authority](nest2d-active-fill-retained-authority.md), [spatial active Fill](spatial-fill-active-run.md) and [resident job design](nest-owned-fill-design.md).

## Mounted evidence still required for the fresh candidate

The earlier installed candidate showed a Curve target edit during a numbered Running solve, 3D target-width edit, 3D carton hover and physical drag, active pin/unpin/repin, and a running volume Subset Sum. That candidate predates the accepted new component and later browser fixes. Those observations cannot establish the new candidate’s behavior.

- **Redrag, hover and pin:** observe current-source 2D sheet and Curve placed and waiting copies, including pin/unpin while the same run is Running; observe 3D waiting-copy gestures as well as a placed copy. Curve pointer diagnostic does not assert a hover highlight.
- **Editable targets and strategies:** exercise Curve pointer target edits, planar rectangle and contour edits, 3D primitive and linked-mesh edits during a solve; verify chosen linear, planar and volumetric strategy and parameter values survive remount and affect the intended run.
- **Stock and kinds:** the --live-stock-count diagnostic checks and restores 2D sheet stock count, 3D container count and 3D part count while the same numbered run reports Running. It does not cover 2D part count or kind addition/removal and undo. Those also need mounted checks.
- **Active Fill:** verify independent progress and cancellation, live gesture and peer-edit races, correct guarded additions and undo, stale-source refusal, and preservation of regular Nest controls when implementation exists. Existing idle Fill and synthetic tests cannot prove this.

Completion before a sampled check is inconclusive rather than a pass; samples establish Running only at checkpoints. See [acceptance matrix](nest-interaction-acceptance-matrix.md), [mounted stock diagnostic](live-stock-count-mounted.md), and [release evidence](release-candidate-20261230.md).

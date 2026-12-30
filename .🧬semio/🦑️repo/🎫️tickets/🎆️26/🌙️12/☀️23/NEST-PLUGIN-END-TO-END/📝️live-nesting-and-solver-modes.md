# Live nesting and solver modes

## Source changes

- During a planar run, canvas picking and the document and inspection panels use provisional placements. A drag publishes held placement leaves through the editor gesture channel and commits one movement on release. The canvas distinguishes held, hovered, selected and pinned copies. The target sheet can be selected and edited through the inspector.
- The spatial Editor uses preview rows for selection, nudges, rotation and measurement. Instance and container cage records declare their own interaction granularities. The stock and part catalogue exposes add actions, quantity editing and deletion. The selected container exposes box or cylinder dimensions.
- The planar catalogue exposes add actions and quantity editing, rectangle dimensions, and a typed outline input for irregular targets. Search lanes, geometric tolerance, work units, seed, objective and start corner are configurable.
- The 2D linear mode stores a directed target polyline, source segments and a gap in the document rules. The same mutation and inverse path handles edits. The relational projection preserves curve vertices and segments as ordered rows with exact binary64 coordinates. The editor displays and picks both the curve and solved segments. A run-length index finds the first eligible segment in logarithmic time, and an immutable cached result is shared by the preview, inspector and document tree.
- The spatial Subset Sum objective maximizes selected physical volume up to a configurable target within the existing geometric verifier. A bounded candidate search supplies promising subsets to the placement portfolio. Held rows retain priority during edits and report an explicit conflict if their total exceeds the target. Search lanes, rounds without improvement, work units and seed are configurable.

## Verified

- The repository Rust spatial test passed after pinning a result, reducing the volume target, restoring a checkpoint and solving again.
- An independent SQLite search matched the selected volumes of the spatial fixture. The latest standalone Rust spatial smoke also passed the exact fixture, retarget, checkpoint and pin-capacity conflict checks.
- Three.js matched the linear fixture. The final optimized Rust engine smoke passed a corner transition, rejection of a numerically collapsed run and a synthetic 20,000-oversize-elements case across 9,999 target runs. Its engine-only elapsed time was about 1.33 ms on this host.
- Ajv accepted both configured document schemas and rejected seven invalid configurations. SQLite accepted the complete planar DDL. A parser-only Rust check accepted 16 touched source files. The native relational round-trip test is written and awaiting a completed build.
- The Pages working tree had no tracked or untracked changes at preflight.

## Unverified or still limited

- Full native editor compilation and browser interaction acceptance for these changes remain pending. The direct host compiler reached shared dependencies, and its capacity broker repeatedly queued additional memory for dependency units. The fixed-worker fleet check was refused for headroom, and the pooled retry could not read the replica divergence judgement.
- Release preparation reached dependency provisioning. The changed workspace UI package input invalidated the installed dependency receipt. The APFS commitment ledger rejected rebuilding it with 14.45 GB free and a 24.51 GB reserve, reporting an 11.13 GB shortfall. Managed cache collection found no eligible local reclaim on this scale. The release failure is tracked in blocker g1-m01-97. This work has not produced or installed a new Pages build.
- Linear planning currently takes polyline points and source segments as delimited text. It packs rigid segments within individual straight runs, with arc-distance spacing. It does not expose a drag or pin lifecycle for the instantaneous linear result. The first solve after an edit executes synchronously and subsequent reads share the cached result.
- Spatial Subset Sum uses bounded search and exact checks on the returned geometry and configured volume. A target that cannot be filled may leave unused capacity.

## Related checks

- [2D interaction changes](📝️planar-interaction.md)
- [3D interaction changes](📝️3d-live-interaction.md)
- [Linear engine work](linear-engine-report.md)
- [Architecture audit](📝️mode-architecture-audit.md)

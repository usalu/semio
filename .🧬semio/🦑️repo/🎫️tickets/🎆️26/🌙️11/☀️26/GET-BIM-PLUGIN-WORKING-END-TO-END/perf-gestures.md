# Gesture Performance: per-move work of the BIM tools

Scope: audit risks 2 and 7 of `tool-interactivity-audit.md` and the not yet audited tools. Root `E` is `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## Design

### Model identity (the key of every cache)
`ToolContext.identity: Option<u64>` is folded from the authenticated `canonical_base_revision` of the command's operation (`session::identity_of`, set in `settle_taken`). The same revision means the same content, so whatever was derived from it stays valid. With no identity (fixtures, one-shot calls) nothing is kept and every tool falls back to the scan it ran before, so results never depend on a cache. When the session agent offers a different O(1) identity, only the one line in `settle_taken` changes.

### Reusable framework utility
`🧰️framework/🔨️modules/📐️geometry/🗂️spatial-grid/🦀️.rs` (`semio_framework_geometry::spatial_grid::SpatialGrid`): a deterministic uniform grid over rectangles, built once from item bounds, queried by a window. No per-query allocation, an item is reported once (reference-cell rule), items spanning more than 64 cells are scanned by every query, a window larger than the occupied cells falls back to the occupied cells. `query` returns a `QueryCost { visited, reported }` so scaling is testable. cad and draw can use it as is.

### Where the caches live
`ToolCaches { snap: SnapCache, memo: Memo }` is held by `GestureOwner` (the instance's operation owner) and lent to the context of each command (`GestureOwner::lent`), so a move queries what the move before built. `Memo` stores `Arc<dyn Any + Send + Sync>` rows per `(family, key)` and drops all of them when the identity changes.

## Changes

| Risk / tool | Before (per move) | After |
| --- | --- | --- |
| Snap (`🧲️snap`) | rebuild all candidates, O(k^2) pairwise intersections, one `String` per candidate | `SnapIndex` per storey: points (endpoints, corners, midpoints, every intersection) and segments (edge, grid nearest point) in two grids; move = window query; ids borrowed, one `String` for the winner; winner by `(kind, distance, generation order)` which is the old tie rule. `SnapCache` keeps up to 4 storeys; without identity it fingerprints the storey geometry (linear, never quadratic). Intersections are computed once: grid lines against everything, bounded pairs through the grid. |
| `nearest_host` (opening, split, frame, select slide) | scan every wall and curtain wall, `thickness_of` each | `HostIndex` (memo `host-index`), `nearest_host_of(ctx)` |
| `mount` (place), `nearest_wall` (sweep) | scan all walls | same `HostIndex` with `walls_only`; `mount_of`, `nearest_wall_of` |
| Plan pick (reshape, transform, duplicate, select) | `plan::pick` flattens every region and line, allocates, per move | `PlanPick` (memo `plan-pick`) flattened once, gridded; `ctx.pick_element` |
| Annotate `pick_anchor` | iterate walls, columns, opening frames, grids, wall faces | `AnchorIndex` (memo `anchor-index`) |
| Opening preview validity (risk 7) | `accepts` (whole diff incl. an O(openings) scan) per move, and again on click | `placement_issue_among` over the host's `occupants` (memo `occupants`), the very rule `create-opening` applies (`placement_issue` now shares `fit_issue` and `crowds` with it); the click still asks the model once through `Step::write` |
| Split preview validity | `accepts` per move: scans openings, sweeps and all components | host part (no mounted component, ids free) asked once per model at the middle of the wall (`split-host` memo); the part that depends on `t` asked of the wall alone (`accepts_on` a one-wall snapshot). A wall that cannot be split at its middle cannot be split anywhere |
| Component name count | O(components) per move | `family_counts` memo; one lookup |
| Place/sweep/offset/split-beam `accepts` | not changed: `create-component`, `create-wall-sweep`, `offset-wall`, `split-beam` diffs read a few records by id (O(log n) lookups, no scan, verified in their `🔺️diff` files) |

Not per move, left alone: `chain`/`area`/`point`/`route` default-name counts and `space_at` run once per click or commit (`route` and `point` previews only call `snapped`, which is now indexed). `transform.target()` is `snapped` plus `ghost` marks of the moved elements (O(selection), inherent). The frame tool's section-surface hit scans the curtain walls of the model (a handful) and is left.

Exclusion in a snap is checked only for candidates that would win, O(|exclude|) each, so moving a very large selection costs a few hundred string compares per move.

## Tests (all with the old algorithm kept as oracle)
- `🧲️snap/🧪️tests/🔬️unit`: `brute` (the removed enumeration) against the index, one-shot and cached, on the room, the room with grids, a 8x6 lattice, three storeys, four tolerances, with and without exclusions and extra corners, over a 57x43 lattice of pointers; scaling (`visited` on 50 versus 5000 walls); invalidation by derived stamp and by supplied identity.
- `🪟️opening`: `HostIndex` against `nearest_host` (room and lattice), `visited` scaling on 50 versus 5000 walls, preview validity against `accepts_on` for window, door and void over every offset of a host holding two openings.
- `🔪️split`: `splits` against `accepts`, with and without identity, over walls carrying a component or an opening, a degenerate wall, a missing wall and `t` from -0.5 to 1.5.
- `🪑️place`: `mount_of` against `mount`, `family_counts` against the scan. `🧷️sweep`: `nearest_wall_of` against `nearest_wall`.
- `🎭️modes/✏️edit/🪟️windows/🗺️plan`: `PlanPick` against `plan::pick` on every view of the demo model. `📏️annotate`: `AnchorIndex` against the old scan (copied into the test).
- `🧭️session`: `Memo` made once per identity, never without one, dropped on a new identity.
- `🗂️spatial-grid/🧪️tests/🔬️unit`: grid against brute force on random scatters (several cell sizes, long items, empty and degenerate), reported once, cost independent of far items.

## Changed files
See the list at the end of the ticket summary; main nodes: `🧲️snap`, `🧭️session`, `🪟️opening`, `🔪️split`, `🪑️place`, `🧷️sweep`, `📏️annotate`, `🏗️frame`, `🎯️select`, `✂️reshape`, `🚚️transform`, `👯️duplicate`, `📐️plane` (`axis_bounds`), `🦀️.rs` (owner, identity), plan window (`PlanPick`), `🧬️mutations/📍️placement` (`occupants`, `placement_issue_among`), fixture (`lattice`), framework `🗂️spatial-grid` and its wiring in the geometry crate.

## Results
Not yet verified by a compiler or test run. Status at hand-off:

- Every attempt to compile through `repo cargo` ended before rustc ran, for two infrastructure reasons and not because of source errors:
  - `Internal error: Cargo workspace path escapes repository: ../../.l/<id>/s/repo-N/...Cargo.toml`. This happens with `--manifest-path` and also when run from the workspace directory. The coordinator's combined compile (`combined-1.log`) hit the same error.
  - Exit 137 (memory guard kill, critical memory pressure) on several runs.
- `repo test-rust` cannot select the gestures-tests crate or the new geometry `spatial_grid` module, because neither is a workspace member it resolves.
- Expected compile risks to check first: borrow and lifetime in `SnapCache::index`, the `snap_in` match, workspace lints that deny warnings, and the `refused.len() >= 2` assertion in the split test.
- Scaling tests (visited candidates, 50 vs 5000 walls) are written and assert bounded visits, but their measured numbers are not recorded yet.

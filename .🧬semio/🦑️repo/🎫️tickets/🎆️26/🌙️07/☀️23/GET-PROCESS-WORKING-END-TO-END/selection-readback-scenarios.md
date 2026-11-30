# Selection Readback Verdict and Place, Viewer, Docs Scenarios

## A. `interaction selection lost reason=store-readback-lost` (steps, history, place)

Verdict: not a leak. The pick is intact; the verdict was wrongly recorded.

- Dispatched, validated and stored selection is `geometry=object:X` in every failing line. The readback is `geometry=object:X;vortex=object:X`.
- `vortex` is the framework-owned mirror that `interaction_selection_snapshot` lays over every app's state (`overlay_leftover_ids_into_vortex`). Process 3D declares `geometry`, not `vortex`, so the mirror is a projection of the same id, never a second selection. No second domain carries an older or foreign id, so there is no cross-domain leak (Select All / multi-domain picks put the same ids in both).
- The comparison in `revalidate_and_persist_interaction_state` judged the readback against a dispatched witness that had the undeclared `vortex` already stripped (`interaction_without_undeclared_domains_v1`), so the mirror alone made `readback != dispatched`.

Fix at the root (the comparison, not the message): `interaction_readback_of_dispatched_domains_v1` compares only the domains the dispatch named; a dispatched domain that is missing or emptied still reads as a loss.

- Product: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/🧭️topology/🦀️.rs:453` (helper), used at `🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs:252`.
- Native law (added): `a_vortex_mirror_in_the_readback_does_not_make_an_intact_pick_read_as_lost` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🕹️interaction-selection-laws/🦀️.rs` (intact mirrored pick is not a loss; an emptied dispatched domain is `store-readback-lost`). Not executed: the capacity queue never admitted a plugin crate build.
- The helper was already present in the tree from a concurrent edit (23:08); the published hub wasm (21:58) predates it, so the console line still appears until the hub is rebuilt. Rebuild requested in `🗑️generated/rebuild-request-selection.txt`.

## B. place PL4/PL5/PL6

Harness defect, not product. The canvas fills the viewport, but `document.elementFromPoint` over it returns the `DIV.h-full.w-full` wrapper inside `.semio-world-3d-host`, never the `<canvas>`, so the free-point search (`=== canvas`) found nothing (diagnostic `l0-pldiag`). The workpiece is drawn (50354 canvas pixels). The helper now accepts a hit that is the canvas, an ancestor, a descendant, or anything inside `.semio-world-3d-host`.

Result `l2-place`: PL0 to PL7 all pass (one Cut step added, utility back to `select`, step selected, Inspection shows Machine saw, Capability cut, Kind Cut, Enabled true). The only remaining failure is the A console error (same readback verdict from the placed step).

## C. viewer V4/V5

Harness defect after the shell rework, not product.

- The `Open with…` command no longer exists. The Artifact command group now offers `Edit with…` and `View with…` (`open-artifact-with-editor` / `-viewer`, `🛠️ShellHelpers/🎛️command-registry`), which open Settings, Default apps with the sections `OPEN WITH… — EDITOR` and `OPEN WITH… — VIEWER` (diagnostic `l3-vdiag`). `openWith()` in `actions-preload.js` now defaults to `View with…`.
- Export Document and Import Document are present in the viewer's Transfer group (`command.app.process…#viewer`); `actionSet()` returns `["Copy","Import Document…","Export Document"]` (V5's earlier `["Copy"]` was the aftermath of V4's failed reveal).

## D. Reruns

See the results table below.

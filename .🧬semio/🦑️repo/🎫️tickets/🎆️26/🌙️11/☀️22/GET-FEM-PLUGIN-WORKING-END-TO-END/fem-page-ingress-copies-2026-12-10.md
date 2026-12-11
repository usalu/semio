# FEM page ingress copies (2026-12-10)

## Fixture
`🌎️hub/🧩️compositions/🏗️fem/🧪️tests/🔬️page-ingress/🦀️.rs` (mounted from `🌎️hub/🧩️compositions/🏗️fem/🦀️.rs`, run with `-p semio-hub-fem --lib page_ingress_tests`). It drives the FEM router plugin through `poll_kernel_owned` (the entry behind the wasm `semio_owned_poll_v1` export): open the 3D editor instance, mount window and panel surfaces with the host view context the shell sends, deliver one `AppCommand::Command` page (`interactionSelect`, `method pick`, one element target), then poll until quiet. Per turn it prints retained-clone items, bytes and work units (the ledger the browser receipts report). `poll_kernel_owned` is re-exported in `plugin 🦀️.rs` `reactor_turn_laws`.

## Reproduction
The page route reproduces the MB-scale copies natively: first turn after the page 15 to 47 k items, 5.3 to 9.1 MB (view with 12 tree windows, 3 to 12 surfaces), against 202 to 326 items / 150 KB for the direct `handle_action` fixture.

## Root cause
`OriginalSurfaceRefresh` (`⚛️reactor/🪟️surfaces/native.rs`) re-projected the command's host view onto EVERY mounted surface (one whole-view retained clone per slot, then one whole-view retirement of the displaced projection per slot), also when the view had not changed since the last refresh. Cost was surfaces x view size: 12 surfaces with the shell's view (roster, utilities, open tree containers, panel json) = 54 198 items / 12.2 MB for one pick; it grew with surfaces and with open tree windows. Attribution used a temporary test-side ledger (removed; no probe remains in production code).

## Fix
`🛂️manifest/🖼️view-model/🦀️.rs`: `ViewModel::is_window_projection_of` / `is_panel_projection_of` decide field by field (exhaustive destructure, no copies) whether a slot already equals the projection the host view would produce. `native.rs` phases 1 and the slot==len step: a slot (and the registry view) whose stored projection is current is skipped, so an unchanged view costs one small paid unit per surface.

## Laws
- `projection_equality_agrees_with_the_projection_it_replaces` (`🛂️manifest/🧪️tests/🔬️window-view-context`, fixture `projectionMutations` in the shared JSON): equality equals `==` of the real projection for every roster window and the panel under 17 single-field departures. 24 pass in that crate.
- `a_select_command_page_copies_a_bounded_amount_independent_of_the_mounted_surfaces` (hub fem): 12 surfaces vs 3 differ by at most 16 items / 4 KiB per surface, ceilings measured +15 percent: 17 600 items, 6 090 000 B, 6 turns. Passes.

## Numbers (steady pick, 12 tree windows)
| surfaces | before items / bytes | after items / bytes |
| --- | --- | --- |
| 12 | 54 198 / 12.16 MB | 15 323 / 5.29 MB |
| 6 | n/a | 15 311 / 5.29 MB |
| 3 | n/a | 15 305 / 5.28 MB |
Surface count no longer matters. Turns 5 (was 5 to 136).

## Residual (not fixed)
Cost still scales with the command's own view: 0 tree windows 4 712 items / 1.96 MB, 6 windows 10 016 / 3.63 MB, 24 windows 25 913 / 8.6 MB (about 0.9 k items and 0.28 MB per tree window), i.e. the decode and retirement of the command's view_state (metadata, window-view binding, close of the ingress owner). That is proportional to the command's input but heavy; the shell sends the full tree_windows list with every command, so the next step is to stop sending it with non-tree commands or to share the view by Arc. The browser wasm still needs rebuilding to confirm the real 11.6k / 15.1k turns drop.

## Files
hub fem `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml` (dev-deps), `🧪️tests/🔬️page-ingress/🦀️.rs`; framework `🛂️manifest/🖼️view-model/🦀️.rs`, `⚛️reactor/🪟️surfaces/native.rs`, plugin `🦀️.rs`, `🛂️manifest/🧪️tests` (law and fixture). Scripts kept: `pi-test.sh`, `pi-vm.sh`. Lane `C:\t\pi` and logs deleted.

## Residual round (2026-12-11): command view_state cost - NOT done

What was established (no code change in this round; no build was started):

- The first-turn residual is the command's own `view_state`: decode into a `ViewModel` (`OriginalManifestMetadata`: parse to `DslValue`, source admission, projection, owned view, `admit_view_root`), the window-view binding, and the retirement of all of it (`close-exchange`, `metadata` and `window-view` retire frames in the earlier sampled attribution). It scales with open tree containers (about 0.9 k items / 0.28 MB each) and has a floor of 4.7 k items / 1.96 MB with none.
- Scoping the view the shell sends (dropping `treeWindows` for a pick) is NOT safe on its own: the guest uses the command's view as the host view refresh for every mounted surface (`OriginalSurfaceRefresh`), so a stripped view would replace the stored tree-window state of the panels and collapse open containers. The same holds for the projection equality fix of the first round, which only skips slots whose view is unchanged.
- The correct root fix is a content-identity share: the guest keeps the last decoded host view (Arc, with its controlled retirement owned by the instance and closed with it) keyed by a content hash or revision the shell sends in the command page; an unchanged view skips decode, window-view binding copy and retirement, a changed view travels in full once. That is a coordinated change of the shell sender (`🛂️manifest/👁️view-state-and-public-invocation`, `🖼️surface-refresh`, command page writer), the manifest metadata owner (`metadata.rs` phases 11 to 12), the instance lifetime (retire the cached Arc at close, see `plugin_surface_capture_held`), and the language-agnostic wire fixture. It touches the retained-ownership machinery that three peers are editing, needs a cold wasm and native rebuild per iteration (about 45 min each under current load) and was not attempted blind.
- Next steps in order: (1) re-add a test-only retained-clone attribution (a test-side wrapper, never in production crates) to split the 4.7 k floor between decode, binding and retirement; (2) implement the hash-keyed view cache in the guest with a law: a pick with N open tree windows costs the same as with 0 (current numbers: 4 712 / 10 016 / 15 305 / 25 913 items for 0 / 6 / 12 / 24 windows); (3) shell sends the hash and omits the view when the guest acknowledged it; (4) drop the ceilings to measured +15 percent.

The law and ceilings of the first round stand (17 600 items, 6.09 MB).

## Residual round, implemented (2026-12-11): the host view is shared by content identity

Design as built (the wire is unchanged, so the shell needs no change and there is no compat layer): the guest keeps the decoded host view of the last action command in the instance's surface registry (`SurfaceContexts::view_cache`, key = SHA-256 of the command's view bytes). A command whose view bytes hash to the cached key adopts that view and skips the parse, the owned view and its admission, the retained clone and the whole-view retirement; a changed view is decoded in full once and replaces the cache entry (the displaced one retires through the funded displaced lane). The cache is retired at instance close (`close_original_unit`, `original_terminal_is_empty`).

Findings on the way:
- The view the finished command holds is aliased (strong count 2: the reserved job keeps a lease), so the cache cannot require unique ownership. `OriginalWindowViewBinding` rewrote three view fields in place and needed a unique Arc; a shared view now takes a read-only path (`advance_shared`) and is only reused when `ViewModel::is_bound_to(window, kind)` proves the three fields already hold the addressed window's binding; otherwise the cache entry is dropped and the view decodes normally.
- Only action commands use the cache (their binding rewrites the same fields every time); other command kinds never see a bound view.

Code: `🛂️manifest/🖼️view-model/🦀️.rs` (`is_bound_to`), `⚛️reactor/🪟️surfaces/🦀️.rs` and `native.rs` (cache, take/put, close), `⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/` `metadata.rs` (arm/probe/take_view_for_cache), `🦀️.rs` (probe before the metadata advance, stash before the receiving close), `window-view.rs` (shared path), `🧰️ops/📦️packages/🦀️rust/Cargo.toml` (`semio-framework-hash`). The attribution split (step 1) was not done: the cache removed the cost without it.

Results (steady pick through the command page, 12 surfaces):

| open tree windows | items before | items after | bytes before | bytes after |
| --- | --- | --- | --- | --- |
| 0 | 4 707 | 938 | 1.96 MB | 0.549 MB |
| 6 | 10 016 | 938 | 3.62 MB | 0.550 MB |
| 12 | 15 318 | 950 | 5.29 MB | 0.555 MB |
| 24 | 25 908 | 938 | 8.61 MB | 0.551 MB |

Laws (hub fem, both pass): `a_select_command_page_copies_a_bounded_amount_independent_of_the_mounted_surfaces` now also asserts 24 open tree windows cost the same as 0 (at most 4 items / 512 B per window), that a changed view is decoded in full (more than 4x the cached repeat) and then cached again, and the absolute ceilings dropped to measured +15 percent: 1 100 items, 640 000 B, 6 turns (was 17 600 / 6.09 MB). `a_projection_is_bound_to_its_window_and_nothing_else` (view-model crate, 25 pass in that crate).

Not run: the framework's own ops-crate unit laws (`semio-plugin-runtime-ops` is not a member of the reachable workspace); the wasm build and browser re-measure are the coordinator's. The remaining ~0.55 MB / 940 items per pick is the command's job, commit and publication, not its view.

READY FOR WASM

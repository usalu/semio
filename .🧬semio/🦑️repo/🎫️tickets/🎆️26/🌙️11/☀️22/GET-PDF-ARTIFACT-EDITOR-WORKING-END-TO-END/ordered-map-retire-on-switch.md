# Ordered-map root dropped on editor retirement during app switch

## Symptom
`switchToPluginApp: predecessor stdio-pdf/s.stdio.pdf@1.7/*#editor retirement failed ... ordered-map root must be explicitly retired before drop: OrderedMap<Option<String>> len=6`.

## Root cause
`OrderedMap<Option<String>>` is `ViewModel::active_utility_by_window_id` (one entry per window instance, 6 for the PDF editor). The per-instance `SurfaceContexts` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/`) parks the decoded view of the last command in `view_cache: Option<([u8;32], Arc<ViewModel>)>` (`put_view_cache`, called after every typed command, so after open or create document).

The original close path (`close_original_step` / `close_original_unit`, driven by the cleanup pump) retired `displaced`, `slots` and `view_state` but never `view_cache`, and `original_terminal_is_empty` did not list it. Close therefore reported terminal while the cache still held the sole `Arc<ViewModel>`; dropping the instance dropped the live ordered map and panicked in `reactor.poll`. Only the cold `retirement_seed` handled `view_cache`.

## Fix
`native.rs`: `close_original_unit` now moves `view_cache` into `displaced` (when it is the last owner) through a paid `retire_metadata` unit, after which the existing displaced retirement retires it like its siblings. `original_terminal_is_empty` and `close_census` include `view_cache`.

## Test
`original_close_retires_the_parked_command_view_cache_before_the_registry_drops` in `⚛️reactor/🪟️surfaces/🧪️tests/🪟️surface-context-lifecycle/🦀️.rs` (crate `semio-plugin-plugin-program`). It parks a view with a nonempty utility map, drives `close_original_step` through a fixture caller `retirement_turn`, then drops the registry. Before the fix the drop panics; after, it passes. The crate gained the `testkit` feature of `semio-framework-job` as a dev-dependency for `OriginalJobFixtureCaller`.

# RTO result (12/11 Midday): semio-plugin-runtime-ops

## Done
- The 15:01 peer edit (custody/manifest `🦀️.rs`, `metadata.rs`, `window-view.rs`: a decoded-view cache keyed by the SHA-256 of the command's view bytes) was never finished; completed it:
  - `Cargo.toml` of `semio-plugin-runtime-ops`: added `semio-framework-hash = { workspace = true }` (root workspace already declares it).
  - `ViewModel::is_bound_to(window_id, window_kind_id)` in `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs`: true when the three window fields (windowId, activeWindowKindId, activeUtilityId) are exactly what selecting that window instance would write, and the roster carries that instance with that kind.
  - `SurfaceContexts::take_view_cache(&key, accept)` / `put_view_cache(key, Arc<ViewModel>)` in `⚛️reactor/🪟️surfaces/🦀️.rs`: one-entry cache field `view_cache`; take removes the entry and returns it only when the digest matches and `accept` passes; a refused, stale or replaced entry whose Arc is unshared goes to the funded `displaced` retirement (never dropped live); `retirement_seed` hands the cached view to `displaced` too, so the close assertions stay valid.

## Verified by
- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p semio-plugin-runtime-ops` (lib, before my edits: 3 errors E0433/E0599) and after: `check -p semio-plugin-runtime-ops --tests` exit 0 (warnings only).

## Not done
- `check -p semio-os-mcp --tests` now fails further down, in `semio-plugin-instance-typed-ops` (not mine): E0425 `semio_plugin_retained_command_operation::typed_operation::with_forwarded_identity_work` does not exist (called in `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs:203`; the owner crate `🧵️retained-command/🔄️full-operation/🦀️.rs` only has `MountedIdentityWork`). Another half-landed peer feature (identity-work lending for mounted publication authoring); needs its author or a dedicated lane.
- No unit test for the view cache semantics was run or written (compile-verified only).

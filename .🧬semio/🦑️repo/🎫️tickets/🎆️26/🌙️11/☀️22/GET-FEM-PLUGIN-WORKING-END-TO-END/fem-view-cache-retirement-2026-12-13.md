# 🗃️ FEM Guest Panic on Instance Retirement: Shared View Cache (2026-12-13)

## Symptom

In the full matrix `full-1213b` on the clean component, three rows fail, all with the same guest panic: `2d.role.viewer-editor`, `3d.role.viewer-editor` and `2d.io.import-archive`. The behaviour itself is right in all three. On 12-12 (`h1212a`) the role rows passed without the panic.

```
switchToPluginApp: predecessor fem/s.fem.fem2d@1/*#editor retirement failed
plugin.guest-panic: ordered-map root must be explicitly retired before drop:
OrderedMap<core::option::Option<alloc::string::String>> len=2 (reactor.poll at semio-framework-value-ordered …/🦀️.rs:105:57)
```

Probe: `matrix-v3/viewer-panic-probe.mjs [2d|3d]` switches to Viewer and back and prints the full message, which the matrix row truncates.

## Root cause

The map is `ViewModel.active_utility_by_window_id` (two windows, so len 2), the same field as the 12-11 panic, but the owner is different. The comparison fix of 12-11 (`shares_host_context_with`) is still in place.

Switching roles or importing an archive retires the predecessor app instance, and so its `SurfaceContexts`. Its `retirement_seed` (`⚛️reactor/🪟️surfaces/🦀️.rs`) handled the command view cache like this:

```rust
displaced.extend(view_cache.and_then(|(_,view)|Arc::try_unwrap(view).ok()).map(Displaced::View));
```

The cached `Arc<ViewModel>` is shared with the command custody (`ViewLease` in `🎞️command/📥️custody/🛂️manifest/metadata.rs`). When it is not the last owner, `try_unwrap` fails and the `Err` arm drops this handle without retiring it. The last holder then drops a live `ViewModel`, and the `OrderedMap` drop guard fires.

The 12-11 04:33 version of the file (`.cache/f/lost/1797000304641-000000-g1-server`) already had the right design: the cache goes into `SurfaceContextsOwned` as `Option<native::ViewLease>`, whose `ArcLeaseRetirement` retires a shared `Arc` through its lease. `native::ViewLease` still exists, with no user left. The variant with `try_unwrap` arrived with the 12-11 19:04 rewrite (take/put cache methods moved).

## Fix

`SurfaceContextsOwned` carries `view_cache: Option<native::ViewLease>` again, and `retirement_seed` hands the cached view over as a lease instead of `try_unwrap`-or-drop. `cargo check -p semio-plugin-plugin-program --target wasm32-wasip2` passes.

## Verification

`rebuild-and-verify-1213.sh c`: rebuild and publish, the three rows alone, then the full matrix into `🗑️generated/full-1213c`. Results: see `post-crash-reverification-2026-12-08.md`, section 2026-12-13.

# Ordered-map drop panic in the demo-edited scenario

## Symptom
`ordered-map root must be explicitly retired before drop: OrderedMap<Option<String>> len=7`
raised in `reactor.poll` while the predecessor editor instance closes after the archive import
(`switchToPluginApp: predecessor ... retirement failed`).

## Method
Reproduced against the running playground with `ordered-panic-stack-smoke.ts` (patched copy of
`bim-browser-smoke.ts`, dumps the wasm stack). The guest has no name section, so frames were
mapped by following call edges and panic-location statics in the wasm:
close pump (`cleanup-turns/🦀️.rs` `plugin_step_close_cleanup`) -> `runtime_close_retire_cell`
-> `drop(cell)` -> `RuntimeAppCell`/`AppInstance` drop glue -> `Arc<ViewModel>` drop_slow
-> `ViewModel` drop -> `OrderedMap` drop.

## Root cause
`SurfaceContexts.view_cache: Option<([u8;32], Arc<ViewModel>)>` parks the decoded view of the last
command. It is a surface-registry owner, but `close_original_unit` and
`original_terminal_is_empty` in `⚛️reactor/🪟️surfaces/native.rs` never visited it. A close that ended
with a nonempty cache passed the terminal check and `drop(cell)` freed the last `Arc<ViewModel>` live;
the shell always sends 7 window ids, so the maps are nonempty and the Drop assertion fires.
(Framework tests use empty maps, hence no earlier failure.)

## Fix (already present in the working tree from a peer, uncommitted)
- `close_original_unit`: when `view_cache` is set, take it and push it as `Displaced::View` via
  `Arc::try_unwrap` (a non-unique Arc is only an alias; its last holder retires), paid with
  `retire_metadata`, before the slot walk.
- `original_terminal_is_empty` and `close_census` now include `view_cache`.
- Test `original_close_retires_the_parked_command_view_cache_before_the_registry_drops` in
  `⚛️reactor/🪟️surfaces/🧪️tests/🪟️surface-context-lifecycle/🦀️.rs`.
Drop assertion untouched; no `mem::forget`/`ManuallyDrop`.

## Status
The running component (built 2026-12-13 23:36) predates that fix, so it still panics.
I did not edit repo sources. `repo test-rust` could not run: the generated-source producers fail on a
truncated peer file (`🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`,
missing export `retryArtifactCompilerTempfailV1`). No cargo check was run.

## Rerun
Rebuild the BIM component (`semio_hub_bim_component`, crate `semio-plugin` and dependents) once the
tempfail file is restored, run
`repo test-rust semio_plugin::surface_context::tests::original_close_retires_the_parked_command_view_cache_before_the_registry_drops`,
then rerun the demo-edited scenario.

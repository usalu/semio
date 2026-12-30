# 🔎️ Type check by reading, landing steps 1 to 4

Read: every changed line of the 59 files, with surroundings. **Nothing was compiled**: only syntax was checked with `rustc -Zparse-crate-root-only`. No `tsc`, no test run.

**State 17:55:** all three fixes and the `install` doubt are now in `IMPORT-SAFETY/import-safety.patch`; the corrected copy is gone.

## Certain errors: 3, all from step 3, all fixed in `LANDING-ALL/import-safety.landing.patch`
| # | File | Why it does not compile | Fix |
| --- | --- | --- | --- |
| 1 | `🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🧷️command-routes/🦀️.rs` line 31 | Calls `crate::docs_instance_root::document_importing_fault`. The file belongs to the crate `semio-plugin-instance-docs-envelope`; the module is in `semio-plugin-instance-docs`, which depends on the envelope crate. **Stops the plugin runtime and everything built on it.** | The function now lives in the envelope file; `docs_instance_root` re-exports it, so all other callers stay as they are |
| 2 | `…/📖️pdf/…/📄️natural-route/🦀️.rs`, law `…applies_waiting_changes_after_every_outcome` | `app.snapshot().and_then(…)`: `snapshot()` answers a `Result`, the closure an `Option` | `app.snapshot().ok().and_then(…)` |
| 3 | same file, law `…refuses_a_command_caught_mid_dispatch_by_a_load` | `assert_ne!` compares an owned snapshot with `&loaded` | `loaded` |

2 and 3 stop only the natural-route test crate. No assertion was loosened. Steps 1 to 4 and then every later group up to 36 apply on a private clone with this copy (state of the patches at that moment). It was made from the owner's `import-safety.patch` of 17:29 (sha256 `48af5fba…`); if the owner changes theirs, make the copy again.

## Doubts only a compiler or a test can settle
- `🪪️seed/🦀️.rs` test (step 2): types fit; whether the hand-made `StepContext` is accepted at run time by `OriginalToolSourceBinding` was not checked.
- `🧺️sources/🦀️.rs` (`install`): `&mut *target` is taken while some fields of the target are not written yet. It should compile, but a reference to partly uninitialised memory is not sound Rust. Writing `media.birth_revision` after the last field, or through `addr_of_mut!`, avoids it. Not changed.
- `drop(mount_natural_import(…).await)` drops a `Copy` value: a warning, not an error (workspace lints only warn).

## Checked, with counts
- **`CapabilityExecution.view_only`**: 4 Rust places outside tests and 2 in tests, all use `..Default::default()` or `default()`; TypeScript: 1 literal, updated.
- **`MediaTransfers`**: 3 new fields; the only literal (`with_backing`) and the field list `original_empty_fields!` have them.
- **`document_loading_refusal`**: 5 callers (app, typed command, 2 in actions, folder-reload test), all pass 4 arguments.
- **`PluginApp`**: 4 new methods, all with defaults; 1 direct implementation, 3 delegates that the `dyn_enum` macro forwards. `&Fault` and async methods are allowed by that macro.
- **Renamed** `plugin_document_archive_maintenance_is_runnable`: 2 callers updated, old name gone. `advance_atomic_document_backbone`: 1 caller, gets `identity`.
- **Backbone**: new methods, `Clone` of the channel owner, visibility of `atomic_wire_front`, test imports, `serde_json` as test dependency.
- **Fault conversions**: `From<Fault>` exists for `OriginalTurnFailure` and `MediaArtifactOperationFailure`; `plain_refusal` answers `Option<&Fault>`.
- **Crate borders** of each new `semio_plugin_…::` path (jobs, docs, envelope, dispatch, members, typed operations): dependency present in every `Cargo.toml`. No new dependency, so no `Cargo.lock` change.
- **Borrows** in the changed functions of `atomic-receive`, `document`, `producers`, `picker-publication`, `manifest` custody, `natural-source`.
- **TypeScript**: new modules and imports, `useOpenDocument` (1 caller, passes `showTransientNoticeRef`), the new label in both languages and the type, `TypedOperationRouter` parked entries, job receiver. No error found.

## Not checked
- wasm and Windows builds beyond reading: the changed Rust adds no `cfg` of its own except test modules.
- Lints and warnings, macro expansion, trait bounds of generated code, whether the tests pass.

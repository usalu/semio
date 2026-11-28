# 🧭️ gismap Whole-Map Inference Test Failures

From the ticket `26/11/27/SPLIT-PDF-OUT-OF-THE-STDIO-DRAWING-EXPORT-AND-IMPORT-UMBRELLAS` (2026-11-28).

## Where

- Crate: `semio-s-artifact-gis-gismap` (manifest `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml`)
- Test target: `--lib` (unit tests mounted from `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🔬️unit/🦀️.rs`, module `tests::`)
- Command: `repo cargo -- test --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.toml --lib -p semio-s-artifact-gis-gismap -- tests:: --test-threads=1`
- Result: `19 passed; 3 failed; 60 filtered out`

## Failing tests

1. `tests::language_neutral_vectors_match_geo_bounding_rect_oracle_and_stable_payload`
2. `tests::malformed_snapshot_is_a_structured_execution_error`
3. `tests::service_enforces_work_recursion_and_cancellation_identity`

All three panic the same way:

```
panicked at semio-framework-job-testing-caller-0.1.0/../../🦀️.rs:198:59:
original fixed fixture caller requires paid terminal closure
```

## Cause

- The panic comes from `impl Drop for OriginalJobFixtureCaller` in `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs`, which another session changed on 2026-11-27 at 21:33.
  - The caller must now be retired explicitly: `parent` must be `None` at drop.
- The gismap test helper `in_turn` (lines 10–16 of the unit test file, last changed 2026-11-22) admits a caller and runs one `turn`, but never calls `caller.retire(stock)` before it drops the caller.
- The likely fix is in the test helper: retire the caller after the turn (`caller.retire(stock);` before `output.expect("turn ran")`). This follows the framework's new closure contract. I did not apply it.

## Is the pdf split responsible?

No.
- The pdf split does not touch the unit test file, `in_turn`, the inference service or the framework job caller.
- In the gismap lib, the pdf split changed only:
  - the artifact declaration: it removed the pdf composer capability and added `declaration_from`;
  - the io registry: it removed the pdf row and made `rebuild_native_snapshot` public;
  - the pdf re-exports.
- The panic is raised in the framework caller's `Drop`, independent of any pdf code.
- I could not run a baseline without the change, because the shared tree forbids reverting. This verdict comes from reading the code, not from a baseline run.

## Also seen in the full `--lib` run (not isolated)

- `gis-map-window-ownership-law` overflows its thread stack (`fatal runtime error: stack overflow, aborting`, SIGABRT).
  - This aborts the whole test binary, so the three failures above lose their output when the lib runs unfiltered.
  - It is outside the pdf split as well; the window-ownership code was not touched.
- `semio-s-artifact-gis-gismap-gismap` (the viewer mirror) does not compile its unit tests: `🧪️tests/🔬️unit/🦀️.rs:152:28` expects `Arc<ViewModel>` but finds `ViewModel` (`meta.view_state = Some(view.clone())`). This is an upstream `ArtifactAppMeta.view_state` type change.

# Empty example did not clear the document (GIS Map window ownership law)

## Cause
`setActiveExample("")` is a document load: `set_active_example::handle` returns `document_load_emit(...)`, one `Effect::LoadDocument` and no mutation rows (event-sourced, not CRUD). By law (`api-stepped-document-load.md` section 4) a command only publishes that effect; the host applies it through the document archive door (`load_document`: stamp, admit, poll, acknowledge). The fixture dispatch lane (`dispatch_original_fixture_command` + `settle_registered_typed_operation`) is not a host: it records the effect in the receipt and applies nothing, and no code under `plugin/` applies it in-instance (only the pane-smoke law and the archive-door tests do it by hand).

The GIS tests dispatched the command and asserted the document had changed, so they were wrong against the law; the upstream path and the example definitions (empty id resolves to `GisMapSnapshot::default()`) are correct. The gis2d twin `set_active_example_loads_the_document_without_history` had the same flaw. Every other artifact's `setActiveExample` test (flow, raster, remodel, trinity, generation3d) asserts the published effect, not an applied document; `grep "empty example did not clear"` matches only the window law, so no other artifact regresses.

## Fix (root: one framework helper, the fixture plays the host)
- New `load_published_documents(app, effects, identity, cx)` in `plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs`, re-exported from `artifact-app-laws/🦀️.rs`: each `Effect::LoadDocument` of a settled receipt crosses `load_document` in publication order; returns the count.
- GIS Map window law `dispatch` and the gis2d unit-context `dispatch` call it after settling; receipts still carry the effects, so effect-shape assertions are unchanged.

## Verify (cargo lane)
`repo cargo --lang=en --store=shared --configuration=prototype -- test -j 4 --manifest-path <abs gismap Cargo.toml> -p semio-s-artifact-gis-gismap --lib map_window_ownership -- --test-threads=2`
then `-p semio-s-artifact-gis-gismap-gis2d --tests` for `set_active_example_loads_the_document_without_history`.

Not compiled (no cargo run). Residual risk: a whole-document load may reset window registries, which later law steps (SetCamera on `left`, reopen from captured packs) must tolerate.

## Follow-up: `gis-map-window-ownership-law` overflowed its stack after the clear passed
Read-only analysis (no cargo):
- Not recursion. `load_document` builds a `members: []` archive (`document_load_archive`), admits it and polls `poll_document_archive_load` to terminal (merge goes through the members/command ctx, not `dispatch_emit`). The load publishes no further `LoadDocument` and never re-enters the typed dispatch, so `load_published_documents` cannot loop. The same helper path runs at the same 8 MiB in the remodel window-ownership law (`load_document` on a reopened app), and the neighbouring GIS test passes.
- The law thread is spawned with 8 MiB like every peer window law (cad, flow, remodel, block); no declared budget says it is undersized, so the size is left alone.
- The earlier overflow noted in `gismap-inference-failures.md` was the caller-`Drop` double panic aborting the binary, since fixed by the genesis `close_owned_phase_witness`. This overflow is new only because the law previously died at the clear: everything after it (the demo reload, `SetCamera`, the reopened app, pack restore) had never executed.
- Most plausible cause, unconfirmed: in the unoptimised profile an `.await` first builds the callee future on the stack, so the nested `load_document` -> settle -> archive-load state machine (plus the demo document) became one large temporary stacked on the law's frames.
- Root fix applied: `load_published_documents` heap-pins each load (`Box::pin(load_document(..))`) and the law's `dispatch` heap-pins the helper call, so only pointers sit on the thread stack.
- Not proven. If it still overflows, take the frame instead of guessing: run the test binary under `lldb -b -o run -o "bt 40" -- <binary> map_window_ownership --test-threads=1` (binary path is in the log line `Running unittests`), which names the recursing or large frame; then fix that frame at its source.

Verify: `repo cargo --lang=en --store=shared --configuration=prototype -- test -j 4 --manifest-path <abs gismap Cargo.toml> -p semio-s-artifact-gis-gismap --lib map_window_ownership -- --test-threads=2`

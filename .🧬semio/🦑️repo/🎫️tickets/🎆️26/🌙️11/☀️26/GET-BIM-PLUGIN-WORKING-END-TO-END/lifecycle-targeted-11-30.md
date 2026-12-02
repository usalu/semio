# Lifecycle Targeted Verification

The BIM instructions define a single model artifact and no BIM-specific engine. The prior lifecycle report identified one publication stall and an unverified history-wire fix. The editor and viewer producers still call `persisted_document_store_owners`; neither history test has been rerun to validate that fix.

Repeatable invocation from repository root:

```sh
repo cargo --store=shared --configuration=prototype -- test --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml -j 1 -p semio-s-artifact-bim-model-gestures-tests a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field -- --nocapture
```

The snapshot captured a bounded temporary mutation-apply stage probe. The live file was restored and checked: no lifecycle probe or PROBE marker remains there. The snapshot reported three unrelated files changed during capture. Cargo ignored `-j 1` because its external jobserver controlled parallelism. At cancellation the build was compiling framework kernel and 2D and stdio IFC catalog units; the test binary had not run. The runner reported 651 units: 95 local hits, 9 fleet fetches, 455 locally compiled, 92 offloaded. Some results may be cached, but no test outcome was produced. It reported rewriting the model Cargo.lock and a concurrent edit; the live version was retained. The command was cancelled gracefully at the parent’s request because of critical memory pressure; SIGINT/SIGTERM cancellation released leases.

The runner subsequently reported 112 of 173,489 used files changed on the live tree during the run, so any eventual snapshot-based result would not verify the current tree.

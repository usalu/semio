# Stdio Member Carve, 2026-12-04

Status: NOT CARVED. Baseline measurement is still running; no source file was changed and nothing was staged or landed. The live tree is untouched.

## Packages
- Costliest: `semio-s-artifact-stdio-semio-model-member` (subset `model`).
- Small representative: `semio-s-artifact-stdio-semio-value-member` (one `Value` variant; audio is identical in shape).
- Command: `/usr/bin/time -l repo cargo --store=shared --configuration=release -- build -p <pkg> --target wasm32-wasip2`.

## Baseline (value member)
Started 13:22 and still running at 14:03. The build first waited about 12 minutes at the capacity gate (host swapping, Play build resident, `need 1536 MB` reservation), then waited on the edit-health gate, and is now cold-compiling the framework dependency crates (`semio-framework-value-*`), which the member crate needs before its own unit starts. No peak RSS, wall time or `.rlib` size exists yet for either crate. The log is `🗑️generated/carve-base-value.log` (a tool-generated output; delete it when the ticket is done). The model crate has not been started, because only one crate is compiled at a time.
`cargo llvm-lines` is not installed and installing it is outside this task; `-Z self-profile` would change the rustflags and invalidate the shared unit cache during a Play build, so neither was run.

## Design findings (from reading, not measured)
- `space_members!` itself is mostly match-delegation; its enum-level `MemberOpenOperation` and the `SpaceMember`/`ReferenceSpaceMember` delegation are small per-variant arms. Carving the macro text alone cannot remove a meaningful share of the cost.
- The cost sits in the generic code the macro instantiates: `InitialMemberStoreOpen<F,P,M,C>` (`🧩️composition/🚪️open/🏭️operation/🦀️.rs`, about 880 lines) and `ArtifactStore<P,M>` with its `SpaceMember` implementation. Their fields embed `P`/`M`-typed owners, hydration and snapshot values, so every unit monomorphizes the full state machine and retirement logic.
- A real carve needs a non-generic core: a phase machine owning erased snapshot, hydration, owner and retirement objects behind object-safe traits, with `P`/`M`/`C`-specific decoding and validation as thin adapters. That touches the retirement accounting (`ownership_is_empty`, `retirement_demands`, `close_owned_field`) that guarantees bounded demand, ownership and cancellation, and `ArtifactStore<P,M>` in the engine crate. It is a multi-crate refactor, not a macro edit, and needs the measurements to justify it.

## Process
Per the coordinator, the carve will be prepared as a staged changeset (`repo land checkout <stage> <path>`, stage under the scratchpad because the ticket folder must not hold checked-in source copies), checked with `repo stage typecheck` and `repo stage test`, and landed only with `repo land` after it passes. No stage exists yet.

## Changed files
None.

## Test results
None run (no change). Pending: store and macro tests, member crate tests, `repo limits <changed paths>`.

## Next steps
1. Let the value baseline finish; then measure model, one crate at a time.
2. If time or RSS is dominated by the `InitialMemberStoreOpen`/`ArtifactStore` instantiations, stage the erased-core carve and re-measure with the identical command; revert (discard the stage) if the drop is not meaningful.

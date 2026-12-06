# Stdio Member Carve, 2026-12-04

Status: STAGED, UNVERIFIED, NOT LANDED. A first carve slice is prepared as stage `🗑️generated/m`. Nothing is type-checked, measured or landed; the live tree is untouched. No baseline exists: run 1 was killed by the host memory warden while queued (log `🗑️generated/carve-base-value-run1-killed.log`, never reached the member crate), and the coordinator then forbade any `repo cargo` while the Play release runs, so the value and model baselines were not repeated.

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

## Stage
- Stage dir: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY/🗑️generated/m` (stage id `m`, 209 characters at the longest absolute path, under the 256 limit).
- Generator: `stdio-member-carve-stage.py` in the ticket folder; it deletes and rebuilds the stage with `repo land checkout` and applies asserted single-match edits, so it fails loudly if the live file changed shape. Re-run it before landing if the live file changed (a stale base is refused by `repo land`).
- Staged file (the only one; no manifest, dependency, owner or fixture change is needed because everything stays inside the existing store crate):
  - `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs` (base sha256 `fc12ccaa12b5904330f439728efecaad80638e45f699a35887d7495effede981`).

## Carve slice in the stage
`InitialMemberStoreOpen<F,P,M,C>` methods were generic although much of their logic touches no `P`, `M` or `C`. Every member crate monomorphized all of it. The slice moves that logic into non-generic free functions compiled once in the store crate; the generic methods become one-line delegations:
- `hydration_stage` (34-arm stage label of the hydration phase, was inline in `Phase::Hydrate`).
- `check_open_authority`, `open_replay_progress`, `history_limits_envelope` (takes `&[MemberOpenDeclaration]` instead of `F::OPEN_DECLARATIONS`), `drive_active_retirement` (takes `&mut Option<Box<dyn ErasedSnapshotRetirement>>`).
- `capture_genesis` with `GenesisCapture` (the whole `Phase::CaptureGenesis` copy loop: bounded chunk copy, hashing and fuel/grant checks), operating on the plain fields it needs.
Bounded demand, grant arithmetic, cancellation checks, ownership of the retained fields and every diagnostic are copied verbatim; `Rejected` results are still routed through `self.reject`, so the phase and diagnostic behavior is unchanged. The doc comments use new unique emojis.

Expected effect: modest. This removes only the type-independent portion of one ~880-line state machine. The dominant remainder (typed owners, hydration, `ArtifactStore<P,M>` construction, the retirement demand/close paths in `close_owned_field`/`retirement_demands`, and the `SpaceMember` impl of `ArtifactStore<P,M>` in the engine crate) still instantiates per member crate; erasing it needs trait-object owners across several crates and should be decided only from the measurements below. If the timed after-compile of model does not drop meaningfully against its baseline, discard the stage (nothing live to revert).

## Changed files
Live tree: none. Ticket folder: this note, `stdio-member-carve-stage.py`, the stage `🗑️generated/m`, and the killed-run log `🗑️generated/carve-base-value-run1-killed.log` (tool output; delete with `🗑️generated` when the ticket closes).

## Test results
None run (typecheck, tests and cargo are on hold per the coordinator).

## Pending command sequence (run only when the Play release is finished and the TXT stage has landed)
1. `repo stage lock .🧬semio/…/🗑️generated/m` (after the TXT stage lands; no Cargo.toml changes are staged, so this should be a no-op, but the order was requested).
2. `repo stage typecheck <stage>`.
3. `repo stage test <stage>` (declared and affected tests, including the store and macro tests).
4. `repo limits` on the staged path.
5. Timed baseline, live tree, one crate at a time: `/usr/bin/time -l repo cargo --store=shared --configuration=release -- build -p semio-s-artifact-stdio-semio-model-member --target wasm32-wasip2`, then the same for `semio-s-artifact-stdio-semio-value-member`; record peak RSS, wall time and `.rlib` size.
6. Timed after compiles of the same two packages from the stage overlay with `repo stage cargo <stage> -- build ...` (same flags, same order).
7. If the after numbers drop meaningfully: `repo land <stage>`; otherwise discard the stage and record the numbers here.
8. Member crate tests: `repo cargo --store=shared --configuration=prototype -- test -p <pkg>` or `repo run <project>:test`.

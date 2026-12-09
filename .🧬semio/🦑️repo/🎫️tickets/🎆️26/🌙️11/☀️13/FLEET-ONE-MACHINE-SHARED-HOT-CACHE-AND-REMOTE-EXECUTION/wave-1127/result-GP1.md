# GP1a: gate over a warm overlay is refused by Cargo source admission

## Cause
- Reference 4f120f78 is `Cargo workspace path escapes repository: <rel>` from `physicalPlan`/`directory` in `🗂️workspaces/🦀️cargo/🟦️.ts`, reached from `cargoWorkspacePreparationInvocationV1` (`read(root, relativePath)`).
- The Rust gate (`rustSpawnV1`, `🏗️build/🦀️rust-change/🚦️gate`) runs `repo cargo` from the live door (`cwd`/`SEMIO_WORKSPACE_ROOT` = live checkout) with an absolute `--manifest-path` into the overlay (`~/.l-H403/o/3f08/warm-1`). The launcher's preparation view keeps `root` = live, so `cargoManifestRelativeV1(root, manifest, env)` yields `../../.l-H403/o/3f08/warm-1/Cargo.toml`. Only a snapshot lane (`SEMIO_SOURCE_SNAPSHOT_RECEIPT`) was an admitted second root; a gate overlay is none. The check ran after the capacity queue (about 29 min), as an internal error (hence the redacted reference, no key, no en/de).
- `repo stage cargo` (`🚉️land/🎭️stage-run/🦀️cargo`, same door shape) has the same latent fault (LN1 report); its file is in CM4q, so GP1a does not touch it. It only needs to add `...rustSourcesEnvironmentV1(door, run.overlay)` to the environment in `stageCargoSpawnV1`.
- Not a recent regression: the lane-only admission (`cargoManifestRelativeV1`) was never extended to overlays; the live-door gate was added 2026-12-02..04 (commits ee3a328d0bc, c7d39e7de94, 3093924cda3) and never ran a Cargo manifest outside the checkout successfully.

## Fix (stage GP1a, /Users/ueli/semio-wave-sp/1206/GP1/a, 7 files)
- `cargoManifestAdmissionV1(root, manifest, env)`: manifest inside the checkout, else inside the snapshot lane, else inside the declared `SEMIO_CARGO_SOURCES_ROOT` (absolute) -> `{base, path}`; anything else throws `refuseProcessV1("refused","cargo.manifest-outside-sources",{path,root,sources})` (public code `refused`, key `process.cargo.manifest-outside-sources`, en and de, names the path).
- `requireCargoManifestAdmittedV1` is called at the entry of `launchRepositoryCargoV1`, before the store, lease or capacity queue: the refusal is immediate. Commands that read no owner sources (lock-only, `metadata --no-deps`) are not asked.
- Preparation reads the manifest, package selection and owner from the admitted `base` (the overlay for a declared root), the synchronize child still runs in the live root.
- Gate: `rustSourcesEnvironmentV1(door, overlay)` declares the overlay for the live door only; `rustSpawnV1` merges it into the child environment. The refusal text is the last plain line of the output, so the existing `group.faulted` summary line carries it as `tail` (cause + path).
- Texts: `process.cargo.manifest-outside-sources` in `🧰️framework/🔨️modules/🏃️process/📖️texts/🔣️.json`.

## Tests
- `🗂️workspaces/🦀️cargo/🧪️tests/🧭️sources-root/`: `🔣️.json` 12 vectors, `🐍️.py` independent oracle (no shared code), `🟦️.ts` (vectors, oracle parity, public refusal en/de naming the path, admitted once declared, gate environment).
- Red: stage `GP1a-red` (tests only) fails on live (missing exports). Green: stage GP1a.

## GP1b
Stage /Users/ueli/semio-wave-sp/1206/GP1/b (after GP1a): `stageCargoSpawnV1` merges `rustSourcesEnvironmentV1(door, overlay)`; test added to the stage-run cargo tests (overlay manifest admitted through `cargoManifestAdmissionV1`, overlay door declares nothing). Precheck OK; proof not run.

## GP1a proof verdict
Pass for all GP1a tests (sources-root 5/5, launcher 12/12, rust-gate 24/24). Failing in the closure, untouched by GP1a, not baseline-verified: process texts unused key capture.entry-command-violation; cargo tests batch publication parse count 5>4 and proctor workspace members.

## GP1c (baseline reds)
- Entry key: `readCapturedRuntimeEntryCommandV1` throws `refuseProcessV1("invalid","capture.entry-command-violation",{count,violations})`; its test asserts the key.
- Parse law: 4 -> 5 in schema const and fixture; extra parse comes from `publishRootDuplicates` (commit 768).
- Proctor members: live is green (probe); overlay `st-GP1-0fa861` lacks Cargo.toml of the proctor package, an overlay closure gap, no source change.
- a-red: sources-root test red (missing export), the two cargo reds are identical without GP1a.

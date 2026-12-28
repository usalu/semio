# CAD Native Rust Semantic Risk Review

## Scope

Read-only semantic review of the new B-rep mutation/bridge modules, CAD geometry inference, and native inspector/Building stats wiring. No Rust build was started because the parent task has a native core/extension compile in progress.

## Fixed production dependency defect

`🧬️schema/🧬️mutations/🧊️create-brep/🦀️.rs` names `semio_framework_artifact_reference::ArtifactRef` in the production `CreateBrep` type. Before this review, `🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml` declared `semio-framework-artifact-reference` only under `[dev-dependencies]`. Cargo does not expose a dev-only dependency to the normal library compilation, so the new production type could not resolve that crate.

Moved the existing `{ workspace = true }` entry into `[dependencies]`; test targets can use normal dependencies, so no duplicate remains. The workspace dependency and locked package were already present through the dev entry, so this changes dependency kind without adding a package or lockfile version.

Independent TOML/source oracle, run through the repo-owned Python runtime:

```text
repo tools exec --light python -- -c '... tomllib.loads(Cargo.toml); check production CreateBrep source import against dependencies ...'
```

Result: TOML parsed; production source import found; direct production dependency is `{workspace=true}`; it no longer appears dev-only. Updated mutations manifest SHA-256: `190688d779d281c9f0385704c1e0c6db22a03663ce823726bd73d5aa6af6c991`.

## Other reviewed seams

- B-rep bridge is mounted through the transformation family root and uses the existing public linked-edit owners. Its test include path resolves to the shared CAD linked-editing fixture. The mutation leaves use existing `ArtifactRef`, `CadBrepsDelta`, `SemioBrepMutation`, and snapshot types.
- Inspector AEC stats use existing inference definitions and public geometry measurement functions. The selected-object iterator passed to structure measurements is exact-size after `Vec` collection, and the cache stores copyable output values behind weak composed-pane identity.
- Shape, energy, and structure computed rows are guarded by exact active extension IDs; selected rows are additionally filtered by pane and authored typologies.
- No further source-backed Rust name-resolution, ownership, or type mismatch was found in the scoped files. This is a source review only, not a compile result.

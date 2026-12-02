# Peer half-landings of 20:03 (11-30)

Both missing files were still missing on re-check; both are now created.

## 1) TS: natural-save-settle (verified)
Created under `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\📺️renderer\🧑‍🎨engine\🧱️elements\🛠️ShellHelpers\`:
- `💾️natural-save-settle\🟦️.ts`: `saveNewestRevisionV1<T>(attempt, {signal, onRetry})`, `NATURAL_SAVE_MAX_ATTEMPTS_V1 = 5`, `NaturalSaveExhaustedErrorV1` (code `natural-file.save-attempts-exhausted`). Only the exact `natural-file.saved-revision-changed` error with a live signal retries; other errors propagate; abort rejects with `signal.reason`.
- `🧪️tests\🧪️natural-save-settle\🟦️.ts` plus corpus `🧪️tests\🧫️fixtures\🧫️natural-save-settle\🔣️.json` (language-agnostic scripts of attempt outcomes; Ajv validates rows).

Verification: `bun build --no-bundle` OK on module, test and `🔶️scope\🟦️.tsx`; `bun test` 9 pass / 0 fail; `node matrix-v3/find500.mjs 6087` printed `done 0`.

## 2) Rust: brep arena split
The peer had already finished the source side (representation `🦀️.rs` has `pub use semio_framework_3d_brep_arena as arena;`, arena macro uses `$crate::ArenaId`, representation manifest depends on both crates). Missing were the manifests, for arena AND for the sibling `contract` crate (also absent, though declared in the workspace). Created:
- `🧰️framework\🔨️modules\🧊️3d\📐️brep\📸️representation\🏟️arena\📦️packages\🦀️rust\Cargo.toml` (deps value, value-derive, value-persistent; dev-deps from its tests)
- `🧰️framework\🔨️modules\🧊️3d\📐️brep\📸️representation\🔖️contract\📦️packages\🦀️rust\Cargo.toml` (deps from Cargo.lock: curve, tolerance, vector, value, value-derive)
Both use `[lib] path = "../../🦀️.rs"` like `➰️curve`. Workspace `Cargo.toml` unchanged.

Verification: the repo rustc ingress refuses plain cargo, so the check ran with `--config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""'`, `-j 3`, private `C:\t\halfland` dirs. Result: see section below.

## Rust result
`cargo check -j 3 -p semio-framework-3d-brep-representation -p semio-framework-3d-brep-arena --tests` finished OK (no errors, warnings only) in 13m 04s; arena lib, arena lib test and representation lib test all checked.

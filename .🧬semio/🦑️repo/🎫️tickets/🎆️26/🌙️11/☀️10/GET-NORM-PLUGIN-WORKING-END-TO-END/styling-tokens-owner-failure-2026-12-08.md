# Styling Tokens Owner Failure (2026-12-08)

## Root cause
`BUILD_OWNER_FAILED` for `@semio-tech/ui-styling-tokens` came from `targetScriptEntriesV1` in
`build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs`, which observes the optional
`/package/metadata/semio/cargo-execution` field of the owner's Cargo.toml and tolerates its absence.
The tolerance matched `error.message.startsWith("Field absent")`. The observation catalog migration
(`👁️observation/🧩️field/🟨️.mjs`) turned that error into the schema-first refusal
`refuseBuildV1("failed","observation.field-absent",{pointer})`. Its message is now the machine line
`failed build.observation.field-absent {...}`, so the string match failed. The observed absence was
rethrown as a hard failure, and owner isolation reported it as stable on unchanged inputs.
The design intent is an optional field that is observed as absence: the field row records the `!missing`
digest, and crates declare `cargo-execution` only when they have a continuation.

## Fix
The same agent-edit window had already landed (03:10) `fieldAbsentV1` in script-inputs: it matches the stable
refusal key `...observation.field-absent` and keeps the legacy message match. It is used at the
cargo-execution site and the project-metadata `field()` reader. I verified it and made no change to that logic.
Tests added:
- `👁️observation/🧪️tests/🧩️field/🟦️.ts`: an absent field yields digest `!missing` and the key `build.observation.field-absent`.
- `📤️arguments/🧪️tests/🟦️.ts` plus `🧫️fixtures/🔣️.json` (`undeclaredManifest`): a manifest without `cargo-execution` collects Source without throwing, and neither the manifest nor an execution declaration enters the closure.

## Verification
- `repo test-file` field test: 5 pass. Arguments test: 20 pass.
- `repo cargo ... check -p semio-s-plugin-norm-app-surface` (via capacity run) now passes graph admission: it admits capacity and assigns lane p3c1d4. It then stops with "Repository Cargo cannot start natively: capacity policy or schema differs from this repo binary; reinstall repo (repo run repo-mcp:install)". That is a separate stale-binary condition. I did not run the install, as instructed.

# Stale registered owner wedged every `repo run`

## Root cause
- Registry rows (`📋️build-owners.json`) for the three probe crates outlived their manifests. Observing such an owner lstat'd the absent `.../📦️packages/🦀️rust/Cargo.toml`.
- `ownerSourceFailureV1` treats any ENOENT under the workspace as a source fault and turned it into the untyped `BUILD_SOURCE_UNPARSEABLE`. The registry follow (`settleOwnerRegistryV1`) only reacts to `BUILD_OWNER_MANIFEST_ABSENT`, so the already existing automatic reconcile never ran. The resident service then retried the same failure 5 times.
- Registering a crate inside the shared worktree is legitimate (the registry is derived data and auto-adopted). The agent's mistake was creating a throwaway crate there. Temporary crates belong in the ticket folder, which owner discovery excludes (`.🧬semio/`).

## Fix
- New `🕸️graph/📥️load/🥀️stale-manifest/🟦️.ts`: `staleOwnerManifestFailureV1` recognises an absent file that is a registered owner manifest or native-root `Cargo.toml` (through the cause chain or a quoted path in a message that crossed a worker) and raises the typed `BUILD_OWNER_MANIFEST_ABSENT` ("Build owner manifest absent: <manifest> (required by <observed>; stale owner <row>)").
- Wired into the owner `boundary` in `📥️load/🟦️.ts`, ahead of `ownerBoundaryFailureV1`.
- Result: the registry follow reconciles the named root automatically (drops the row when no manifest exists and git tracks nothing; this is the scoped rescan). Only when git tracks the path, or nothing changes, it ends in the existing typed bilingual `BUILD_OWNER_REGISTRY_INCONSISTENT` refusal that names the root and the `build-owners-sync` command.
- `vanishedOwnerRootsV1` regex now also accepts project manifests (`*project.json`), not only `Cargo.toml`.

## Tests
- Language-agnostic fixture `🥀️stale-manifest/🧪️tests/🔣️.json` with schema `🧬️schema/🔣️.json`, validated by Ajv, plus runner `🧪️tests/🟦️.ts` (7 pass). Also checks the follow's `registryFaultTextV1` and `vanishedOwnerRootsV1` accept the output.
- Typecheck of the changed files passed; `registry-follow` suite in `📥️load` passes (5).
- Pre-existing, unrelated failure: `🏗️build/🧪️tests/🕸️graph/🧭️registry-follow/🟦️.ts` "only a tree that stays inconsistent is refused" expects `error.cause.message` without the `[root: reason]` prefix that `registryRepairCauseV1` adds. Not touched by this change.

## Changed files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/`)
- `🥀️stale-manifest/🟦️.ts`, `🥀️stale-manifest/🧬️schema/🔣️.json`, `🥀️stale-manifest/🧪️tests/🔣️.json`, `🥀️stale-manifest/🧪️tests/🟦️.ts` (new)
- `🟦️.ts` (import and boundary), `🧭️registry-follow/🟦️.ts` (regex)

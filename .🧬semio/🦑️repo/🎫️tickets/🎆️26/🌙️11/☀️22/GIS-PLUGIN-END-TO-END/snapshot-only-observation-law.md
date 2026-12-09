# Snapshot-only observation law

Bug class: a snapshot-only build (a `sourceRoot`, no `liveSourceOrigin`) observed or anchored files in the ORIGIN checkout (preparation root, scheduler manifest, live-origin binding). See `repo-pinned-partition-race.md`, follow-ups 5-7.

## Design
- Law (`snapshotOnlyLawV1(workspace, options)`): bound only when `sourceRoot` is set, differs from the workspace and no `liveSourceOrigin` exists. Result `{snapshot, origin}`; otherwise `undefined` (lane runs keep their live host on purpose).
- Refusal (`requireSnapshotOnlyRootsV1(law, roots)`): every root of kind `scheduler-cwd`, `scheduler-manifest`, `preparation-root`, `preparation-manifest`, `observation-anchor` must lie under the snapshot. Otherwise a typed `SnapshotOnlyRootErrorV1` (`code snapshot-only-root`, fields `kind`, `path`, `snapshot`, `origin`), one EN and one DE line: `Snapshot-only build refuses <kind> outside its snapshot: <path> (snapshot ..., origin ...)`.
- Seams (the native-build entry, where scheduler and inputs port are composed, instead of the generic observation module, which has no notion of a snapshot):
  - `prepareRepositoryCargoSchedulerV1(..., sourceRoot, law?)` checks scheduler cwd and selected manifest before any build.
  - `withRepositoryCargoArtifactPlanV1` wraps `withCargoInputs`: each request's `cwd` (preparation root) and `manifest` are checked before inputs are admitted; the law comes from `snapshotOnlyLawV1(root, options)`.
- `observation-anchor` is part of the law and exported for observation callers; wiring it into the physical observation port was not done (that module is root-agnostic, anchors reach it only through the two seams above).

## Files
- new `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🔒️snapshot-only/🟦️.ts`
- edited `.../🧰️native-helpers/🟦️.ts` (optional `law` parameter and check)
- edited `.../📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` (law passed to the scheduler, check around `withCargoInputs`)
- tests `.../🧰️native-helpers/🧪️tests/🔒️snapshot-only.json` (fixture: origin and snapshot with differing `🧰️framework/Cargo.toml`, option sets, refusal and admission rows) and `🔒️snapshot-only.test.ts`.
- Note: the paths named in the task (`🧰️framework/🔨️modules/...native-build`) are the older tree; `schedulerSourceRootV1` and the live wiring exist only under `🛍️products/🦑️repo/🔨️modules/📚️library`.

## Evidence
`repo tools exec --light bun -- test` on `🔒️snapshot-only.test.ts` and the existing `🟦️.test.ts`: 13 pass, 0 fail. A first run failed on a mistaken test (a scheduler root computed from the wrong workspace did not throw); the test was corrected, the law was unchanged. The test refuses an origin scheduler cwd/manifest, preparation root/manifest and observation anchor, and an anchor escaping the snapshot through `..`; unbound builds (live origin, plain, same root) stay unconstrained.
Not run: native-build integration tests and typecheck (no cargo or heavy build allowed). Nothing promoted (signed build running); the sealed tooling does not carry the law until a later promotion.

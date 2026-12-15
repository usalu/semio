# Playground session-validation to generated-inputs memory

## Root cause
The stage keeps a single Bun process alive, and its RSS only climbs because transient native and string peaks are never returned to the OS. Two whole-tree materialisations in the catalog discovery that `reactPlaygroundGeneratedArgumentsV1` runs first (`registryCatalogInputView` and `discoverCatalogPackages`) caused most of it.

1. `registryCatalogGitlinkBoundaries` (`🔍️discovery/📇️registry-catalog-inputs/🟦️.ts`) ran `git ls-files --stage -z` into one utf8 string (73 MB of bytes, about 350k paths) and then `split("\0")` it into a string per row. Only the stage-zero `160000` rows were needed. Measured about +240 MB RSS, which stayed resident after GC.
2. `registryCatalogInputView` (`🔍️discovery/🔐️taxonomy-authority/🟦️.ts`) memoised the kind of every child returned by `entries()` in an unbounded `kinds` Map. `scanRepo` reads about 148k directories, so every file path was retained for the life of the view. Measured about +200 MB RSS.

The generated-owner scan (`generatedPrerequisiteArgumentsV1`) was measured on its own at about 330 MB peak (heap 176, external 87), with no change feed. That is bounded and was not changed. Its directory index keeps one row per directory, and `restore` rebuilds that index from the persisted snapshot. This is the remaining large item.

The warden log also shows the host about 30 GB short, so the 2048 MB grant ceiling is what actually trips.

## Fix
- `registryCatalogGitlinkBoundaries`: `git ls-files --stage -z` now writes to a scratch file through `runToolSyncV1` `stdio`. A new `gitlinkRowsV1` reads it in 1 MiB chunks and keeps only the stage-zero `160000` rows. Behaviour is identical (NFC-normalised, cached per root, empty set on failure).
- `registryCatalogInputView.entries()`: child kinds are observed without memoising plain files. Only directories, symlinks and absent nodes are memoised. `kind()` is unchanged, so ancestor and symlink checks behave the same.

## Measured (bun 1.4.2, probes in this folder, SEMIO_LANGUAGE=en, bim variant)
| step | before RSS | after RSS |
|---|---|---|
| gitlink boundaries alone (probe-gitlink-memory.ts) | 291 MB | 77 MB |
| registryCatalogInputView (+ imports) | 436 MB | 224 MB |
| discoverCatalogPackages (probe-view-scan-memory.ts) | 707 MB | 511 MB |
| through projectPlaygroundRegistryV1 (probe-registry-steps-memory.ts) | 776 MB | 727 MB |
| through manifestClosureV1 | not reached, killed by the warden | 817 MB |

The final row is not a like-for-like comparison. The earlier run was killed by the warden at 776 MB before reaching `manifestClosureV1`. The "through projectPlaygroundRegistryV1" row (776 to 727 MB) is the only full before/after for the chain, so the end-to-end saving is only about 50 MB there. The larger savings in the first rows did not carry through to the end of the chain.

## Tests
`🧪️tests/🧾️registry-catalog-gitlink-boundary/🟦️.ts` was updated for the file-based listing, and a new test covers a listing larger than 3 MiB with gitlink rows straddling chunk edges (5 pass). `🧪️tests/🚧️cargo-discovery-exclusions/🟦️.ts` passes (5 pass).

## Notes
- The working tree is currently inconsistent. `🏃️process/💾️state/🤝️handoff/📤️publication/🧾️settlement/🟦️.ts` imports `readCommittedPersistentDataDirectoryV1`, which `💾️state/📂️data/🟦️.ts` does not export, so anything importing the registry discovery fails. The probes and tests were run with `probe-stub-preload.ts` (a Bun plugin that appends a stub export). This was not fixed and is not part of this change.
- Not changed: `registryCatalogOwnerIndex` (1 GiB maxBuffer, whole listing as one string) is still used when `view` is undefined. The generated-owner directory index (about 150 MB heap after restore) is also unchanged and is the next target.
- The real end-to-end `repo dev playground` run was not repeated, so the full-process RSS after the fix is unmeasured.

## Changed files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/📇️registry-catalog-inputs/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧾️registry-catalog-gitlink-boundary/🟦️.ts`
- Probes: `probe-generated-inputs-memory.ts`, `probe-generated-scan-memory.ts`, `probe-registry-steps-memory.ts`, `probe-gitlink-memory.ts`, `probe-view-scan-memory.ts`, `probe-stub-preload.ts` in this ticket folder.

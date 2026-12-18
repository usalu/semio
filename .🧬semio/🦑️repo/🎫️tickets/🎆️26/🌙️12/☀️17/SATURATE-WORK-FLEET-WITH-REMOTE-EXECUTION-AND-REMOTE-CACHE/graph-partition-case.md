# Case-sensitive refusal on g1-server (2026-12-18)

## Lock refusal (first task): already fixed
"Closed physical compiler lock request required" no longer occurs (last run with it 01:43; six mode-less `tryLock()` callers fixed by the disk-and-graph agent, test `physical/🧪️tests/🧭️callers`). Verified: dry-run passed `door.script` and the graph role started. No change by me.

## Which partition, and why directory
- Not the graph or source partition. It is the **rust compiler partition** `.cache/b/r`. Its anchor `fixed.dir` (born 2026-12-17 04:11) carries `"caseFold":"insensitive"`: a directory partition declared fold-safe on case-insensitive APFS. The other partitions (`t o d l p`) are also fold-safe directory partitions, which is fine: only the rust compiler needs case-sensitive content.
- Backend selection is not at fault: `selectNativeStorageBackendV1` prefers `mounted-image` on darwin; the existing backend of a directory is read from the backing file on disk (`fixed.dir` => directory-partition, `nativeStorageBackendOfDirectoryV1`). `.cache/b/r` was born before the mounted-image design, so it stays directory until retired.
- The throw is `requireRepositoryCompilerCaseV1` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts`) from the `door.script` preparation step: for a directory backend it probes the original partition and refuses. The 57 s wait was the graph service in `source.served`, then the refusal.

## Fix
`🔠️case.ts`: on darwin a present funded case-sensitive mounted lane (`repositoryFundedDarwinCompilerPresentV1`, the darwin-lane design) now replaces the original, so a fold-safe original is no obstacle (`lane` port, default `repositoryCompilerLanePresentV1`; also threaded through `repositoryCompilerCaseUsableV1`). Test `🏗️compiler/🧪️tests/🪢️lane-case/🟦️.test.ts` (passes).

## Verification
- Dry-run `repo run @semio-tech/semio-tech-play:build --dry-run`: later runs failed elsewhere or were cut by my timeout (a peer's Cargo manifest edit, transient, then it passed the manifest check and went into graph start); I did not see a clean completion.
- Real build (run 20261218T022832586Z-70437-scxs0e): admitted, snapshot captured, lane cloned, graph service started, then again "Case-sensitive host filesystem required for a directory partition". No funded lane exists yet: `.cache/compiler/darwin/parent` (fixed.dmg, 16 GiB, mounted) is the parent only, no child lane directory and no retired `.cache/b/r`.

## Remaining (darwin-lane agent)
Birth of the funded child lane and retire of the fold-safe `.cache/b/r` (`birth/♻️retire`, `provisionDarwinCompilerSubstrateV1` via `repo tools setup all`). Until the child lane is present the guard still refuses. The check in the run path after "Starting the repo graph service" is probably the compiler open in `🟦️.ts` (`nativeDirectoryCaseModeV1` at line 77-79), which also needs the lane to be selected; I did not touch it to avoid colliding. Generated output kept in `🗑️generated/real-build.txt`.

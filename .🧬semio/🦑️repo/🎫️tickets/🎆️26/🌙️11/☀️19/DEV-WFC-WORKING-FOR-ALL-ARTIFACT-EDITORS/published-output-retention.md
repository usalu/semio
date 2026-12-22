# Retention of superseded published build outputs

## Problem

The fixed compiler image (12 GiB, mounted at `~/.l/3f08/x/p-16c1dec9/m`) filled up and a guest link died with `NativeBuildReserveShortfallV1` (1876 MiB free, 2048 MiB required). 2.2 GiB of it was `published/<key>/<mode>/` (27 folders, 16 of them older builds of the same `repo` binary). `repo cache gc --dry-run` listed none of them, also with `--reclaim=3GiB`.

## Cause (verified in the code and on the volume)

- Writer: `publishedCargoArtifactDirectoryV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts`) returns `<image>/published/<sha256(resolved manifest path)[0:20]>/<mode>`; `native-build/🟦️.ts` line 409 uses it as the output of a build. A build of a source cut names a manifest below that cut (`/Users/ueli/.l/3f08/c/<id>/...`), so every new source cut is a new key. The key is never written again once its cut is gone.
- Marker: every publication carries `.semio-artifact.json` with `owner` (the manifest relative to its source root, identical for every cut), `files` and `version`. On the volume, `repo` (`1c70...`, `87ab...`), `semio-os-mcp` (`6d33...`, `8cd7...`) and `semio-plugin-describe` (`7b1c...`, `a3f3...`) each show two keys with one owner and one mode (81568 K, 441920 K / 441948 K and 15448 K / 15444 K).
- Reader: `withRepositoryPublishedCargoExecutableV1` and `withRepositoryPublishedCargoPairV1` (`⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts`) take a shared lease on `artifact:<published dir>`, verify marker and bytes, copy the executable to `pinned/<key>/<mode>/<digest>` (a pair to `pinned-pair/<key>/<mode>/<identity>`) and hold `artifact:<pin dir>` shared while the consumer runs.
- `pinned` relation: the single pin site prunes only the sibling digests of the same key (`retireArtifactDirectoriesV1(siblings)`); nothing prunes whole keys, and `pinned-pair` is never pruned. A pin is a copy, so a retired publication is republished by the next consumer (`PublishedArtifactAbsentV1`), never wrong.
- Collectors: `repo cache gc` reaches the compiler image through `cargoIncrementalReclaim` -> `collectMountedCargoImageV1` -> `collectRustImageV1` (compiler temporaries, Cargo incremental sessions, native stages, idle lanes of `u/`) and the native Rust stages `unit-hashes, idle-lanes, budget, component-runs, stale-targets`. None of them names `published/` or `pinned/` (grep over the whole framework: the only users are the writer, the two readers and the one sibling prune). The ledger area `cargo-store` claims the remainder of the partition but has no collector for these directories.

The explanation was right. The collector did not fail, it did not exist.

## Change

- New collector `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📤️published-outputs/`:
  - `🧬️schema/🔣️.json`: the policy (directories, key pattern, modes, minimum age 1 h, keep the newest 2 per owner and mode, at most 16 publications per run) and the English and German messages, with the bilingual rationale.
  - `🟦️.ts`: `retiredPublishedOutputsV1` (pure verdict), `publishedOutputFactV1`, `retirePublishedOutputsV1` (reads the facts, dry run counts, otherwise removes pinned copies first and then the publication through `retireArtifactDirectoriesV1`, whose exclusive try-lease on `artifact:<directory>` refuses anything a build or a running consumer holds; a held pin keeps the publication whole; the facts are re-read before each removal; cancellable between publications; empty parents are pruned).
  - Verdict: foreign names and modes stay, a publication without a readable owner marker stays, the newest 2 of one owner and mode stay (ranked by last write, then key), a publication written within the hour stays, a pin without its publication goes once old, the rest beyond 16 is deferred.
- Wired into `⌨️command/🟦️.ts` (`collectMountedCargoImageV1` gets the lease directory and runs the retirement after the unit-cache reclaim, also in `--dry-run` and when another reclaim holds the claim), so `repo cache gc` for the areas `unit-cache` and `cargo-store` lists and retires them.
- `📓️build-guide.md`: one English and one German bullet in the cache gc section.
- Tests (`📤️published-outputs/🧪️tests/`): `🔣️.json` language-neutral fixture (8 cases), `🐍️.py` independent Python model run on the same fixture, `🟦️.ts` (fixture, Python equality, a disk scenario with held publication, held pin, pair pins, unowned, foreign, young, newest, orphan pin; empty store and cancellation; wiring check of the command).

## Evidence

- Red first: the new test file before the module existed failed with `Cannot find module '../🟦️.ts'` (0 pass, 1 fail, 1 error) under the pinned Bun 1.4.2.
- Green after: see the final results in the reply (pinned Bun, one process at a time).
- The real volume was only read (`ls`, `du`, `df`, `stat`); nothing was deleted and no non-dry `cache gc` was run.

## Not verified, not done

- `repo test-file` stayed in "checking managed tools uv, python" on this loaded machine, so the tests were run with the pinned Bun directly.
- The automatic reclaim of the Cargo admission (`requestRustImageReclaimV1`, native Rust stages) was not extended: that needs a Rust stage and a cargo build, which was out of bounds. A guest link that hits the reserve shortfall before any `repo cache gc` still relies on `repo cache gc` having run; a publisher-side prune at publication time (the way `pinned` prunes its siblings) is the natural follow-up.
- Type check (`repo typecheck`) was not run (load); the code follows the typed patterns of `🏃️component-runs`.
- A real dry run on the live image was not run (it needs the whole `repo cache gc` stack); the lease directory is `repositoryLeaseDirectoryV1`, which resolves to the `.cache/b/l/m/data` the readers use, and the lease resource strings equal the readers' `artifact:<store root>/...` only if both resolve the image mount identically.
- The volume now holds 8 publication folders (the report said 27), so someone or something retired some meanwhile; the analysis above uses the current 8.

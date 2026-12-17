# Implementation cache ENOENT on `repo run repo-mcp:install`

## Root cause
- Not a replication problem: `.🧬semio/🦑️repo/⚡️cache/` is gitignored (`.gitignore:46`), machine-local.
- During promotion (`🏛️sealed/📤️promotion/🟦️.ts`, load step) the candidate snapshot `<digest>.json` is written into the entry directory and booted by a canary child through `SEMIO_CAPTURED_SOURCE_FILE`. No stage lease protected it during that boot (leases were taken only after the load check).
- The store was 5.4 GB against `maximumBytes` 512 MB (`🏛️sealed/🔣️.json`). When over budget, `collectSealedStoreV1` sweeps every unprotected snapshot at age 0, ignoring `quietMilliseconds`. Any concurrent promotion's gc therefore deleted the in-flight candidate.
- The loader (`📥️source/🔏️closure/🍞️bun/🟦️.ts`) then threw a raw `ENOENT` from `lstat`/`open` instead of a typed refusal, so promotion was blocked (exit 75) instead of retried.

## Fix
- Promotion takes a stage lease on the candidate digest before writing and booting it, and releases it after the load check (a staged promotion keeps its own lease). The gc keeps leased digests.
- The loader turns `ENOENT` on open/lstat of the snapshot into the typed `snapshot-changed` refusal with `"why":"vanished"` (no in-loader retry), flagged `snapshotVanished`.
- `sealedCanaryTransientV1` treats a vanished refusal as transient, so the promotion retries and does not remember it against the tree.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`
- new test `📥️source/🔏️closure/🧪️tests/🫥️vanished-snapshot/🟦️.ts` (spawns the real loader on a missing snapshot; passes, 5 expects)

## Caveats
- The running promoter is the sealed (old) code until the next promotion seals this change, so the race can still occur once.
- The 512 MB budget is far below the real store (about 60 MB per snapshot, several entries); not changed here.
- No third-party oracle test for the loader refusal; the test asserts the typed output directly.

## Install outcome
- Run 1 (`install-0900.log`): all implementation entries promoted (no ENOENT), then a peer promotion held the lock (status busy, exit 75).
- Run 2 (`install-0905.log`, run `20261217T075633576Z-24552-5bot2p`): promotion succeeded and the build ran about 9 minutes, then failed in `build:neutral-child` with `Case-sensitive host filesystem required for a directory partition` (exit 1). This is the known Darwin compiler substrate (`darwin-compiler-apfsx`), owned by ticket REPO-RUST-CONTROL-PLANE-END-TO-END. Not implemented here.
- The install does not succeed on g1-server until that substrate lands. The ENOENT blocker is gone.

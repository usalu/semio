# Replica Boot Tests: Provision, Boot Entry, boot-async

Root cause per group (code or test drift), checked against the new `.cache/f/k/<12 hex>` layout, the activity watchdog and the sealed fallback.

## Provision (`🗺️topology/🥾️provision/🧪️tests/🟦️.ts`)

Drift of code and fixture, one cause: the companion list was spelled in three places (TypeScript library, Rust twin, test fixture) and had fallen apart.
- The boot program `.mjs` is now imported by `🔁️replica/🟦️.ts`, so it is part of the digest closure and no longer a companion; the old list still named it, so the "no module imports a companion" test failed.
- The watchdog scripts `🗺️topology/🐕️watchdog/🐚️.sh` and `🔵️.ps1` are installed by the provision scripts but were in no list, so the kit lost them and the fixture's execute-bit expectation (5 files) saw 4.
- Fix: one declared manifest, `SealCompanionsPolicy` in the resilience schema (`paths`, `executable`). `sealCompanionsV1` and `sealCompanionsExecutableV1` read it; the Rust twin `seal_companions()` (supervisor crate) reads it and the daemon `supervise` uses it instead of its own literal. The provision fixture `build` writes every companion from the manifest (shebang and execute bit from it) and the replica module imports the boot program the way the real module does; the expected execute-bit list is derived from the manifest. A resilience test ties schema, library and both Rust sources together and forbids a second spelling.
- The 60 s store timeout did not reproduce (23 pass, 0 fail, 43 s); it was the same fixture mismatch plus machine load (load average above 90).

## boot-async (`🧪️tests/🛟️boot-async.ts`)

Test drift. `intactSnapshotV1` reads `sealed.json` once and then one file per sealed file, so the declared read count is 1 plus the number of files. The test counted only the files (40) and a read of the seal had been added (41). The expectation is now derived (`sealReads + seal.files.length`, turns against the file count), no number was bumped. The snapshot-listing test passes with the fixed `digest`.

## Boot entry (`🥾️entry/🧪️tests/`)

Product bug (blocker g1-server-1033). The boot program `🟨️.mjs` had been overwritten by an older copy in commit 95907161be5 (shared worktree, last writer wins). Lost against the version of 53df9fd9c7c: the consumer of the `adopt-store` order (marker `adopt-store.json`, next cycle starts only the green store code), `enrolMeshV1`, the clearing of the boot fault once the daemon is ready. Newer than that, the supervisor, schema, fixtures and the Rust twin already knew the `adopt-store` mode, so the order row of the fixture was `refused-shape`.
- Restored the three lost parts by a three-way merge (base the overwriting commit, theirs 53df9fd9c7c), plus the `adopt-store` mode in the verdict and the marker writes. Boot version 49 to 50 so installed boots refresh.
- `deadRecoveryVerdictV1` and `settleDeadRecoveryV1` (schema `DeadRecovery`, Rust twin `dead_recovery_verdict`, fixture rows, tests) were never in the program: implemented and called at the start of every boot cycle before the engine starts. Declarations in `🟨️.d.mts`.
- The program writes the last output lines (`tail`) into every attempt of `state.json`, but `EntryAttempt` did not allow it, so `readEntryStateV1` returned `undefined` for any state with a failed attempt (the native fallback test saw no phase). `EntryAttempt.tail` (at most 20 strings) added to the schema, the TypeScript state type follows.
- The watchdog tests (`🐕️liveness.ts`) pass.

## Rust

- `semio-framework-replica-supervisor`: 9 pass.
- `semio-framework-replica-daemon` (`supervise`): 14 pass. Its fixture module now imports the boot program like the real one and writes every companion of the manifest; the test asserts that each of them is sealed.

## Verification

Bun 1.4.2, `SEMIO_LANGUAGE=en`, from the repository root: provision 23 pass, resilience 32 pass, boot-async 4 pass, entry `🟦️.ts` 34 pass, `🧬️native.ts` 17 pass, `🐕️liveness.ts` 12 pass, dead recovery and enrol 5 pass. Under a load average near 90 the heavy files time out on their fixed 30 s and 180 s waits when run together in one process (`🔬️real-module.ts` runs two real modules concurrently; one passes alone in 134 s, 5 and 1 of the launcher and liveness cases flake only in the batch); `🍎️launcher-first` 8 pass alone, restart-in-place 3, last-good 2, boot-channel 13, log 4, gate 11, directed 4.

## Not done

`🔬️real-module.ts` was not green in a combined run (load, see above). Files that import the storage directory module of the native build failed to load for a while because another agent was mid edit (`nativeDirectoryRefreshAgeV1` exported from a `📏️usage` module that does not define it); not touched.
